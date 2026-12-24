//! MCP server (bloch v0.3, SPEC §8 / LINKING Part 2): the fleet-facing
//! surface over the repos' `.ai/` files.
//!
//! Law (LINKING §2.2, SPEC §9): files stay canonical — the server is an
//! index + query + write-gate, never the store. The index is rebuilt from
//! the files, so dropping it and rebuilding yields identical answers.
//! Pax's private memory (`~/MEMORY.md`, `~/memory/`) is never indexed or
//! served; roots pointing at it are refused at startup. No secrets are
//! indexed (secret-shaped file names are excluded). Lane law is enforced
//! here, in code: nsfw-labeled entries are never returned to
//! general-only callers, and proposing nsfw content into a
//! general-lane repo is a typed refusal.
//!
//! Transport: stdio JSON-RPC on the rmcp SDK behind the era guard
//! ([`crate::guard`]), modern era only (2026-07-28) since v0.4 —
//! D-113 supersedes the dual-era posture of LINKING §2.3. The SDK
//! owns framing; the domain logic in this module (index, lane law,
//! gated writes) is unchanged from the hand-rolled era.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ExtensionCapabilities,
    GetPromptRequestParams, GetPromptResponse, Implementation, ListPromptsResult,
    ListResourcesResult, ListToolsResult, PaginatedRequestParams, ProtocolVersion,
    ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, ResourceContents,
    ServerCapabilities, ServerConfig as RmcpServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::transport::async_rw::AsyncRwTransport;
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};

use crate::editrecord::{EditRecordInput, EditRecordStore};
use crate::facts::{FactFilter, FactStore};
use crate::outcome::{append_outcome, read_outcomes, OutcomeRecord, OutcomeResult};
use crate::roadmap::{
    attempt_history, decide_content_label, effective_label, label_frontmatter,
    missing_birth_labels, now_epoch, parse_label_frontmatter, read_attempts, repo_lane,
    roadmap_status, ContentLabel, LabelStamp, Lane, LiveAttempt, TaskStatus,
};
use crate::seat::{SeatInput, SeatStore};
use crate::{
    content_sha256, memory_inbox, memory_promote, run_git, stamp_proposal_hash,
    strip_proposal_hash_marker, verify_proposal_hash, BlochError, McpRefusal, Result,
};

/// Maximum bytes accepted for one JSON-RPC line. The bound itself
/// is owned by the era guard since v0.4; this name is kept as the
/// server's public handle on it.
pub const RPC_MAX_LINE_BYTES: usize = crate::guard::MAX_LINE_BYTES;
/// Maximum characters accepted for a search query.
pub const SEARCH_QUERY_MAX: usize = 256;
/// Maximum results returned by one search call.
pub const SEARCH_LIMIT_MAX: usize = 50;
/// Maximum characters accepted for one proposed memory entry.
pub const PROPOSE_CONTENT_MAX: usize = 64_000;
/// Maximum characters of one memory file's text held in the index.
/// Sized to hold the largest living ledger whole: torogao's lessons.md
/// is ~148k chars and grows with every migration, and a smaller cap
/// silently drops a file's tail from search, lessons, and get alike
/// (the tail lessons existed but no search could find them). Raised
/// from 64_000 by Owner ruling, 2026-11-28.
const ENTRY_TEXT_MAX: usize = 1_000_000;
const SNIPPET_MAX: usize = 300;
const WALK_DEPTH_MAX: usize = 5;
const WALK_FILES_MAX: usize = 2_000;

/// Caller clearance for lane filtering (SPEC §9.1): visibility is governed
/// by the entry's content label, never by its origin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clearance {
    /// Sees sfw-labeled entries only (the fail-closed default).
    GeneralOnly,
    /// Sees every label (restricted-cleared callers).
    All,
}

impl Clearance {
    /// True when an entry with `label` may be returned to this caller.
    pub fn can_see(&self, label: ContentLabel) -> bool {
        match label {
            ContentLabel::Sfw => true,
            ContentLabel::Nsfw => *self == Clearance::All,
        }
    }
}

/// One attention lease record (policy-as-data; MATE is the issuer,
/// SPEC §9.2). The server verifies leases; it does not issue them.
#[derive(Debug, Clone)]
pub struct LeaseRecord {
    /// Lease expiry, Unix epoch seconds.
    pub expires_epoch: i64,
    /// Fencing generation the lease was awarded at.
    pub generation: u64,
    /// Lease holder (agent name).
    pub holder: String,
    /// Repo name the lease covers.
    pub repo: String,
}

/// Policy-as-data (appa.toml-style, SPEC §9.1 point 4): lane assignments,
/// caller clearances, and attention leases live in a text file beside
/// the server config — never in client assertions.
///
/// Line grammar (one statement per line, `#` comments):
/// `repo <name> lane <general|restricted>`,
/// `clearance <caller> <general|restricted|all>`,
/// `lease <repo> <holder> <generation> <expires_epoch>`.
#[derive(Debug, Clone, Default)]
pub struct AppaPolicy {
    /// Caller name → clearance.
    pub clearances: HashMap<String, Clearance>,
    /// Attention leases presented for verification.
    pub leases: Vec<LeaseRecord>,
    /// Repo name → lane override.
    pub repo_lanes: HashMap<String, Lane>,
}

/// Parse policy text (see [`AppaPolicy`] for the grammar). Malformed
/// lines are ignored — policy is data, and a bad line must fail closed,
/// which the defaults (general lane, general-only clearance) do.
pub fn parse_policy(text: &str) -> AppaPolicy {
    let mut policy = AppaPolicy::default();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let toks: Vec<&str> = t.split_whitespace().collect();
        match toks.as_slice() {
            ["repo", name, "lane", lane] => {
                if let Some(l) = Lane::parse(lane) {
                    policy.repo_lanes.insert(name.to_string(), l);
                }
            }
            ["clearance", caller, level] => {
                let clearance = match level.to_ascii_lowercase().as_str() {
                    "restricted" | "all" => Clearance::All,
                    // Legacy alias (read-only back-compat, pre-0.3 policy files).
                    "ntranch" => Clearance::All,
                    _ => Clearance::GeneralOnly,
                };
                policy.clearances.insert(caller.to_string(), clearance);
            }
            ["lease", repo, holder, generation, expires] => {
                if let (Ok(g), Ok(e)) = (generation.parse::<u64>(), expires.parse::<i64>()) {
                    policy.leases.push(LeaseRecord {
                        expires_epoch: e,
                        generation: g,
                        holder: holder.to_string(),
                        repo: repo.to_string(),
                    });
                }
            }
            _ => {}
        }
    }
    policy
}

/// Served tool-surface profile (core split, 2026-12-23): the
/// compiled default is `Core` -- the everyday fleet-memory path
/// (the seven memory tools plus the two tracker tools) inside the
/// 2,500-token Tiger Style budget at 2,420 tokens on the diet
/// lane's instrument. `Full` serves the complete 29-tool surface.
/// The profile selects which tools the wire surface lists and
/// answers; domain dispatch (`McpServer::call_tool`) is
/// profile-blind, so a tool's behaviour cannot drift between
/// profiles -- filtering removes whole tools, it never edits one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Profile {
    #[default]
    Core,
    Full,
}

impl Profile {
    /// The core tool names, in served (definition) order.
    pub const CORE_TOOLS: [&str; 9] = [
        "memory_search",
        "memory_get",
        "memory_claims",
        "memory_explain",
        "memory_status",
        "memory_propose",
        "memory_promote",
        "tracker_state",
        "tracker_rollup",
    ];

    /// Parse the `--profile` / config-file spelling.
    pub fn parse(raw: &str) -> Option<Profile> {
        match raw {
            "core" => Some(Profile::Core),
            "full" => Some(Profile::Full),
            _ => None,
        }
    }

    /// The spelling `--profile` and the config file accept.
    pub fn as_str(&self) -> &'static str {
        match self {
            Profile::Core => "core",
            Profile::Full => "full",
        }
    }

    /// Whether this profile's served surface includes `name`.
    pub fn includes(&self, name: &str) -> bool {
        match self {
            Profile::Full => true,
            Profile::Core => Profile::CORE_TOOLS.contains(&name),
        }
    }
}

/// Server configuration: the registered repo roots plus optional
/// policy / ideas-register / board files.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// Progress-board file (TRACKER.md) used to order rollups.
    pub board_path: Option<PathBuf>,
    /// Idea register file (IDEAS.md) for idea_lookup / idea_register.
    pub ideas_path: Option<PathBuf>,
    /// Chunk-index store dir (B2): the persistent ledger lives
    /// here. `None` = in-memory index (tests, one-shot CLI
    /// faces); the serve path passes the resolved default
    /// (`~/.local/share/bloch/index`).
    pub index_dir: Option<PathBuf>,
    /// Extra file with `lease ...` lines (the board's lease export).
    pub leases_path: Option<PathBuf>,
    /// appa.toml-style policy file.
    pub policy_path: Option<PathBuf>,
    /// Outcome store (BL-1): append-only JSONL of fleet outcome records.
    pub outcomes_path: Option<PathBuf>,
    /// Edit-record store (NEW-1, storey 1): one JSON document of
    /// governed, model-facing fact records. Its origin lane is the
    /// lane of the first registered root (the server's home repo).
    pub edit_records_path: Option<PathBuf>,
    /// Seat registry store (Phase C): one JSON document of governed
    /// seat registrations. Census and overlap are clearance-gated by
    /// each seat's birth content label.
    pub seats_path: Option<PathBuf>,
    /// Fact store (SQLite backend build, 2026-12-15): one SQLite
    /// file holding the append-only fact log (tracking + memory
    /// schemas). Bloch is the store's only writer; the server
    /// opens it per call. The binary's serve path resolves this
    /// from --facts, $BLOCH_FACTS_DB, the XDG config file's
    /// `facts` key, or the shared XDG data-home default before
    /// constructing the config. A directly constructed config
    /// may still leave it unset; then the fact tools refuse by
    /// name (`facts_not_configured`).
    pub facts_path: Option<PathBuf>,
    /// Registered repo roots.
    pub roots: Vec<PathBuf>,
    /// Served tool-surface profile (see [`Profile`]): which tools
    /// the wire surface lists and answers. The serve path resolves
    /// it flag > config file > compiled default (`Core`); direct
    /// constructors name it explicitly.
    pub profile: Profile,
    /// Signet identity arm for `memory_promote` (bloch x signet
    /// integration, 2026-12-02): pinned CA + signetd socket +
    /// Owner-tap switch (tap scoped to cross-lane and
    /// reclassification promotions, Owner ruling 2026-12-02).
    /// `None` = legacy git-identity attestation.
    pub signet: Option<crate::signet::SignetConfig>,
}

/// Refuse roots that would expose Pax's private memory (SPEC §8 law):
/// the home directory itself, and anything under `~/memory/`.
pub fn guard_root(root: &Path) -> Result<PathBuf> {
    let canonical = root.canonicalize().map_err(BlochError::Io)?;
    if let Some(home_raw) = std::env::var_os("HOME") {
        let home = PathBuf::from(home_raw);
        let home_canonical = home.canonicalize().unwrap_or(home);
        if canonical == home_canonical || canonical.starts_with(home_canonical.join("memory")) {
            return Err(BlochError::GitFailed(String::from(
                McpRefusal::PrivateMemoryRefused(
                    "Pax's private memory (~/MEMORY.md, ~/memory/) is never indexed or served"
                        .to_string(),
                ),
            )));
        }
    }
    Ok(canonical)
}

/// A repo's HEAD commit, for provenance surfaces. None when
/// the root is not a git work tree or git is unavailable.
fn git_head(root: &Path) -> Option<String> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn repo_name_of(root: &Path) -> String {
    root.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "repo".to_string())
}

fn is_secret_shaped(name: &str) -> bool {
    let lc = name.to_ascii_lowercase();
    [
        "secret",
        "credential",
        ".env",
        "token",
        "password",
        "passwd",
    ]
    .iter()
    .any(|pat| lc.contains(pat))
}

// ---------------------------------------------------------------------------
// Index (M1): a rebuildable projection of the files
// ---------------------------------------------------------------------------

/// One indexed memory entry.
#[derive(Debug, Clone, PartialEq)]
pub struct MemoryEntry {
    /// Entry ID: `<repo>:<rel path>`.
    pub id: String,
    /// Label stamp (frontmatter, else the fail-closed lane default).
    pub label: LabelStamp,
    /// Path relative to the repo root.
    pub rel: String,
    /// Owning repo name.
    pub repo: String,
    /// Record scope (§10.4; parsed from the record, default repo_task).
    pub scope: crate::roadmap::Scope,
    /// Promotion state: `inbox`, `promoted`, or `archive`.
    pub state: String,
    /// Record subject (§10.4; empty when the record carries none).
    pub subject: String,
    /// Write-path audit F-1: the curated entry (`<repo>:<rel>`) this
    /// record was promoted into, when the index could prove the
    /// promotion. A superseded copy (the archive original of a
    /// promoted record) stays addressable by ID but leaves default
    /// search results and lesson derivation, so one record has
    /// exactly one serving presence.
    pub superseded_by: Option<String>,
    /// Entry text (bounded).
    pub text: String,
    /// First heading, or the file name.
    pub title: String,
}

/// One indexed lesson (lessons.md section or an attempt-fix record).
#[derive(Debug, Clone, PartialEq)]
pub struct LessonEntry {
    /// Label stamp.
    pub label: LabelStamp,
    /// Owning repo name.
    pub repo: String,
    /// Record scope (§10.4; default repo_task).
    pub scope: crate::roadmap::Scope,
    /// Source rel path.
    pub source: String,
    /// Record subject (§10.4; falls back to the task ID).
    pub subject: String,
    /// Roadmap task the lesson belongs to, when known.
    pub task: Option<String>,
    /// Lesson text (bounded).
    pub text: String,
}

/// Per-section tracker counts from CHECKLIST.md.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackerSection {
    /// Items marked `[x]`.
    pub done: usize,
    /// Items marked `[~]`.
    pub doing: usize,
    /// Section heading.
    pub name: String,
    /// Items marked `[ ]`.
    pub open: usize,
}

/// A repo's tracker state, computed from its CHECKLIST.md.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackerData {
    /// Fencing generation from the checklist frontmatter.
    pub generation: u64,
    /// `[x]` items citing a memory entry that is missing or unpromoted.
    pub overclaims: Vec<String>,
    /// Per-section counts.
    pub sections: Vec<TrackerSection>,
    /// `[x]` items with no memory citation at all.
    pub uncited_done: usize,
}

/// One registered repo in the index.
#[derive(Debug, Clone)]
pub struct FleetRepo {
    /// Fencing generation (CHECKLIST frontmatter, default 1).
    pub generation: u64,
    /// Lane (policy override, else the repo's lane stamp).
    pub lane: Lane,
    /// Repo directory name.
    pub name: String,
    /// Roadmap rollup, when the repo has a roadmap.
    pub roadmap: Option<RoadmapRollup>,
    /// Canonical root path.
    pub root: PathBuf,
    /// Tracker state, when the repo has a CHECKLIST.md.
    pub tracker: Option<TrackerData>,
}

/// Roadmap numbers for one repo (roadmap_state / roadmap_rollup).
#[derive(Debug, Clone)]
pub struct RoadmapRollup {
    /// Current phase.
    pub current_phase: Option<u32>,
    /// Green count.
    pub green: usize,
    /// Roadmap kind.
    pub kind: String,
    /// Live attempts.
    pub live: Vec<LiveAttempt>,
    /// Next open task `(id, title)`.
    pub next_open: Option<(String, String)>,
    /// Percent green.
    pub percent: f64,
    /// `(phase, title, green, total)` per phase.
    pub phases: Vec<(u32, String, usize, usize)>,
    /// Non-dropped total.
    pub total: usize,
}

/// One idea-register entry.
#[derive(Debug, Clone, PartialEq)]
pub struct IdeaEntry {
    /// Aliases (anti-duplication surface).
    pub aliases: Vec<String>,
    /// The idea's one home.
    pub home: String,
    /// Register ID (`IDEA-####`).
    pub id: String,
    /// Lifecycle state.
    pub state: String,
    /// One-line statement.
    pub statement: String,
}

/// The derived lineage graph (lineage spike round 2, Owner ruling
/// 2026-11-28): three edge types derived at index-build time from
/// fields the records already carry structurally — never inferred
/// from text, never authored. Indices point into
/// [`FleetIndex::lessons`] / [`FleetIndex::outcomes`]. Every vec is
/// sorted at build, so two builds over the same files produce
/// identical edge sets (the rebuild-identical gate covers them).
#[derive(Debug, Clone, PartialEq)]
pub struct LineageIndex {
    /// `lesson→task`: (lesson index, roadmap task).
    pub lesson_tasks: Vec<(usize, String)>,
    /// `lesson→derived_from→signature`: (lesson index, failure
    /// signature, content label of the fail event evidencing the
    /// edge). One entry per distinct evidencing label: traversal
    /// must clear *every* hop, so an edge is visible to a caller
    /// only when at least one evidencing fail event is.
    pub lesson_signatures: Vec<(usize, String, ContentLabel)>,
    /// `outcome→skill`: (outcome index, skill id).
    pub outcome_skills: Vec<(usize, String)>,
    /// `outcome→task`: (outcome index, roadmap task) — only for
    /// outcomes recorded with the optional `task` field; outcomes
    /// without it are unjoined by construction.
    pub outcome_tasks: Vec<(usize, String)>,
}

/// The fleet index: a pure projection of the files, rebuilt wholesale.
/// Two builds over the same files produce identical query answers.
#[derive(Debug, Clone)]
pub struct FleetIndex {
    /// Ingested claims (memory-index × bloch build, B1): the
    /// structured-fact layer over the registered repos'
    /// claims.jsonl files, birth-labelled at ingest, supersession
    /// resolved. Sorted by (repo, origin_file, line) — the
    /// canonical source order the B2 dump renders.
    pub claims: Vec<crate::claims::Claim>,
    /// Claims refused at ingest, by name (B1). Carried in the
    /// index so a refusal is surfaced (memory_status), never a
    /// silent drop.
    pub claim_refusals: Vec<crate::claims::ClaimRefusal>,
    /// Indexed memory entries.
    pub entries: Vec<MemoryEntry>,
    /// Indexed ideas.
    pub ideas: Vec<IdeaEntry>,
    /// Indexed lessons.
    pub lessons: Vec<LessonEntry>,
    /// Derived lineage edges over lessons + outcomes.
    pub lineage: LineageIndex,
    /// Outcome records from the configured store (empty when no
    /// store is configured). The store file stays canonical; this
    /// is the same rebuildable projection as the rest of the index,
    /// refreshed on rebuild.
    pub outcomes: Vec<OutcomeRecord>,
    /// Registered repos.
    pub repos: Vec<FleetRepo>,
    /// Configured roots skipped at build because the path does
    /// not exist (skip-and-warn cure, 2026-12-17). Carried in
    /// the index so the skip is surfaced (startup banner and
    /// memory_status), never a silent drop — the same pattern
    /// as `claim_refusals`. Holds the paths as configured: a
    /// missing path has no canonical form to record.
    pub skipped_roots: Vec<PathBuf>,
}

fn walk_md_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > WALK_DEPTH_MAX || out.len() >= WALK_FILES_MAX {
        return;
    }
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    for path in paths {
        if out.len() >= WALK_FILES_MAX {
            return;
        }
        if path.is_dir() {
            walk_md_files(&path, depth + 1, out);
        } else if path.extension().map(|e| e == "md").unwrap_or(false) {
            out.push(path);
        }
    }
}

fn entry_title(text: &str, fallback: &str) -> String {
    for line in text.lines() {
        let t = line.trim();
        if let Some(h) = t.strip_prefix("# ") {
            return h.trim().to_string();
        }
    }
    fallback.to_string()
}

/// Text normalization for promotion matching (F-1): trim, and drop
/// trailing promote-attestation comment lines (the server wrapper
/// appends one to the curated target after `memory_promote` merges —
/// the archive copy never carries it).
fn normalized_record_text(text: &str) -> String {
    let mut t = text.trim_end().to_string();
    loop {
        let trimmed = t.trim_end();
        match trimmed.rfind('\n') {
            Some(pos) => {
                let last = trimmed[pos + 1..].trim();
                if last.starts_with("<!-- bloch:promote-attestation ") && last.ends_with("-->") {
                    t = trimmed[..pos].to_string();
                } else {
                    return trimmed.to_string();
                }
            }
            None => {
                let last = trimmed.trim();
                if last.starts_with("<!-- bloch:promote-attestation ") && last.ends_with("-->") {
                    return String::new();
                }
                return trimmed.to_string();
            }
        }
    }
}

/// Mark archive entries whose record text now lives in a curated
/// file of the same repo (write-path audit F-1: dual presence). The
/// match is exact after normalization, against each promoted segment
/// of each curated file — proof, not resemblance: a near-duplicate
/// archive record is a different record and keeps serving.
fn mark_superseded_promoted_copies(entries: &mut [MemoryEntry]) {
    const CURATED: [&str; 4] = [
        ".ai/memory/decisions.md",
        ".ai/memory/patterns.md",
        ".ai/memory/current.md",
        ".ai/memory/lessons.md",
    ];
    let mut segments: Vec<(String, String)> = Vec::new(); // (entry id, normalized segment)
    for e in entries.iter() {
        if CURATED.contains(&e.rel.as_str()) {
            for seg in crate::roadmap::promoted_segments(&e.text) {
                let norm = normalized_record_text(seg);
                if !norm.is_empty() {
                    segments.push((e.id.clone(), norm));
                }
            }
        }
    }
    if segments.is_empty() {
        return;
    }
    for e in entries.iter_mut() {
        if e.state != "archive" {
            continue;
        }
        let norm = normalized_record_text(&e.text);
        if norm.is_empty() {
            continue;
        }
        if let Some((id, _)) = segments.iter().find(|(_, s)| *s == norm) {
            e.superseded_by = Some(id.clone());
        }
    }
}

fn parse_checklist(text: &str, entries: &[MemoryEntry], repo: &str) -> TrackerData {
    let mut generation: u64 = 1;
    let mut sections: Vec<TrackerSection> = Vec::new();
    let mut overclaims: Vec<String> = Vec::new();
    let mut uncited_done = 0usize;
    let mut in_frontmatter = false;
    let mut frontmatter_done = false;
    for line in text.lines() {
        let t = line.trim();
        if !frontmatter_done && t == "---" {
            if in_frontmatter {
                frontmatter_done = true;
            }
            in_frontmatter = !in_frontmatter;
            continue;
        }
        if in_frontmatter {
            if let Some(v) = t.strip_prefix("tracker_generation:") {
                generation = v.trim().parse().unwrap_or(1);
            }
            continue;
        }
        if let Some(h) = t.strip_prefix("## ") {
            sections.push(TrackerSection {
                done: 0,
                doing: 0,
                name: h.trim().to_string(),
                open: 0,
            });
            continue;
        }
        let status = if t.starts_with("- [x]") || t.starts_with("- [X]") {
            Some('x')
        } else if t.starts_with("- [~]") {
            Some('~')
        } else if t.starts_with("- [ ]") {
            Some(' ')
        } else {
            None
        };
        if let Some(st) = status {
            if sections.is_empty() {
                sections.push(TrackerSection {
                    done: 0,
                    doing: 0,
                    name: "(top)".to_string(),
                    open: 0,
                });
            }
            let sec = sections.last_mut().unwrap();
            match st {
                'x' => sec.done += 1,
                '~' => sec.doing += 1,
                _ => sec.open += 1,
            }
            if st == 'x' {
                if let Some(pos) = t.find("memory:") {
                    let cite: String = t[pos + "memory:".len()..]
                        .chars()
                        .take_while(|c| !c.is_whitespace() && *c != ')' && *c != ']')
                        .collect();
                    let resolved = entries.iter().any(|e| {
                        e.repo == repo
                            && e.state == "promoted"
                            && (e.rel.ends_with(&cite) || e.id.ends_with(&cite))
                    });
                    if !resolved && overclaims.len() < 20 {
                        overclaims.push(t.chars().take(160).collect());
                    }
                } else {
                    uncited_done += 1;
                }
            }
        }
    }
    TrackerData {
        generation,
        overclaims,
        sections,
        uncited_done,
    }
}

/// Parse the idea register's markdown table rows.
pub fn parse_ideas(text: &str) -> Vec<IdeaEntry> {
    let mut ideas = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if !t.starts_with('|') || !t.contains("IDEA-") {
            continue;
        }
        let cells: Vec<String> = t
            .split('|')
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty())
            .collect();
        if cells.len() < 4 || !cells[0].starts_with("IDEA-") {
            continue;
        }
        let aliases = if cells.len() >= 5 {
            cells[4]
                .split(',')
                .map(|a| a.trim().to_string())
                .filter(|a| !a.is_empty())
                .collect()
        } else {
            Vec::new()
        };
        ideas.push(IdeaEntry {
            aliases,
            home: cells[2].clone(),
            id: cells[0].clone(),
            state: cells[3].clone(),
            statement: cells[1].clone(),
        });
    }
    ideas
}

impl FleetIndex {
    /// Build the index from the files under the configured roots.
    /// Pure projection: no state survives a rebuild, by design.
    pub fn build(config: &ServerConfig, policy: &AppaPolicy) -> Result<FleetIndex> {
        let mut repos: Vec<FleetRepo> = Vec::new();
        let mut entries: Vec<MemoryEntry> = Vec::new();
        let mut claims: Vec<crate::claims::Claim> = Vec::new();
        let mut claim_refusals: Vec<crate::claims::ClaimRefusal> = Vec::new();
        let mut lessons: Vec<LessonEntry> = Vec::new();
        // (repo, task, signature, content label) of fail events, the
        // evidence for lesson→derived_from→signature edges.
        let mut attempt_fails: Vec<(String, String, String, ContentLabel)> = Vec::new();
        // Configured roots skipped as missing (skip-and-warn,
        // 2026-12-17), recorded as configured.
        let mut skipped_roots: Vec<PathBuf> = Vec::new();

        for root_raw in &config.roots {
            // Skip-and-warn (2026-12-17): a configured root whose
            // path does not exist is skipped and carried in the
            // index for surfacing, never a fatal startup error —
            // one renamed or moved tree must not kill serve.
            // Every other guard failure (an unreadable path, the
            // private-memory refusal) stays fatal, unchanged:
            // the skip matches the canonicalize NotFound only.
            let root = match guard_root(root_raw) {
                Ok(root) => root,
                Err(BlochError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
                    skipped_roots.push(root_raw.clone());
                    continue;
                }
                Err(e) => return Err(e),
            };
            let name = repo_name_of(&root);
            let lane = policy
                .repo_lanes
                .get(&name)
                .copied()
                .unwrap_or_else(|| repo_lane(&root));

            // Memory entries.
            let mem_dir = root.join(".ai").join("memory");
            let mut files: Vec<PathBuf> = Vec::new();
            if mem_dir.is_dir() {
                walk_md_files(&mem_dir, 0, &mut files);
            }
            let mut repo_entries: Vec<MemoryEntry> = Vec::new();
            for path in &files {
                let fname = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                if is_secret_shaped(&fname) {
                    continue;
                }
                let rel = path
                    .strip_prefix(&root)
                    .map(|r| r.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default();
                let raw = match std::fs::read_to_string(path) {
                    Ok(c) => c,
                    Err(_) => continue,
                };
                let text: String = raw.chars().take(ENTRY_TEXT_MAX).collect();
                let state = if rel.contains("/inbox/") {
                    "inbox"
                } else if rel.contains("/archive/") {
                    "archive"
                } else {
                    "promoted"
                };
                let (scope, subject) = crate::roadmap::parse_record_fields(&text);
                // Curated files are multi-record containers (promote
                // merges records into them): their label is the
                // EFFECTIVE label — the most restrictive segment's
                // (write-path audit F-1). Every other file keeps the
                // plain stamp parse.
                let curated = matches!(
                    rel.as_str(),
                    ".ai/memory/decisions.md"
                        | ".ai/memory/patterns.md"
                        | ".ai/memory/current.md"
                        | ".ai/memory/lessons.md"
                );
                let label = if curated {
                    crate::roadmap::effective_label(&text, lane)
                } else {
                    parse_label_frontmatter(&text, lane)
                };
                repo_entries.push(MemoryEntry {
                    id: format!("{}:{}", name, rel),
                    label,
                    rel,
                    repo: name.clone(),
                    scope,
                    state: state.to_string(),
                    subject,
                    superseded_by: None,
                    title: entry_title(&text, &fname),
                    text,
                });
            }
            mark_superseded_promoted_copies(&mut repo_entries);

            // Lessons: lessons.md + attempt-fix records (inbox + archive).
            // Superseded archive copies are skipped (F-1): the record
            // serves once, from its curated home.
            let lessons_rel = ".ai/memory/lessons.md".to_string();
            for e in &repo_entries {
                if e.superseded_by.is_some() {
                    continue;
                }
                if e.rel == lessons_rel {
                    lessons.push(LessonEntry {
                        label: e.label.clone(),
                        repo: name.clone(),
                        scope: e.scope,
                        source: e.rel.clone(),
                        subject: e.subject.clone(),
                        task: None,
                        text: e.text.clone(),
                    });
                } else if e.rel.contains("attempt-fix") {
                    let task = e
                        .rel
                        .split("attempt-fix-")
                        .nth(1)
                        .map(|s| s.trim_end_matches(".md").to_uppercase());
                    let subject = if e.subject.is_empty() {
                        task.clone().unwrap_or_default()
                    } else {
                        e.subject.clone()
                    };
                    lessons.push(LessonEntry {
                        label: e.label.clone(),
                        repo: name.clone(),
                        scope: e.scope,
                        source: e.rel.clone(),
                        subject,
                        task,
                        text: e.text.clone(),
                    });
                }
            }
            entries.extend(repo_entries.iter().cloned());

            // Claims (B1): this repo's claims.jsonl, resolved
            // through the one agent-home seam. A malformed line
            // fails the build — fail-closed, because the file is
            // evidence and a corrupt line is never a silent skip
            // (the outcome-store rule).
            if let Some(cpath) = crate::claims::claims_file_for(&root) {
                let rel = cpath
                    .strip_prefix(&root)
                    .map(|r| r.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default();
                let text = std::fs::read_to_string(&cpath).map_err(|e| {
                    crate::BlochError::GitFailed(format!(
                        "claims ingest failed: {name}:{rel}: unreadable: {e}"
                    ))
                })?;
                let (mut repo_claims, mut repo_refusals) =
                    crate::claims::parse_claims_file(&name, &rel, &text, lane).map_err(|e| {
                        crate::BlochError::GitFailed(format!("claims ingest failed: {e}"))
                    })?;
                claims.append(&mut repo_claims);
                claim_refusals.append(&mut repo_refusals);
            }

            // Tracker.
            let tracker = std::fs::read_to_string(root.join("CHECKLIST.md"))
                .ok()
                .map(|text| parse_checklist(&text, &repo_entries, &name));
            let generation = tracker.as_ref().map(|t| t.generation).unwrap_or(1);

            // Roadmap rollup.
            let roadmap = roadmap_status(&root).ok().map(|st| RoadmapRollup {
                current_phase: st.current_phase,
                green: st.green,
                kind: st.kind.clone(),
                live: st.live.clone(),
                next_open: st.next_open.clone(),
                percent: st.percent,
                phases: st.phases.clone(),
                total: st.total,
            });

            // Fail events for this repo (lineage edge evidence).
            for ev in read_attempts(&root) {
                if ev.event == "fail" && !ev.signature.is_empty() {
                    attempt_fails.push((
                        name.clone(),
                        ev.task.clone(),
                        ev.signature.clone(),
                        ev.content_label,
                    ));
                }
            }

            repos.push(FleetRepo {
                generation,
                lane,
                name,
                roadmap,
                root,
                tracker,
            });
        }

        let ideas = config
            .ideas_path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|text| parse_ideas(&text))
            .unwrap_or_default();

        repos.sort_by(|a, b| a.name.cmp(&b.name));
        entries.sort_by(|a, b| a.id.cmp(&b.id));
        lessons.sort_by(|a, b| {
            (a.repo.clone(), a.source.clone()).cmp(&(b.repo.clone(), b.source.clone()))
        });

        // Outcome projection: the store file stays canonical; the
        // index holds the same rebuildable view as every other type.
        // A corrupt store fails the build — fail-closed, because the
        // store is evidence and a corrupt line is never a silent skip.
        let outcomes = match &config.outcomes_path {
            Some(path) => read_outcomes(path).map_err(|e| {
                crate::BlochError::GitFailed(format!("outcome store unreadable: {e}"))
            })?,
            None => Vec::new(),
        };

        // Lineage derivation (round 2): edges come only from fields
        // the records carry structurally — lesson task fields,
        // fail-event signatures on the same repo+task, outcome skill
        // lists, and the outcomes' optional task field. Nothing is
        // inferred from text or co-occurrence.
        let mut lesson_tasks: Vec<(usize, String)> = Vec::new();
        let mut lesson_signatures: Vec<(usize, String, ContentLabel)> = Vec::new();
        for (idx, lesson) in lessons.iter().enumerate() {
            if let Some(task) = &lesson.task {
                lesson_tasks.push((idx, task.clone()));
                for (repo, ev_task, sig, label) in &attempt_fails {
                    if repo == &lesson.repo
                        && ev_task == task
                        && !lesson_signatures.contains(&(idx, sig.clone(), *label))
                    {
                        lesson_signatures.push((idx, sig.clone(), *label));
                    }
                }
            }
        }
        lesson_signatures.sort_by(|a, b| {
            (a.0, a.1.as_str(), a.2.as_str()).cmp(&(b.0, b.1.as_str(), b.2.as_str()))
        });
        let mut outcome_skills: Vec<(usize, String)> = Vec::new();
        let mut outcome_tasks: Vec<(usize, String)> = Vec::new();
        for (idx, rec) in outcomes.iter().enumerate() {
            for skill in &rec.skills {
                outcome_skills.push((idx, skill.clone()));
            }
            if let Some(task) = &rec.task {
                outcome_tasks.push((idx, task.clone()));
            }
        }

        // Claims resolution (B1): canonical source order, then
        // supersession. A cycle fails the build (corrupt data,
        // named); ambiguous-target edges stay unstamped and are
        // counted in memory_status, never guessed.
        claims.sort_by(|a, b| {
            (a.repo.as_str(), a.origin_file.as_str(), a.line).cmp(&(
                b.repo.as_str(),
                b.origin_file.as_str(),
                b.line,
            ))
        });
        claim_refusals.sort_by(|a, b| {
            (a.repo.as_str(), a.file.as_str(), a.line).cmp(&(
                b.repo.as_str(),
                b.file.as_str(),
                b.line,
            ))
        });
        crate::claims::resolve_supersession(&mut claims)
            .map_err(|e| crate::BlochError::GitFailed(format!("claims ingest failed: {e}")))?;

        Ok(FleetIndex {
            claims,
            claim_refusals,
            entries,
            ideas,
            lessons,
            lineage: LineageIndex {
                lesson_signatures,
                lesson_tasks,
                outcome_skills,
                outcome_tasks,
            },
            outcomes,
            repos,
            skipped_roots,
        })
    }

    /// Find a registered repo by name.
    pub fn repo(&self, name: &str) -> Option<&FleetRepo> {
        self.repos.iter().find(|r| r.name == name)
    }
}

fn query_tokens(query: &str) -> Vec<String> {
    query
        .to_ascii_lowercase()
        .split_whitespace()
        .map(|t| t.to_string())
        .collect()
}

fn text_matches(haystack: &str, tokens: &[String]) -> bool {
    let lc = haystack.to_ascii_lowercase();
    tokens.iter().all(|t| lc.contains(t.as_str()))
}

fn snippet(text: &str, tokens: &[String]) -> String {
    let lc = text.to_ascii_lowercase();
    let mut start = 0usize;
    for t in tokens {
        if let Some(pos) = lc.find(t.as_str()) {
            start = pos.saturating_sub(60);
            break;
        }
    }
    let window: String = text.chars().skip(start).take(SNIPPET_MAX).collect();
    window.replace('\n', " ")
}

// ---------------------------------------------------------------------------
// Tool surface (23 tools, annotations from birth)
// ---------------------------------------------------------------------------

mod tools {
    use serde_json::{json, Value};

    fn read() -> Value {
        json!({
            "readOnlyHint": true, "destructiveHint": false,
            "idempotentHint": true, "openWorldHint": false
        })
    }

    fn write() -> Value {
        json!({
            "readOnlyHint": false, "destructiveHint": false,
            "idempotentHint": false, "openWorldHint": false
        })
    }

    fn obj(props: Value, required: Vec<&str>) -> Value {
        json!({
            "type": "object", "properties": props, "required": required,
            "additionalProperties": false
        })
    }

    fn s(desc: &str) -> Value {
        json!({"type": "string", "description": desc})
    }

    fn e(desc: &str, values: Vec<&str>) -> Value {
        json!({"type": "string", "description": desc, "enum": values})
    }

    #[allow(dead_code)]
    #[derive(mcp_derive::ToolDefinitions)]
    pub(super) enum Tool {
        /// Read. Cross-repo search over indexed .ai/memory entries, lane-filtered server-side (nsfw hidden from general-only callers).
        #[tool(
        name = "memory_search",
        schema = obj(json!({
                "query": s("Search text (all tokens match)."),
                "repo": s("Repo filter"),
                "state": e("State filter.", vec!["inbox", "promoted", "archive"]),
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"]),
                "limit": {"type": "integer", "minimum": 1, "maximum": 50}
            }), vec!["query"]),
        annotations = read()
    )]
        MemorySearch,
        /// Read. One memory entry by id (<repo>:<rel path>): label, state, text. Lane-filtered.
        #[tool(
        name = "memory_get",
        schema = obj(json!({
                "id": s("Entry id from memory_search"),
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"])
            }), vec!["id"]),
        annotations = read()
    )]
        MemoryGet,
        /// Read. Structured claims (claims.jsonl) across registered repos, lane-filtered server-side (nsfw hidden from general-only callers). Default serves current truth only: superseded claims are excluded unless include_superseded is set; every claim carries its supersession state (supersedes / superseded_by).
        #[tool(
        name = "memory_claims",
        schema = obj(json!({
                "subject": s("Subject filter (exact)."),
                "predicate": s("Predicate filter (exact)."),
                "repo": s("Repo filter"),
                "include_superseded": {"type": "boolean", "description": "Serve superseded claims too (default false: current truth only)."},
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"]),
                "limit": {"type": "integer", "minimum": 1, "maximum": 50}
            }), vec![]),
        annotations = read()
    )]
        MemoryClaims,
        /// Read. One claim by id, with its full supersession chain (ancestors via supersedes, descendants via superseded_by) and its source provenance — the "how do you know that?" surface. Lane law is per-hop: an invisible hop ends the walk without being named. An id matching several claims is refused by name (claim_id_ambiguous) unless repo narrows it to one.
        #[tool(
        name = "memory_explain",
        schema = obj(json!({
                "claim_id": s("Claim id (from memory_claims)."),
                "repo": s("Repo filter (disambiguates a colliding id)."),
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"])
            }), vec!["claim_id"]),
        annotations = read()
    )]
        MemoryExplain,
        /// Read. Fleet memory status: the chunk-index census (files indexed, chunks, files re-chunked vs ledger-reused by the last build, the store path), per-repo HEAD commits, and the claims census for the caller's clearance (total, current, unresolved supersession edges) plus the global ingest-refusal count.
        #[tool(
        name = "memory_status",
        schema = obj(json!({
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"])
            }), vec![]),
        annotations = read()
    )]
        MemoryStatus,
        /// Write, inbox only. File a memory entry into a repo's .ai/memory/inbox. Requires the repo's current fencing generation + a live MATE lease. Cannot promote, touch promoted entries, or CHECKLIST.md. Nsfw content into a general-lane repo refused (lane wall). The filed candidate is SHA-256 hash-bound at propose time (bloch:content_sha256 marker in the record; the hash is returned as content_sha256).
        #[tool(
        name = "memory_propose",
        schema = obj(json!({
                "repo": s("Target repo"),
                "agent": s("Proposer (lease holder)."),
                "topic": s("Topic slug (inbox file)."),
                "content": s("Entry content (markdown)"),
                "generation": {"type": "integer", "minimum": 0, "description": "Repo's current fencing generation."},
                "content_label": e("Claimed label (needs label_evidence).", vec!["sfw", "nsfw"]),
                "label_evidence": s("Label evidence."),
                "source_repo": s("Cross-repo source repo; its lane stamps origin_lane.")
            }), vec!["repo", "agent", "topic", "content", "generation"]),
        annotations = write()
    )]
        MemoryPropose,
        /// Gated write. Promote an inbox entry to a curated file. Promoter: pax or owner, never the proposer; evidence must resolve. Birth-metadata gate (D-1030): missing origin_lane/content_label refused (unlabeled_candidate). Lane wall (SPEC §9): effective-nsfw candidate refused into a general-lane repo (lane_wall_refusal). nsfw->sfw reclassification only here, with reclassify_evidence. Hash binding: the candidate's bytes must match the propose-time SHA-256 — no marker refused (proposal_hash_missing), changed bytes refused (proposal_hash_mismatch, both hashes named). A landed promotion appends a bloch:promote-attestation record (verified hash, propose-time hash, promoter, repo git identity, server OS user) to the target file and returns it as attestation. Signet arm: when the server pins a signet CA, principal_cert (hex signetcert/1, principal bloch-promoter) is required and signetd attests the promotion (signetatt/1) before anything moves; the cert principal replaces the git identity as promoter of record and the attestation object is embedded in the record. When the server configures an Owner tap, owner_tap must accompany the certificate for cross-lane and reclassification promotions (Owner ruling 2026-12-02); same-lane promotions require no tap. Label homogeneity (F-1a, wrapper level): a plain promotion whose candidate label differs from the target file's effective label is refused (mixed_label_promote) -- promote never creates a mixed-label file; a declared reclassification is exempt, as the wrapper itself re-stamps the candidate under the gates above.
        #[tool(
        name = "memory_promote",
        schema = obj(json!({
                "repo": s("Repo"),
                "file": s("Inbox file."),
                "to": e("Target curated file.", vec!["decisions.md", "patterns.md", "current.md", "lessons.md"]),
                "promoter": e("Promoter.", vec!["pax", "owner"]),
                "evidence": s("Evidence: repo-relative path or commit:<sha>."),
                "reclassify_to": e("Reclassify to.", vec!["sfw", "nsfw"]),
                "reclassify_evidence": s("Evidence (required with reclassify_to)."),
                "principal_cert": s("Hex signetcert/1 principal certificate (principal bloch-promoter). Required when the server pins a signet CA; refused on an unconfigured server."),
                "owner_tap": s("Per-act Owner tap; required only when the server configures a tap code, and then only for cross-lane or reclassification promotions.")
            }), vec!["repo", "file", "to", "promoter", "evidence"]),
        annotations = write()
    )]
        MemoryPromote,
        /// Read. Tracker rollup for one repo (CHECKLIST.md): section counts, fencing generation, overclaims (done items with missing/unpromoted cited evidence).
        #[tool(
        name = "tracker_state",
        schema = obj(json!({"repo": s("Repo")}), vec!["repo"]),
        annotations = read()
    )]
        TrackerState,
        /// Read. tracker_state for every registered repo (progress-board order if configured).
        #[tool(
        name = "tracker_rollup",
        schema = obj(json!({}), vec![]),
        annotations = read()
    )]
        TrackerRollup,
        /// Read. Anti-duplication pre-flight over the idea register (ID, statement, or alias). Returns the entry or an explicit no-match.
        #[tool(
        name = "idea_lookup",
        schema = obj(json!({"query": s("IDEA id, statement fragment, or alias")}), vec!["query"]),
        annotations = read()
    )]
        IdeaLookup,
        /// Gated write. Register a new idea (server assigns the next sequential ID, never reused). Registrar: pax or owner. A colliding alias is refused as a suspected duplicate.
        #[tool(
        name = "idea_register",
        schema = obj(json!({
                "statement": s("One-line idea statement"),
                "home": s("The idea's home."),
                "aliases": {"type": "array", "items": {"type": "string"}},
                "registrar": e("Registrar.", vec!["pax", "owner"])
            }), vec!["statement", "home", "registrar"]),
        annotations = write()
    )]
        IdeaRegister,
        /// Read. Cross-repo lessons search: lessons.md, promoted attempt-fix entries, attempt aggregates (confidence trajectories, mean time-to-green). Lane-filtered.
        #[tool(
        name = "lessons_search",
        schema = obj(json!({
                "query": s("Search text (all tokens match)."),
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"]),
                "limit": {"type": "integer", "minimum": 1, "maximum": 50}
            }), vec!["query"]),
        annotations = read()
    )]
        LessonsSearch,
        /// Read. Derived-lineage traversal over lessons (lineage spike round 2): exactly one question per call — `signature` asks for all lessons derived from that failure signature; `skill` asks for lessons on tasks where that skill's recorded outcome was negative (failed or abandoned). Edges are derived at index build from structural fields only. Lane law is per-hop: every node and evidencing edge on a path must be visible to the caller's clearance, and counts cover visible paths only — a general-only caller never learns restricted material exists.
        #[tool(
        name = "lessons_lineage",
        schema = obj(json!({
                "signature": s("Failure signature: lessons derived from it (question 1)."),
                "skill": s("Skill id: lessons on tasks where its outcome was negative (question 2)."),
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"]),
                "limit": {"type": "integer", "minimum": 1, "maximum": 50}
            }), vec![]),
        annotations = read()
    )]
        LessonsLineage,
        /// Read. Roadmap rollup for one repo (.ai/roadmap.md): % green per phase, next open task, live attempts with elapsed time, recent lessons.
        #[tool(
        name = "roadmap_state",
        schema = obj(json!({"repo": s("Repo")}), vec!["repo"]),
        annotations = read()
    )]
        RoadmapState,
        /// Read. roadmap_state for every bloch-initialised repo (v1 progress).
        #[tool(
        name = "roadmap_rollup",
        schema = obj(json!({}), vec![]),
        annotations = read()
    )]
        RoadmapRollup,
        /// Write. Append a finished run's outcome record (INDEX 2.3). Labels enforced at write: missing origin_lane/content_label/evidence refused (unlabelled_outcome); no verification (missing_verification); no result (missing_result). Nothing defaulted.
        #[tool(
        name = "outcome_record",
        schema = obj(json!({
                "outcome_id": s("Unique outcome id (never reused)."),
                "server": s("Producing server."),
                "asked": s("The ask (max 4000 chars)."),
                "produced": {"type": "array", "description": "Artifacts produced (each with sha256).", "items": {"type": "object", "properties": {"path": {"type": "string"}, "sha256": {"type": "string", "description": "64 lowercase hex chars"}}, "required": ["path", "sha256"], "additionalProperties": false}},
                "result": e("Outcome.", vec!["ok", "failed", "abandoned"]),
                "verification": e("Verification.", vec!["self_reported", "tool_checked", "independently_cross_checked", "owner_judged"]),
                "cost": {"type": "object", "description": "Run cost (0 = unmetered).", "properties": {"wall_secs": {"type": "integer", "minimum": 0}, "tokens": {"type": "integer", "minimum": 0}, "disk_bytes": {"type": "integer", "minimum": 0}}, "additionalProperties": false},
                "skills": {"type": "array", "description": "Skill ids.", "items": {"type": "string"}},
                "task": s("Optional roadmap task id (R-###) the run served; absent = unjoined."),
                "origin_lane": e("Birth lane.", vec!["general", "restricted", "qompassai", "ntranch"]),
                "content_label": e("Birth label.", vec!["sfw", "nsfw"]),
                "evidence": s("Label evidence (required, never empty).")
            }), vec!["outcome_id", "server", "asked", "result", "verification", "origin_lane", "content_label", "evidence"]),
        annotations = write()
    )]
        OutcomeRecord,
        /// Read. Recent outcome records, newest last, lane-filtered (nsfw hidden from general-only callers). count = visible total; outcomes = bounded tail page.
        #[tool(
        name = "outcome_list",
        schema = obj(json!({
                "server": s("Producing-server filter"),
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"]),
                "limit": {"type": "integer", "minimum": 1, "maximum": 50}
            }), vec![]),
        annotations = read()
    )]
        OutcomeList,
        /// Write. Add a governed, model-facing fact record to the edit-record store (NEW-1, storey 1). The label is decided at write under bloch law from the claim + evidence; a record whose decided label is nsfw is refused (nsfw_label_refused) — this build's store never holds one. Storey 1 only: no hidden-state keys, no embeddings, no logit access.
        #[tool(
        name = "editrecord_add",
        schema = obj(json!({
                "id": s("Record id (slug: lowercase ASCII, digits, '-' or '_')."),
                "subjects": {"type": "array", "description": "Verbatim trigger strings (1-16); any one appearing in the match window fires the record.", "items": {"type": "string"}, "minItems": 1, "maxItems": 16},
                "answer": s("The fact payload surfaced on a match."),
                "source": s("Provenance: where this fact came from (required)."),
                "content_label": e("Claimed label (decided with label_evidence).", vec!["sfw", "nsfw"]),
                "label_evidence": s("Evidence for the claimed label.")
            }), vec!["id", "subjects", "answer", "source"]),
        annotations = write()
    )]
        EditrecordAdd,
        /// Write. Replace an existing edit record's subjects, answer, provenance, and label (same write gate as editrecord_add). The creation stamp is preserved. An absent id is refused (editrecord_not_found), never silently inserted.
        #[tool(
        name = "editrecord_replace",
        schema = obj(json!({
                "id": s("Record id to replace."),
                "subjects": {"type": "array", "description": "Verbatim trigger strings (1-16).", "items": {"type": "string"}, "minItems": 1, "maxItems": 16},
                "answer": s("The corrected fact payload."),
                "source": s("Provenance: where this fact came from (required)."),
                "content_label": e("Claimed label (decided with label_evidence).", vec!["sfw", "nsfw"]),
                "label_evidence": s("Evidence for the claimed label.")
            }), vec!["id", "subjects", "answer", "source"]),
        annotations = write()
    )]
        EditrecordReplace,
        /// Write. Remove an edit record by id, returning what was removed. An absent id is refused (editrecord_not_found), never a silent no-op.
        #[tool(
        name = "editrecord_remove",
        schema = obj(json!({
                "id": s("Record id to remove.")
            }), vec!["id"]),
        annotations = write()
    )]
        EditrecordRemove,
        /// Read. Every edit record, sorted by id. All stored records are sfw by the write gate, so no clearance filter applies.
        #[tool(
        name = "editrecord_list",
        schema = obj(json!({}), vec![]),
        annotations = read()
    )]
        EditrecordList,
        /// Read. Verbatim-subject match over the trailing policy window of the supplied text (window length is a store policy constant, never a caller parameter). Returns each firing record with the subject that fired and its policy-rendered injection string. The store returns records; callers decide what to do with them.
        #[tool(
        name = "editrecord_match",
        schema = obj(json!({
                "text": s("Text to match against (the recent context window).")
            }), vec!["text"]),
        annotations = read()
    )]
        EditrecordMatch,
        /// Write. Register a working seat (a git worktree or lane seat dir) in the seat registry, or update the existing registration for the same path. The path must exist. Git facts (repo remote, branch, head) are probed from the seat; the base defaults to the head at registration. The label is decided at write under bloch law from the seat repo's own lane plus the claim and its supporting material.
        #[tool(
        name = "seat_register",
        schema = obj(json!({
                "path": s("Seat directory (must exist)."),
                "purpose": s("Free-text purpose of the seat."),
                "tracker": s("Tracker entry: the lane/task identifier owning the seat."),
                "base_commit": s("Base commit the seat diverged from (default: head at registration)."),
                "content_label": e("Claimed label (decided with label_evidence).", vec!["sfw", "nsfw"]),
                "label_evidence": s("Evidence for the claimed label.")
            }), vec!["path", "purpose", "tracker"]),
        annotations = write()
    )]
        SeatRegister,
        /// Write. Close a registered seat: marks it closed and records the final head commit plus divergence against its base at close. An unregistered path is denied (seat_not_found), never a silent no-op.
        #[tool(
        name = "seat_close",
        schema = obj(json!({
                "path": s("Seat directory as registered.")
            }), vec!["path"]),
        annotations = write()
    )]
        SeatClose,
        /// Read. Census of registered seats visible to the caller's clearance (nsfw-labelled seats, purposes included, are withheld from general callers under bloch law), each with live divergence: head, commits ahead/behind base, touched files, and uncommitted byte mass. With sweep set, seat-shaped directories under the sweep roots that are NOT registered are reported as unregistered (path + git facts only); they are never auto-registered.
        #[tool(
        name = "seat_census",
        schema = obj(json!({
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"]),
                "include_closed": {"type": "boolean", "description": "Include closed seats (default live only)."},
                "sweep": {"type": "boolean", "description": "Sweep the seat roots for unregistered seat-shaped directories."},
                "sweep_roots": {"type": "array", "description": "Roots to sweep (default: ~/.work/seats and ~/.local/share/pax).", "items": {"type": "string"}}
            }), vec![]),
        annotations = read()
    )]
        SeatCensus,
        /// Read. Overlap between two live registered seats: the files both touched relative to their bases (git diff against base) — always the floor — plus, when the content-addressed SCIP index store holds an entry for a generation of both seats (HEAD tree, else base tree), the symbols both seats touch in their touched files, each annotated defined/referenced per seat. When either seat cannot resolve, symbol_level reports unavailable with a per-seat reason; the downgrade is never silent. A seat invisible to the caller's clearance is denied as seat_not_found.
        #[tool(
        name = "seat_overlap",
        schema = obj(json!({
                "a": s("First seat directory as registered."),
                "b": s("Second seat directory as registered."),
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"])
            }), vec!["a", "b"]),
        annotations = read()
    )]
        SeatOverlap,
        /// Read. One-query artefact resolution over the SQLite fact store: a NAME in (a lane id, tool, skill, repo, cell, corpus title, document), canonical path + state + provenance out. Status is resolved (the artefact stands as recorded), absent (a checked-and-not-found fact of record, distinct from never-indexed), ambiguous (the name names more than one artefact), or not_indexed (no entry; near-match candidates ride along). Label law applies: an nsfw-labelled artefact is indistinguishable from unindexed under general clearance.
        #[tool(
        name = "artefact_resolve",
        schema = obj(json!({
                "name": s("Artefact name (as an agent would ask for it)."),
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"])
            }), vec!["name"]),
        annotations = read()
    )]
        ArtefactResolve,
        /// Read. Query the append-only fact log (SQLite store): tracking facts (seats, tasks, scip generations, repos) and memory facts (claims) in one shape — (entity, attribute, value, generation, provenance). Current state by default (supersessions resolved in the store); current_only=false returns history with superseded flags. Generation filters a repo's facts to one tree-hash generation — the longitudinal read.
        #[tool(
        name = "fact_query",
        schema = obj(json!({
                "schema": e("Fact schema filter.", vec!["tracking", "memory"]),
                "entity": s("Entity filter (exact): seat:<path>, task:<id>, repo:<owner>/<repo>, artefact:<name-key>, or a claim subject."),
                "attribute": s("Attribute filter (exact): a claim predicate, a seat/task field, 'defines', ..."),
                "generation": s("Generation filter (exact): a SCIP tree-hash."),
                "current_only": {"type": "boolean", "description": "Current facts only (default true); false returns the full log with superseded flags."},
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"]),
                "limit": {"type": "integer", "minimum": 1, "maximum": 200}
            }), vec![]),
        annotations = read()
    )]
        FactQuery,
        /// Read. The dedup verb over the fact store: given a proposed piece of work (a name, a title, a subject), one query answers has it been done, is it in flight, by whom, when, in what state, and where the canonical record is — over lane/agent tasks, artefacts, and memory claims. Verdict (over strong matches): done > in_flight > blocked > exists (a strong artefact hit) > possible_match (candidates only) > no_match. This is the mechanical stop on duplicated work: ask before commissioning.
        #[tool(
        name = "work_dedup",
        schema = obj(json!({
                "subject": s("The proposed work: a name, title, or subject key."),
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"])
            }), vec!["subject"]),
        annotations = read()
    )]
        WorkDedup,
    }
}

/// The 21 tool definitions with full schemas and MCP annotations.
pub fn tool_definitions() -> serde_json::Value {
    tool_definitions_for(Profile::Full)
}

/// The served tool definitions for one [`Profile`]: the full
/// declared surface, filtered to the profile's membership. Every
/// retained tool object is byte-identical to its full-surface
/// form (the semantic-identity contract of the core split).
pub fn tool_definitions_for(profile: Profile) -> serde_json::Value {
    let mut definitions = tools::Tool::definitions();
    // MCP Apps (SEP-1865): `tracker_rollup` is the rollup board's
    // primary backing tool, so its definition carries the tool-to-UI
    // link (`_meta.ui.resourceUri`) the served surface carries.
    // Declaring it here -- the single source the rmcp conversion
    // reads -- keeps the definitions and the served tools identical.
    if let Some(tools) = definitions.as_array_mut() {
        for tool in tools.iter_mut() {
            if tool.get("name").and_then(|n| n.as_str()) == Some("tracker_rollup") {
                if let Some(obj) = tool.as_object_mut() {
                    obj.insert(
                        "_meta".to_string(),
                        serde_json::Value::Object(crate::app::tool_ui_meta().0),
                    );
                }
            }
        }
    }
    if let Some(tools) = definitions.as_array_mut() {
        tools.retain(|tool| {
            profile.includes(tool.get("name").and_then(|n| n.as_str()).unwrap_or(""))
        });
    }
    definitions
}

// ---------------------------------------------------------------------------
// Server + tool dispatch
// ---------------------------------------------------------------------------

/// The MCP server: config + policy + a rebuildable index over the files.
pub struct McpServer {
    /// Persistent chunk index over the memory entries (B2):
    /// heading-aware chunks + the content-hash ledger.
    pub chunks: crate::index::ChunkIndex,
    /// Server configuration.
    pub config: ServerConfig,
    /// The current index projection.
    pub index: FleetIndex,
    /// Policy-as-data (lanes, clearances, leases).
    pub policy: AppaPolicy,
}

type ToolResult = std::result::Result<serde_json::Value, String>;

fn arg_str(args: &serde_json::Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

fn arg_limit(args: &serde_json::Value) -> usize {
    args.get("limit")
        .and_then(|v| v.as_u64())
        .map(|n| (n as usize).clamp(1, SEARCH_LIMIT_MAX))
        .unwrap_or(20)
}

/// Render one claim for the wire: the recorded fact, its
/// supersession state, and its ingest provenance (repo, origin
/// file + line, birth label).
fn claim_json(c: &crate::claims::Claim) -> serde_json::Value {
    serde_json::json!({
        "confidence": c.confidence,
        "content_label": c.label.content_label.as_str(),
        "evidence": c.label.evidence,
        "id": c.id,
        "kind": c.kind,
        "line": c.line,
        "origin_file": c.origin_file,
        "origin_lane": c.label.origin_lane.as_str(),
        "predicate": c.predicate,
        "recorded_at": c.recorded_at,
        "repo": c.repo,
        "source": c.source,
        "subject": c.subject,
        "superseded_by": c.superseded_by,
        "supersedes": c.supersedes,
        "value": c.value,
    })
}

impl McpServer {
    /// Build a server: guard every root, load policy, build the index.
    pub fn new(config: ServerConfig) -> Result<McpServer> {
        let policy = Self::load_policy(&config);
        let index = FleetIndex::build(&config, &policy)?;
        let chunks = crate::index::ChunkIndex::build(
            &index.entries,
            &config.roots,
            config.index_dir.clone(),
        );
        Ok(McpServer {
            chunks,
            config,
            index,
            policy,
        })
    }

    /// Load the policy + board-export leases from the configured
    /// files — the parse [`McpServer::new`] performs at startup.
    /// A missing or unreadable file contributes nothing, exactly
    /// as at startup.
    fn load_policy(config: &ServerConfig) -> AppaPolicy {
        let mut policy = AppaPolicy::default();
        if let Some(path) = &config.policy_path {
            if let Ok(text) = std::fs::read_to_string(path) {
                policy = parse_policy(&text);
            }
        }
        if let Some(path) = &config.leases_path {
            if let Ok(text) = std::fs::read_to_string(path) {
                let extra = parse_policy(&text);
                policy.leases.extend(extra.leases);
                for (k, v) in extra.clearances {
                    policy.clearances.insert(k, v);
                }
                for (k, v) in extra.repo_lanes {
                    policy.repo_lanes.insert(k, v);
                }
            }
        }
        policy
    }

    /// Re-read the policy + lease files so leases issued after
    /// this process started are honoured without a restart (the
    /// `--leases` file is the attention board's export, written by
    /// phlow's `flow_attention_lease`; a serve process started
    /// before issuance would otherwise never see the lease).
    /// Fail-closed: when a configured file cannot be read, the
    /// in-memory policy is kept — no new authority can appear from
    /// a failed read, and in-memory leases still expire by the
    /// clock check in the propose gate.
    fn refresh_policy(&mut self) {
        if self.config.policy_path.is_none() && self.config.leases_path.is_none() {
            return;
        }
        for path in [&self.config.policy_path, &self.config.leases_path]
            .into_iter()
            .flatten()
        {
            if std::fs::read_to_string(path).is_err() {
                return;
            }
        }
        self.policy = Self::load_policy(&self.config);
    }

    /// Rebuild the index from the files (M1 rebuild proof + post-write
    /// refresh). Identical files → identical answers.
    pub fn rebuild(&mut self) -> Result<()> {
        self.index = FleetIndex::build(&self.config, &self.policy)?;
        self.chunks = crate::index::ChunkIndex::build(
            &self.index.entries,
            &self.config.roots,
            self.config.index_dir.clone(),
        );
        Ok(())
    }

    fn clearance_for(&self, args: &serde_json::Value) -> Clearance {
        if let Some(caller) = arg_str(args, "caller") {
            if let Some(c) = self.policy.clearances.get(&caller) {
                return *c;
            }
        }
        match arg_str(args, "clearance").as_deref() {
            Some("restricted") | Some("all") => Clearance::All,
            // Legacy alias (read-only back-compat, pre-0.3 callers).
            Some("ntranch") => Clearance::All,
            _ => Clearance::GeneralOnly,
        }
    }

    fn repo_required(&self, args: &serde_json::Value) -> std::result::Result<&FleetRepo, String> {
        let name = arg_str(args, "repo").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'repo'".to_string(),
            ))
        })?;
        self.index
            .repo(&name)
            .ok_or_else(|| String::from(McpRefusal::RepoNotFound(name)))
    }

    /// Dispatch one tool call. Errors are typed strings
    /// (`kind: detail`) returned as MCP `isError` results by the RPC layer.
    pub fn call_tool(&mut self, name: &str, args: &serde_json::Value) -> ToolResult {
        match name {
            "memory_search" => self.tool_memory_search(args),
            "memory_get" => self.tool_memory_get(args),
            "memory_claims" => self.tool_memory_claims(args),
            "memory_explain" => self.tool_memory_explain(args),
            "memory_status" => self.tool_memory_status(args),
            "memory_propose" => self.tool_memory_propose(args),
            "memory_promote" => self.tool_memory_promote(args),
            "tracker_state" => self.tool_tracker_state(args),
            "tracker_rollup" => self.tool_tracker_rollup(args),
            "idea_lookup" => self.tool_idea_lookup(args),
            "idea_register" => self.tool_idea_register(args),
            "lessons_search" => self.tool_lessons_search(args),
            "lessons_lineage" => self.tool_lessons_lineage(args),
            "roadmap_state" => self.tool_roadmap_state(args),
            "roadmap_rollup" => self.tool_roadmap_rollup(args),
            "outcome_record" => self.tool_outcome_record(args),
            "outcome_list" => self.tool_outcome_list(args),
            "editrecord_add" => self.tool_editrecord_add(args),
            "editrecord_replace" => self.tool_editrecord_replace(args),
            "editrecord_remove" => self.tool_editrecord_remove(args),
            "editrecord_list" => self.tool_editrecord_list(args),
            "editrecord_match" => self.tool_editrecord_match(args),
            "seat_register" => self.tool_seat_register(args),
            "seat_close" => self.tool_seat_close(args),
            "seat_census" => self.tool_seat_census(args),
            "seat_overlap" => self.tool_seat_overlap(args),
            "artefact_resolve" => self.tool_artefact_resolve(args),
            "fact_query" => self.tool_fact_query(args),
            "work_dedup" => self.tool_work_dedup(args),
            _ => Err(String::from(McpRefusal::UnknownTool(name.to_string()))),
        }
    }

    fn tool_memory_search(&mut self, args: &serde_json::Value) -> ToolResult {
        let query = arg_str(args, "query").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'query'".to_string(),
            ))
        })?;
        if query.chars().count() > SEARCH_QUERY_MAX {
            return Err(String::from(McpRefusal::QueryTooLong(format!(
                "{} chars exceeds limit {}",
                query.chars().count(),
                SEARCH_QUERY_MAX
            ))));
        }
        let clearance = self.clearance_for(args);
        let tokens = query_tokens(&query);
        let repo_filter = arg_str(args, "repo");
        let state_filter = arg_str(args, "state");
        let limit = arg_limit(args);
        // B2: ranked over the persistent chunk index. An entry
        // whose best chunk contains every query token ranks by
        // that chunk's occurrence score and carries the chunk's
        // line range as provenance; an entry matching only under
        // the legacy whole-text conjunction (tokens spread over
        // the file, or living in the title/path) still serves,
        // ranked after every chunk hit. Filters and lane law are
        // unchanged from the pre-B2 surface.
        let mut chunk_hits: Vec<(u32, usize, serde_json::Value)> = Vec::new();
        let mut fallback_hits: Vec<(u32, usize, serde_json::Value)> = Vec::new();
        for (i, e) in self.index.entries.iter().enumerate() {
            if !clearance.can_see(e.label.content_label) {
                continue;
            }
            if let Some(r) = &repo_filter {
                if &e.repo != r {
                    continue;
                }
            }
            if let Some(s) = &state_filter {
                if &e.state != s {
                    continue;
                }
            }
            // Superseded archive copies (F-1) leave default search:
            // the record serves once, from its curated home. An
            // explicit state query still reaches the copy — it is
            // provenance, not a second serving presence.
            if e.superseded_by.is_some() && state_filter.is_none() {
                continue;
            }
            let base = serde_json::json!({
                "content_label": e.label.content_label.as_str(),
                "id": e.id,
                "origin_lane": e.label.origin_lane.as_str(),
                "repo": e.repo,
                "rel": e.rel,
                "scope": e.scope.as_str(),
                "state": e.state,
                "subject": e.subject,
                "title": e.title,
            });
            if let Some((score, chunk)) = self.chunks.best_chunk(&e.id, &tokens) {
                let mut v = base;
                v["lines"] =
                    serde_json::json!(format!("L{}-L{}", chunk.start_line, chunk.end_line));
                v["score"] = serde_json::json!(score);
                v["snippet"] = serde_json::json!(snippet(&chunk.text, &tokens));
                chunk_hits.push((score, i, v));
                continue;
            }
            let hay = format!("{} {} {} {}", e.title, e.repo, e.rel, e.text);
            if text_matches(&hay, &tokens) {
                let lc = hay.to_ascii_lowercase();
                let score: u32 = tokens
                    .iter()
                    .map(|t| lc.matches(t.as_str()).count() as u32)
                    .sum();
                let mut v = base;
                v["lines"] = serde_json::Value::Null;
                v["score"] = serde_json::json!(score);
                v["snippet"] = serde_json::json!(snippet(&e.text, &tokens));
                fallback_hits.push((score, i, v));
            }
        }
        chunk_hits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        fallback_hits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        let mut results: Vec<serde_json::Value> = chunk_hits
            .into_iter()
            .chain(fallback_hits)
            .map(|(_, _, v)| v)
            .collect();
        results.truncate(limit);
        Ok(serde_json::json!({"results": results}))
    }

    fn tool_memory_get(&mut self, args: &serde_json::Value) -> ToolResult {
        let id = arg_str(args, "id").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'id'".to_string(),
            ))
        })?;
        let clearance = self.clearance_for(args);
        let entry = self
            .index
            .entries
            .iter()
            .find(|e| e.id == id)
            .ok_or_else(|| String::from(McpRefusal::EntryNotFound(id.clone())))?;
        if !clearance.can_see(entry.label.content_label) {
            return Err(String::from(McpRefusal::LaneForbidden(format!(
                "entry {} is nsfw-labeled; caller clearance is general-only",
                id
            ))));
        }
        let mut value = serde_json::json!({
            "content_label": entry.label.content_label.as_str(),
            "evidence": entry.label.evidence,
            "id": entry.id,
            "origin_lane": entry.label.origin_lane.as_str(),
            "rel": entry.rel,
            "repo": entry.repo,
            "scope": entry.scope.as_str(),
            "state": entry.state,
            "subject": entry.subject,
            "text": entry.text,
            "title": entry.title,
        });
        if let Some(target) = &entry.superseded_by {
            value["superseded_by"] = serde_json::json!(target);
        }
        Ok(value)
    }

    fn tool_memory_claims(&mut self, args: &serde_json::Value) -> ToolResult {
        let clearance = self.clearance_for(args);
        let subject_filter = arg_str(args, "subject");
        let predicate_filter = arg_str(args, "predicate");
        let repo_filter = arg_str(args, "repo");
        let include_superseded = args
            .get("include_superseded")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let limit = arg_limit(args);
        let mut total = 0usize;
        let mut results = Vec::new();
        for c in &self.index.claims {
            if !clearance.can_see(c.label.content_label) {
                continue;
            }
            if let Some(s) = &subject_filter {
                if &c.subject != s {
                    continue;
                }
            }
            if let Some(p) = &predicate_filter {
                if &c.predicate != p {
                    continue;
                }
            }
            if let Some(r) = &repo_filter {
                if &c.repo != r {
                    continue;
                }
            }
            if !include_superseded && !c.superseded_by.is_empty() {
                continue;
            }
            total += 1;
            if results.len() < limit {
                results.push(claim_json(c));
            }
        }
        Ok(serde_json::json!({"claims": results, "total": total}))
    }

    fn tool_memory_explain(&mut self, args: &serde_json::Value) -> ToolResult {
        let claim_id = arg_str(args, "claim_id").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'claim_id'".to_string(),
            ))
        })?;
        let clearance = self.clearance_for(args);
        let repo_filter = arg_str(args, "repo");
        let all_instances: Vec<&crate::claims::Claim> = self
            .index
            .claims
            .iter()
            .filter(|c| c.id == claim_id)
            .filter(|c| repo_filter.as_deref().map(|r| r == c.repo).unwrap_or(true))
            .collect();
        // Ambiguity is judged over the instances the caller may
        // see: naming an invisible instance would leak restricted
        // material's existence. When only invisible instances
        // exist, the refusal is lane_forbidden (the memory_get
        // rule for direct id access).
        let instances: Vec<&crate::claims::Claim> = all_instances
            .iter()
            .filter(|c| clearance.can_see(c.label.content_label))
            .copied()
            .collect();
        if instances.is_empty() {
            if !all_instances.is_empty() {
                return Err(String::from(McpRefusal::LaneForbidden(format!(
                    "claim {} is nsfw-labeled; caller clearance is general-only",
                    claim_id
                ))));
            }
            return Err(String::from(McpRefusal::ClaimNotFound(format!(
                "no claim with id {claim_id}"
            ))));
        }
        if instances.len() > 1 {
            let named: Vec<String> = instances
                .iter()
                .map(|c| format!("{}:{}:{}", c.repo, c.origin_file, c.line))
                .collect();
            return Err(String::from(McpRefusal::ClaimAmbiguous(format!(
                "claim id {claim_id} matches {} claims ({}); pass repo to narrow it to one",
                instances.len(),
                named.join(", ")
            ))));
        }
        let claim = instances[0];
        // Chain walks resolve ids through the unique-instance
        // lookup; an ambiguous, dangling, or invisible hop ends
        // the walk without being named (per-hop lane law, as in
        // lessons_lineage).
        let resolve = |id: &str| -> Option<&crate::claims::Claim> {
            let mut found: Option<&crate::claims::Claim> = None;
            for c in &self.index.claims {
                if c.id == id {
                    if found.is_some() {
                        return None;
                    }
                    found = Some(c);
                }
            }
            found.filter(|c| clearance.can_see(c.label.content_label))
        };
        let mut ancestors = Vec::new();
        let mut cur = claim;
        let mut guard = 0usize;
        while let Some(target) = &cur.supersedes {
            guard += 1;
            if guard > self.index.claims.len() {
                break;
            }
            match resolve(target) {
                Some(next) => {
                    ancestors.push(claim_json(next));
                    cur = next;
                }
                None => break,
            }
        }
        let mut descendants = Vec::new();
        let mut frontier: Vec<&crate::claims::Claim> = vec![claim];
        let mut seen: Vec<String> = vec![claim.id.clone()];
        while let Some(node) = frontier.pop() {
            for child_id in &node.superseded_by {
                if seen.contains(child_id) {
                    continue;
                }
                seen.push(child_id.clone());
                if let Some(child) = resolve(child_id) {
                    descendants.push(claim_json(child));
                    frontier.push(child);
                }
            }
        }
        Ok(serde_json::json!({
            "claim": claim_json(claim),
            "ancestors": ancestors,
            "descendants": descendants,
        }))
    }

    fn tool_memory_status(&mut self, args: &serde_json::Value) -> ToolResult {
        let clearance = self.clearance_for(args);
        let repos: Vec<serde_json::Value> = self
            .index
            .repos
            .iter()
            .map(|r| {
                serde_json::json!({
                    "head": git_head(&r.root),
                    "name": r.name,
                })
            })
            .collect();
        // Claims census is visibility-scoped: a general caller
        // never learns restricted counts. The refusal count is
        // a global ingest-health metric (a count, no ids).
        let mut id_counts: std::collections::HashMap<&str, usize> =
            std::collections::HashMap::new();
        for c in &self.index.claims {
            *id_counts.entry(c.id.as_str()).or_default() += 1;
        }
        let visible: Vec<&crate::claims::Claim> = self
            .index
            .claims
            .iter()
            .filter(|c| clearance.can_see(c.label.content_label))
            .collect();
        let unresolved_edges = visible
            .iter()
            .filter(|c| match &c.supersedes {
                Some(t) => id_counts.get(t.as_str()).copied().unwrap_or(0) != 1,
                None => false,
            })
            .count();
        Ok(serde_json::json!({
            "chunks": self.chunks.chunks.len(),
            "claims": {
                "current": visible.iter().filter(|c| c.superseded_by.is_empty()).count(),
                "refusals": self.index.claim_refusals.len(),
                "total": visible.len(),
                "unresolved_edges": unresolved_edges,
            },
            "entries": self.index.entries.len(),
            "files_indexed": self.chunks.file_count(),
            "rebuilt_files": self.chunks.rebuilt_files,
            "repos": repos,
            "reused_files": self.chunks.reused_files,
            "skipped_roots": self
                .index
                .skipped_roots
                .iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect::<Vec<String>>(),
            "store_path": self
                .chunks
                .store_path
                .as_ref()
                .map(|p| p.to_string_lossy().to_string()),
        }))
    }

    fn tool_memory_propose(&mut self, args: &serde_json::Value) -> ToolResult {
        // Leases are issued out-of-band (the board export); pick
        // up any issued since this process started before gating.
        self.refresh_policy();
        let repo = self.repo_required(args)?.clone();
        let agent = arg_str(args, "agent").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'agent'".to_string(),
            ))
        })?;
        let topic = arg_str(args, "topic").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'topic'".to_string(),
            ))
        })?;
        let content = arg_str(args, "content").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'content'".to_string(),
            ))
        })?;
        if content.trim().is_empty() {
            return Err(String::from(McpRefusal::InvalidParams(
                "content must not be empty".to_string(),
            )));
        }
        if content.chars().count() > PROPOSE_CONTENT_MAX {
            return Err(String::from(McpRefusal::PayloadTooLarge(format!(
                "content {} chars exceeds limit {}",
                content.chars().count(),
                PROPOSE_CONTENT_MAX
            ))));
        }
        let generation = args
            .get("generation")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| {
                String::from(McpRefusal::InvalidParams(
                    "missing required argument 'generation'".to_string(),
                ))
            })?;
        if generation != repo.generation {
            return Err(String::from(McpRefusal::StaleGeneration(format!(
                "presented {}, current {} for repo {}",
                generation, repo.generation, repo.name
            ))));
        }
        let now = now_epoch();
        let lease = self
            .policy
            .leases
            .iter()
            .find(|l| l.repo == repo.name && l.holder == agent);
        match lease {
            None => {
                return Err(String::from(McpRefusal::LeaseRequired(format!(
                    "no attention lease for {} on repo {}",
                    agent, repo.name
                ))))
            }
            Some(l) if l.expires_epoch <= now => {
                return Err(String::from(McpRefusal::LeaseExpired(format!(
                    "lease for {} on repo {} expired at {}",
                    agent, repo.name, l.expires_epoch
                ))))
            }
            Some(l) if l.generation != generation => {
                return Err(String::from(McpRefusal::StaleGeneration(format!(
                    "lease was awarded at generation {}, presented {}",
                    l.generation, generation
                ))))
            }
            _ => {}
        }
        let claimed = arg_str(args, "content_label").and_then(|s| ContentLabel::parse(&s));
        let label_evidence = arg_str(args, "label_evidence").unwrap_or_default();
        // Origin is the source repo's lane for transfers (§9.1: provenance
        // is stamped at birth and never relabeled at handoff). A claimed
        // sfw label from a restricted origin without evidence fails closed
        // to nsfw in decide_content_label, and the wall check below then
        // refuses the transfer.
        let origin_lane = match arg_str(args, "source_repo") {
            Some(src) => self
                .index
                .repo(&src)
                .map(|r| r.lane)
                .ok_or_else(|| String::from(McpRefusal::RepoNotFound(src)))?,
            None => repo.lane,
        };
        let stamp = decide_content_label(origin_lane, claimed, &label_evidence);
        if repo.lane == Lane::General && stamp.content_label == ContentLabel::Nsfw {
            return Err(String::from(McpRefusal::LaneWallRefusal(
                "nsfw-labeled content may not be proposed into a general-lane repo".to_string(),
            )));
        }
        let labelled = format!(
            "{}{}<!-- bloch:proposer {} -->\n{}",
            label_frontmatter(&stamp),
            "",
            agent,
            content
        );
        // Hash binding (Owner ruling 2026-12-02): the candidate's
        // bytes are SHA-256-bound in the proposal record itself, so
        // memory_promote can refuse any bytes that differ from the
        // ones proposed and reviewed here.
        let proposal_hash = content_sha256(labelled.as_bytes());
        let stamped = stamp_proposal_hash(&labelled);
        let fname = memory_inbox(&repo.root, &agent, &topic, &stamped)
            .map_err(|e| String::from(McpRefusal::WriteFailed(e.to_string())))?;
        let result = serde_json::json!({
            "content_label": stamp.content_label.as_str(),
            "content_sha256": proposal_hash,
            "file": fname,
            "generation": repo.generation,
            "origin_lane": stamp.origin_lane.as_str(),
            "repo": repo.name,
        });
        let _ = self.rebuild();
        Ok(result)
    }

    fn tool_memory_promote(&mut self, args: &serde_json::Value) -> ToolResult {
        let repo = self.repo_required(args)?.clone();
        let file = arg_str(args, "file").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'file'".to_string(),
            ))
        })?;
        let to = arg_str(args, "to").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'to'".to_string(),
            ))
        })?;
        let promoter = arg_str(args, "promoter").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'promoter'".to_string(),
            ))
        })?;
        let evidence = arg_str(args, "evidence").unwrap_or_default();
        if !matches!(promoter.to_ascii_lowercase().as_str(), "pax" | "owner") {
            return Err(String::from(McpRefusal::PromoterNotGatekeeper(format!(
                "promotion is a Pax/Owner gate act, got '{}'",
                promoter
            ))));
        }
        let inbox_path = repo
            .root
            .join(".ai")
            .join("memory")
            .join("inbox")
            .join(&file);
        let content = std::fs::read_to_string(&inbox_path)
            .map_err(|_| String::from(McpRefusal::EntryNotFound(format!("inbox file {}", file))))?;
        let proposer = content
            .lines()
            .find_map(|l| {
                l.trim()
                    .strip_prefix("<!-- bloch:proposer ")
                    .and_then(|rest| rest.strip_suffix(" -->"))
                    .map(|s| s.trim().to_string())
            })
            .or_else(|| file.split('-').nth(1).map(|s| s.to_string()))
            .unwrap_or_default();
        if !proposer.is_empty() && proposer.eq_ignore_ascii_case(&promoter) {
            return Err(String::from(McpRefusal::ProposerIsPromoter(
                "the proposing agent may never promote its own entry".to_string(),
            )));
        }
        if evidence.trim().is_empty() || !evidence_resolves(&repo.root, &evidence) {
            return Err(String::from(McpRefusal::EvidenceUnresolved(format!(
                "cited evidence '{}' does not resolve",
                evidence
            ))));
        }
        // Hash-binding state for the attestation below. The plain
        // path resolves both hashes from the verified candidate
        // after the promotion lands; the reclassification path
        // resolves them at re-stamp time, inside the branch.
        let mut proposed_hash = String::new();
        let mut promoted_hash = String::new();
        if let Some(target) = arg_str(args, "reclassify_to") {
            let target_label = ContentLabel::parse(&target).ok_or_else(|| {
                String::from(McpRefusal::InvalidParams(format!(
                    "bad reclassify_to '{}'",
                    target
                )))
            })?;
            let re_evidence = arg_str(args, "reclassify_evidence").unwrap_or_default();
            if re_evidence.trim().is_empty() {
                return Err(String::from(McpRefusal::ReclassificationRequiresEvidence(
                    "nsfw->sfw reclassification is a gated act and must cite evidence".to_string(),
                )));
            }
            // Reclassification rewrites the candidate, so the
            // hash chain is verified and re-stamped here: the
            // original binding is checked before any byte changes,
            // the rewrite names the hash it supersedes, and the new
            // bytes are stamped with their own binding, which
            // memory_promote then verifies like any other
            // candidate.
            let from_hash = verify_proposal_hash(&content).map_err(|e| format!("{e}"))?;
            let stamp = parse_label_frontmatter(&content, repo.lane);
            let new_stamp = LabelStamp {
                origin_lane: stamp.origin_lane,
                content_label: target_label,
                evidence: re_evidence.clone(),
            };
            let body = strip_proposal_hash_marker(&strip_frontmatter(&content));
            let rewritten = format!(
                "{}<!-- bloch:reclassified_by {} evidence: {} -->\n<!-- bloch:reclassified_from_sha256 {} -->\n{}",
                label_frontmatter(&new_stamp),
                promoter,
                re_evidence,
                from_hash,
                body
            );
            let rewritten = stamp_proposal_hash(&rewritten);
            promoted_hash = verify_proposal_hash(&rewritten).map_err(|e| format!("{e}"))?;
            proposed_hash = from_hash;
            std::fs::write(&inbox_path, rewritten)
                .map_err(|e| String::from(McpRefusal::WriteFailed(e.to_string())))?;
        }
        // Signet identity arm (bloch x signet integration,
        // 2026-12-02): when engaged, the promotion is attested by
        // signetd against a bloch-promoter principal certificate
        // BEFORE anything moves, and bloch verifies the returned
        // attestation itself. Signet supplies WHO; the gates above
        // and memory_promote's own wall supply WHETHER. Any
        // refusal leaves the candidate in the inbox and the target
        // file untouched. Engagement: a configured CA pin requires
        // a certificate for every promotion; a certificate
        // presented to an unconfigured server refuses rather than
        // silently downgrading to the legacy identity.
        let mut signet_attestation: Option<crate::signet::PromotionAttestation> = None;
        if self.config.signet.is_some() || arg_str(args, "principal_cert").is_some() {
            let Some(config) = &self.config.signet else {
                return Err(String::from(McpRefusal::SignetNotConfigured(
                    "a principal certificate was presented but this server has no signet CA pin configured"
                        .to_string(),
                )));
            };
            let cert_hex = arg_str(args, "principal_cert").ok_or_else(|| {
                String::from(McpRefusal::PrincipalCertMissing(
                    "this server requires a signet principal certificate for promotions"
                        .to_string(),
                ))
            })?;
            let cert_bytes = crate::signet::hex_decode_any(&cert_hex)?;
            // Bind the FINAL candidate bytes -- after any
            // reclassification rewrite above, exactly what
            // memory_promote is about to verify and move.
            let final_content = std::fs::read_to_string(&inbox_path).map_err(|_| {
                String::from(McpRefusal::EntryNotFound(format!("inbox file {}", file)))
            })?;
            let verified_hash = verify_proposal_hash(&final_content).map_err(|e| format!("{e}"))?;
            proposed_hash = verified_hash.clone();
            promoted_hash = verified_hash;
            let stamp = parse_label_frontmatter(&final_content, repo.lane);
            // Owner-tap scope (Owner ruling 2026-12-02): the tap
            // binds cross-lane promotions and reclassification
            // promotions only. Lane movement is read from the
            // candidate's OWN declared origin lane: the parser
            // above falls back to the target repo's lane when the
            // candidate carries no parseable origin_lane, which
            // would make indeterminate movement read as same-lane
            // by construction — so an origin the birth-metadata
            // scan (same 24-line window) cannot find fails closed
            // to cross-lane. The reclassification branch above
            // re-stamps the origin from the original parse, but a
            // declared reclassification is tap-scoped on its own,
            // so the fail-closed direction holds either way.
            let reclassification = arg_str(args, "reclassify_to").is_some();
            let origin_carried = !missing_birth_labels(&final_content).contains(&"origin_lane");
            let cross_lane = !origin_carried || stamp.origin_lane != repo.lane;
            let facts = crate::signet::PromotionFacts {
                origin_lane: stamp.origin_lane.as_str().to_string(),
                content_label: match stamp.content_label {
                    ContentLabel::Sfw => signet_policy::ContentLabel::Sfw,
                    ContentLabel::Nsfw => signet_policy::ContentLabel::Nsfw,
                },
                target: match repo.lane {
                    Lane::General => signet_policy::RepoSide::General,
                    Lane::Restricted => signet_policy::RepoSide::Restricted,
                },
                cross_lane,
                reclassification,
            };
            let context = format!("bloch-promote:{}:{}", repo.name, file);
            let now = u64::try_from(now_epoch()).unwrap_or(0);
            signet_attestation = Some(crate::signet::obtain_promotion_attestation(
                config,
                &cert_bytes,
                strip_proposal_hash_marker(&final_content).as_bytes(),
                &context,
                &facts,
                arg_str(args, "owner_tap").as_deref(),
                now,
            )?);
        }
        // Label-homogeneity gate (write-path audit F-1a; Owner
        // ruling 2026-12-09: wrapper level, the cure lane's
        // preferred option). memory_promote merges the candidate
        // INTO the target file, and readers see one effective
        // label for a merged file -- the most restrictive
        // segment's (F-1b). A plain promotion whose candidate
        // label differs from the target's effective label would
        // create a NEW mixed-label file: an nsfw candidate would
        // restrict an sfw file for all its readers; an sfw
        // candidate would ride into an nsfw file under its
        // container. The refusal lives here, not in the lib: the
        // wrapper can tell a gated reclassification from a plain
        // promotion and the lib function cannot -- the lib-level
        // version of this gate was implemented, run, and reverted
        // for blocking exactly that act (see CURES.md).
        //
        // The exemption is a fact of this call, not a caller
        // claim: a declared reclassification has already passed
        // the branch above, which refuses without cited
        // reclassification evidence and re-stamps the candidate
        // itself; and where the signet arm is engaged it has
        // already verified the principal certificate and obtained
        // signetd's attestation, which binds the Owner tap for
        // reclassification promotions whenever the server
        // configures one (Owner ruling 2026-12-02). A call that
        // failed any of those gates never reaches this check.
        // Refusal leaves the inbox entry and the target untouched.
        // The curated targets memory_promote accepts (its own
        // ALLOWED list); any other target is the lib's refusal
        // to make, not this gate's.
        const CURATED_TARGETS: &[&str] =
            &["decisions.md", "patterns.md", "current.md", "lessons.md"];
        if arg_str(args, "reclassify_to").is_none() && CURATED_TARGETS.contains(&to.as_str()) {
            let final_content = std::fs::read_to_string(&inbox_path).map_err(|_| {
                String::from(McpRefusal::EntryNotFound(format!("inbox file {}", file)))
            })?;
            let candidate_label = parse_label_frontmatter(&final_content, repo.lane).content_label;
            let dest = repo.root.join(".ai").join("memory").join(&to);
            let existing = std::fs::read_to_string(&dest).unwrap_or_default();
            if !existing.is_empty() {
                let target_label = effective_label(&existing, repo.lane).content_label;
                if target_label != candidate_label {
                    return Err(String::from(McpRefusal::MixedLabelPromote(format!(
                        "candidate is {}-labeled but {} is effectively {}-labeled; mixed-label merges are refused -- promote into a label-homogeneous target, or use the gated reclassification path",
                        candidate_label.as_str(),
                        to,
                        target_label.as_str()
                    ))));
                }
            }
        }
        let msg = memory_promote(&repo.root, &file, &to)
            .map_err(|e| String::from(McpRefusal::PromoteFailed(e.to_string())))?;
        if proposed_hash.is_empty() {
            // Plain path: resolve the binding memory_promote just
            // verified, for the attestation. (The reclassification
            // path resolved both hashes at re-stamp time, above.)
            if let Ok(h) = verify_proposal_hash(&content) {
                proposed_hash = h.clone();
                promoted_hash = h;
            }
        }
        // Attestation (Owner ruling 2026-12-02): the promotion
        // record — appended to the target file beside the promoted
        // entry and returned to the caller — carries the verified
        // hash, the propose-time hash, and the promoter binding.
        //
        // Legacy arm: the MCP stdio context carries no
        // authenticated principal, so the gated promoter role
        // (pax|owner, checked above) is bound to the strongest
        // derived identities the tooling can see: the target repo's
        // git identity (the identity its commits are authored
        // under) and the server process's OS user. Neither is
        // caller-supplied.
        //
        // Signet arm (bloch x signet integration, 2026-12-02):
        // when the arm above engaged, the promoter of record is
        // the certificate principal and the record embeds the full
        // signetatt/1 object, so the promotion stays verifiable
        // offline against the pinned CA. The git-identity binding
        // is replaced, not supplemented — one promoter of record
        // per promotion.
        let at = now_epoch();
        let (attestation_line, attestation_json) = if let Some(signet) = &signet_attestation {
            let line = format!(
                "\n<!-- bloch:promote-attestation sha256:{promoted_hash} proposed_sha256:{proposed_hash} hash_verified:true promoter:{promoter} principal:{} cert_key_id:{} attestation_sha256:{} decide_verdict_id:{} signet_attestation:{} at:{at} -->\n",
                signet.principal,
                signet.cert_key_id,
                signet.attestation_sha256,
                signet.decide_verdict_id,
                signet.attestation_hex
            );
            let json = serde_json::json!({
                "at_epoch": at,
                "attestation_sha256": signet.attestation_sha256,
                "cert_key_id": signet.cert_key_id,
                "decide_verdict_id": signet.decide_verdict_id,
                "hash_verified": true,
                "principal": signet.principal,
                "promoter": promoter,
                "proposed_sha256": proposed_hash,
                "sha256": promoted_hash,
                "signet_attestation": signet.attestation_hex
            });
            (line, json)
        } else {
            let git_name = run_git(&repo.root, &["config", "user.name"]);
            let git_email = run_git(&repo.root, &["config", "user.email"]);
            let git_identity = if git_name.trim().is_empty() {
                "unset".to_string()
            } else {
                format!("{} <{}>", git_name.trim(), git_email.trim())
            };
            let os_user = std::env::var("USER")
                .or_else(|_| std::env::var("LOGNAME"))
                .unwrap_or_else(|_| "unknown".to_string());
            let line = format!(
                "\n<!-- bloch:promote-attestation sha256:{promoted_hash} proposed_sha256:{proposed_hash} hash_verified:true promoter:{promoter} git_identity:{git_identity} os_user:{os_user} at:{at} -->\n"
            );
            let json = serde_json::json!({
                "at_epoch": at,
                "git_identity": git_identity,
                "hash_verified": true,
                "os_user": os_user,
                "promoter": promoter,
                "proposed_sha256": proposed_hash,
                "sha256": promoted_hash
            });
            (line, json)
        };
        let target_path = repo.root.join(".ai").join("memory").join(&to);
        {
            use std::io::Write as _;
            let mut f = std::fs::OpenOptions::new()
                .append(true)
                .open(&target_path)
                .map_err(|e| String::from(McpRefusal::WriteFailed(e.to_string())))?;
            f.write_all(attestation_line.as_bytes())
                .map_err(|e| String::from(McpRefusal::WriteFailed(e.to_string())))?;
        }
        let result = serde_json::json!({
            "attestation": attestation_json,
            "promoted": msg,
            "repo": repo.name
        });
        let _ = self.rebuild();
        Ok(result)
    }

    fn tracker_json(&self, repo: &FleetRepo) -> serde_json::Value {
        match &repo.tracker {
            None => serde_json::json!({
                "generation": repo.generation, "has_tracker": false, "repo": repo.name
            }),
            Some(t) => {
                let sections: Vec<serde_json::Value> = t
                    .sections
                    .iter()
                    .map(|s| {
                        serde_json::json!({
                            "done": s.done, "doing": s.doing, "name": s.name, "open": s.open
                        })
                    })
                    .collect();
                let done: usize = t.sections.iter().map(|s| s.done).sum();
                let total: usize = t.sections.iter().map(|s| s.done + s.doing + s.open).sum();
                serde_json::json!({
                    "done": done,
                    "gated_percent": if total == 0 { 0.0 } else { done as f64 * 100.0 / total as f64 },
                    "generation": t.generation,
                    "has_tracker": true,
                    "overclaims": t.overclaims,
                    "repo": repo.name,
                    "sections": sections,
                    "total": total,
                    "uncited_done": t.uncited_done,
                })
            }
        }
    }

    fn tool_tracker_state(&mut self, args: &serde_json::Value) -> ToolResult {
        let repo = self.repo_required(args)?.clone();
        Ok(self.tracker_json(&repo))
    }

    fn tool_tracker_rollup(&mut self, _args: &serde_json::Value) -> ToolResult {
        let mut repos: Vec<&FleetRepo> = self.index.repos.iter().collect();
        if let Some(board) = &self.config.board_path {
            if let Ok(text) = std::fs::read_to_string(board) {
                repos.sort_by_key(|r| text.find(&r.name).unwrap_or(usize::MAX));
            }
        }
        let rollup: Vec<serde_json::Value> = repos.iter().map(|r| self.tracker_json(r)).collect();
        Ok(serde_json::json!({"repos": rollup}))
    }

    fn tool_idea_lookup(&mut self, args: &serde_json::Value) -> ToolResult {
        let query = arg_str(args, "query").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'query'".to_string(),
            ))
        })?;
        let q = query.to_ascii_lowercase();
        let found = self.index.ideas.iter().find(|i| {
            i.id.to_ascii_lowercase() == q
                || i.statement.to_ascii_lowercase().contains(&q)
                || i.aliases.iter().any(|a| a.to_ascii_lowercase() == q)
        });
        match found {
            Some(i) => Ok(serde_json::json!({
                "found": true,
                "idea": {
                    "aliases": i.aliases, "home": i.home, "id": i.id,
                    "state": i.state, "statement": i.statement
                }
            })),
            None => Ok(serde_json::json!({"found": false, "query": query})),
        }
    }

    fn tool_idea_register(&mut self, args: &serde_json::Value) -> ToolResult {
        let registrar = arg_str(args, "registrar").unwrap_or_default();
        if !matches!(registrar.to_ascii_lowercase().as_str(), "pax" | "owner") {
            return Err(String::from(McpRefusal::RegistrarNotGatekeeper(format!(
                "idea registration is a Pax/Owner gate act, got '{}'",
                registrar
            ))));
        }
        let ideas_path = self.config.ideas_path.clone().ok_or_else(|| {
            String::from(McpRefusal::IdeasNotConfigured(
                "no idea register file configured".to_string(),
            ))
        })?;
        let statement = arg_str(args, "statement").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'statement'".to_string(),
            ))
        })?;
        let home = arg_str(args, "home").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'home'".to_string(),
            ))
        })?;
        let aliases: Vec<String> = args
            .get("aliases")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        for idea in &self.index.ideas {
            for a in &aliases {
                if idea.aliases.iter().any(|x| x.eq_ignore_ascii_case(a))
                    || idea.statement.eq_ignore_ascii_case(a)
                {
                    return Err(String::from(McpRefusal::SuspectedDuplicate(format!(
                        "alias '{}' collides with {} ({})",
                        a, idea.id, idea.statement
                    ))));
                }
            }
            if idea.statement.eq_ignore_ascii_case(&statement) {
                return Err(String::from(McpRefusal::SuspectedDuplicate(format!(
                    "statement matches {} ({})",
                    idea.id, idea.statement
                ))));
            }
        }
        let next = self
            .index
            .ideas
            .iter()
            .filter_map(|i| i.id.strip_prefix("IDEA-"))
            .filter_map(|n| n.parse::<u32>().ok())
            .max()
            .unwrap_or(0)
            + 1;
        let id = format!("IDEA-{:04}", next);
        let clean = |s: &str| s.replace('|', "/");
        let row = format!(
            "| {} | {} | {} | registered | {} |\n",
            id,
            clean(&statement),
            clean(&home),
            aliases.join(", ")
        );
        let mut fh = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&ideas_path)
            .map_err(|e| String::from(McpRefusal::WriteFailed(e.to_string())))?;
        use std::io::Write as _;
        fh.write_all(row.as_bytes())
            .map_err(|e| String::from(McpRefusal::WriteFailed(e.to_string())))?;
        let result = serde_json::json!({"home": home, "id": id, "statement": statement});
        let _ = self.rebuild();
        Ok(result)
    }

    fn tool_lessons_search(&mut self, args: &serde_json::Value) -> ToolResult {
        let query = arg_str(args, "query").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'query'".to_string(),
            ))
        })?;
        if query.chars().count() > SEARCH_QUERY_MAX {
            return Err(String::from(McpRefusal::QueryTooLong(format!(
                "{} chars exceeds limit {}",
                query.chars().count(),
                SEARCH_QUERY_MAX
            ))));
        }
        let clearance = self.clearance_for(args);
        let tokens = query_tokens(&query);
        let limit = arg_limit(args);
        let mut matches = Vec::new();
        for l in &self.index.lessons {
            if !clearance.can_see(l.label.content_label) {
                continue;
            }
            let hay = format!("{} {} {}", l.repo, l.source, l.text);
            if !text_matches(&hay, &tokens) {
                continue;
            }
            matches.push(serde_json::json!({
                "content_label": l.label.content_label.as_str(),
                "id": format!("{}:{}", l.repo, l.source),
                "origin_lane": l.label.origin_lane.as_str(),
                "repo": l.repo,
                "scope": l.scope.as_str(),
                "snippet": snippet(&l.text, &tokens),
                "source": l.source,
                "subject": l.subject,
                "task": l.task,
            }));
            if matches.len() >= limit {
                break;
            }
        }
        // Aggregates: mean time-to-green by repo kind + failure totals.
        let mut by_kind: HashMap<String, Vec<u64>> = HashMap::new();
        let mut attempts_total = 0usize;
        let mut fails_total = 0usize;
        for repo in &self.index.repos {
            let events = read_attempts(&repo.root);
            attempts_total += events.len();
            fails_total += events.iter().filter(|e| e.event == "fail").count();
            if let Some(rollup) = &repo.roadmap {
                if let Ok(Some(rm)) = crate::roadmap::roadmap_load(&repo.root) {
                    {
                        for task in &rm.tasks {
                            if task.status != TaskStatus::Green {
                                continue;
                            }
                            let history = attempt_history(&events, &task.id);
                            let mut sum: u64 = 0;
                            let mut any = false;
                            for e in &history {
                                if let Some(d) = e.duration_secs {
                                    sum += d;
                                    any = true;
                                }
                                if e.event == "finish" {
                                    break;
                                }
                            }
                            if any {
                                by_kind.entry(rollup.kind.clone()).or_default().push(sum);
                            }
                        }
                    }
                }
            }
        }
        let means: Vec<serde_json::Value> = by_kind
            .iter()
            .map(|(kind, vals)| {
                let mean = if vals.is_empty() {
                    0.0
                } else {
                    vals.iter().sum::<u64>() as f64 / vals.len() as f64
                };
                serde_json::json!({"kind": kind, "mean_time_to_green_secs": mean, "tasks": vals.len()})
            })
            .collect();
        Ok(serde_json::json!({
            "aggregates": {
                "attempts_total": attempts_total,
                "fails_total": fails_total,
                "mean_time_to_green_by_kind": means,
            },
            "matches": matches,
        }))
    }

    fn roadmap_json(&self, repo: &FleetRepo, clearance: Clearance) -> ToolResult {
        let rollup = repo.roadmap.as_ref().ok_or_else(|| {
            String::from(McpRefusal::RoadmapNotFound(format!(
                "repo {} has no .ai/roadmap.md",
                repo.name
            )))
        })?;
        let phases: Vec<serde_json::Value> = rollup
            .phases
            .iter()
            .map(|(p, t, g, tot)| {
                serde_json::json!({"green": g, "phase": p, "title": t, "total": tot})
            })
            .collect();
        let live: Vec<serde_json::Value> = rollup
            .live
            .iter()
            .map(|l| {
                serde_json::json!({
                    "agent": l.agent, "elapsed_secs": l.elapsed_secs,
                    "started_ts": l.started_ts, "task": l.task
                })
            })
            .collect();
        // Write-path audit F-3: recent_lessons reads lessons.md
        // content, so it is served under the same clearance
        // discipline as every other read path — the field is OMITTED
        // (never redacted in place) when the caller cannot see the
        // lessons file's label, so the response does not oracle the
        // file's existence or label. The label is the index's
        // effective label for the file; without an index entry (no
        // lessons.md) the lane default applies and the (empty) list
        // is served as before.
        let lessons_label = self
            .index
            .entries
            .iter()
            .find(|e| e.repo == repo.name && e.rel == ".ai/memory/lessons.md")
            .map(|e| e.label.content_label)
            .unwrap_or_else(|| crate::roadmap::default_label(repo.lane).content_label);
        let mut value = serde_json::json!({
            "current_phase": rollup.current_phase,
            "green": rollup.green,
            "kind": rollup.kind,
            "lane": repo.lane.as_str(),
            "live_attempts": live,
            "next_open": rollup.next_open.as_ref().map(|(id, t)| {
                serde_json::json!({"id": id, "title": t})
            }),
            "percent_green": rollup.percent,
            "phases": phases,
            "repo": repo.name,
            "total": rollup.total,
        });
        if clearance.can_see(lessons_label) {
            value["recent_lessons"] =
                serde_json::json!(crate::roadmap::recent_lessons(&repo.root, 3));
        }
        Ok(value)
    }

    /// The lineage traversal (round 2). Per-hop lane law: a path
    /// counts only when *every* node and evidencing edge on it is
    /// visible to the caller's clearance, and `count` is the number
    /// of visible answers — never the number that exist. A caller
    /// without clearance therefore cannot distinguish "no lineage"
    /// from "lineage they may not see", by construction.
    fn tool_lessons_lineage(&mut self, args: &serde_json::Value) -> ToolResult {
        let signature = arg_str(args, "signature");
        let skill = arg_str(args, "skill");
        let (question, key) = match (signature, skill) {
            (Some(sig), None) => ("signature", sig),
            (None, Some(skill)) => ("skill", skill),
            _ => {
                return Err(String::from(McpRefusal::InvalidParams(
                    "exactly one of 'signature' or 'skill' is required".to_string(),
                )));
            }
        };
        let clearance = self.clearance_for(args);
        let limit = arg_limit(args);
        let lineage = &self.index.lineage;

        // Walk the derived edges to the set of answering lessons,
        // filtering at every hop.
        let mut matched: BTreeSet<usize> = BTreeSet::new();
        let mut tasks: BTreeSet<String> = BTreeSet::new();
        if question == "signature" {
            // lesson →(evidenced by a visible fail event)→ signature.
            for (idx, sig, ev_label) in &lineage.lesson_signatures {
                if sig == &key
                    && clearance.can_see(*ev_label)
                    && clearance.can_see(self.index.lessons[*idx].label.content_label)
                {
                    matched.insert(*idx);
                }
            }
        } else {
            // skill ← outcome (visible, negative, task-joined) → task
            // → lesson (visible). An outcome without the task field
            // is unjoined and contributes nothing — never a guess.
            let negative: BTreeSet<usize> = lineage
                .outcome_skills
                .iter()
                .filter(|(_, s)| s == &key)
                .map(|(idx, _)| *idx)
                .filter(|idx| {
                    let rec = &self.index.outcomes[*idx];
                    clearance.can_see(rec.content_label)
                        && matches!(rec.result, OutcomeResult::Failed | OutcomeResult::Abandoned)
                })
                .collect();
            for (idx, task) in &lineage.outcome_tasks {
                if negative.contains(idx) {
                    tasks.insert(task.clone());
                }
            }
            for (idx, task) in &lineage.lesson_tasks {
                if tasks.contains(task)
                    && clearance.can_see(self.index.lessons[*idx].label.content_label)
                {
                    matched.insert(*idx);
                }
            }
        }

        let count = matched.len();
        let lessons: Vec<serde_json::Value> = matched
            .iter()
            .take(limit)
            .map(|idx| {
                let l = &self.index.lessons[*idx];
                serde_json::json!({
                    "content_label": l.label.content_label.as_str(),
                    "id": format!("{}:{}", l.repo, l.source),
                    "origin_lane": l.label.origin_lane.as_str(),
                    "repo": l.repo,
                    "scope": l.scope.as_str(),
                    "source": l.source,
                    "subject": l.subject,
                    "task": l.task,
                })
            })
            .collect();
        Ok(serde_json::json!({
            "count": count,
            "key": key,
            "lessons": lessons,
            "question": question,
            "returned": lessons.len(),
            "tasks": tasks.iter().collect::<Vec<_>>(),
        }))
    }

    fn tool_outcome_record(&mut self, args: &serde_json::Value) -> ToolResult {
        let path = self.config.outcomes_path.clone().ok_or_else(|| {
            String::from(McpRefusal::OutcomesNotConfigured(
                "no outcome store file configured".to_string(),
            ))
        })?;
        let mut intake = args.clone();
        if intake.is_object() && intake.get("recorded_at_epoch").is_none() {
            intake["recorded_at_epoch"] = serde_json::json!(now_epoch());
        }
        // The write gate: unlabelled or unverified records are refused
        // inside from_intake_json; a refusal appends nothing.
        let record = OutcomeRecord::from_intake_json(&intake)?;
        append_outcome(&path, &record)?;
        let mut stored = serde_json::to_value(&record)
            .map_err(|e| String::from(McpRefusal::InvalidOutcome(e.to_string())))?;
        stored["lesson_eligible"] = serde_json::json!(record.lesson_eligible());
        Ok(stored)
    }

    fn tool_outcome_list(&mut self, args: &serde_json::Value) -> ToolResult {
        let path = self.config.outcomes_path.clone().ok_or_else(|| {
            String::from(McpRefusal::OutcomesNotConfigured(
                "no outcome store file configured".to_string(),
            ))
        })?;
        let clearance = self.clearance_for(args);
        let server_filter = arg_str(args, "server");
        let limit = arg_limit(args);
        let all = read_outcomes(&path)?;
        // Lane law: visibility follows the content label, enforced
        // server-side; a general-only caller never learns nsfw rows
        // exist (count covers visible rows only).
        let visible: Vec<&OutcomeRecord> = all
            .iter()
            .filter(|r| clearance.can_see(r.content_label))
            .filter(|r| {
                server_filter
                    .as_deref()
                    .map(|f| r.server == f)
                    .unwrap_or(true)
            })
            .collect();
        let count = visible.len();
        let tail: Vec<serde_json::Value> = visible
            .iter()
            .rev()
            .take(limit)
            .rev()
            .filter_map(|r| serde_json::to_value(r).ok())
            .collect();
        Ok(serde_json::json!({
            "count": count,
            "returned": tail.len(),
            "outcomes": tail
        }))
    }

    /// The edit-record store handle for this server: the configured
    /// store file, stamped with the lane of the first registered
    /// root (the server's home repo; `general` when no root is
    /// registered). Unconfigured is a named refusal, per face law.
    fn editrecord_store(&self) -> std::result::Result<EditRecordStore, String> {
        let path = self.config.edit_records_path.clone().ok_or_else(|| {
            String::from(McpRefusal::EditRecordsNotConfigured(
                "no edit-record store file configured".to_string(),
            ))
        })?;
        let origin = self
            .config
            .roots
            .first()
            .map(|root| repo_lane(root))
            .unwrap_or(Lane::General);
        Ok(EditRecordStore::open(&path, origin))
    }

    /// Parse the shared add/replace argument shape. Missing or
    /// mistyped required fields are `invalid_params`, naming the
    /// field; field-level law (bounds, slugs, the label gate) is
    /// the store's own validation.
    fn editrecord_input(args: &serde_json::Value) -> std::result::Result<EditRecordInput, String> {
        let missing = |key: &str| {
            String::from(McpRefusal::InvalidParams(format!(
                "missing or mistyped required argument '{key}'"
            )))
        };
        let id = arg_str(args, "id").ok_or_else(|| missing("id"))?;
        let subjects: Vec<String> = args
            .get("subjects")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect::<Vec<String>>()
            })
            .filter(|v| !v.is_empty())
            .ok_or_else(|| missing("subjects"))?;
        let answer = arg_str(args, "answer").ok_or_else(|| missing("answer"))?;
        let source = arg_str(args, "source").ok_or_else(|| missing("source"))?;
        let claimed_label = match arg_str(args, "content_label") {
            Some(raw) => Some(ContentLabel::parse(&raw).ok_or_else(|| {
                String::from(McpRefusal::InvalidParams(format!(
                    "unknown content_label '{raw}'"
                )))
            })?),
            None => None,
        };
        Ok(EditRecordInput {
            id,
            subjects,
            answer,
            source,
            claimed_label,
            label_evidence: arg_str(args, "label_evidence").unwrap_or_default(),
        })
    }

    fn tool_editrecord_add(&mut self, args: &serde_json::Value) -> ToolResult {
        let store = self.editrecord_store()?;
        let input = Self::editrecord_input(args)?;
        let record = store.add(&input, now_epoch())?;
        serde_json::to_value(&record).map_err(|e| {
            String::from(McpRefusal::InvalidEditRecord(format!(
                "serialise stored record: {e}"
            )))
        })
    }

    fn tool_editrecord_replace(&mut self, args: &serde_json::Value) -> ToolResult {
        let store = self.editrecord_store()?;
        let input = Self::editrecord_input(args)?;
        let record = store.replace(&input, now_epoch())?;
        serde_json::to_value(&record).map_err(|e| {
            String::from(McpRefusal::InvalidEditRecord(format!(
                "serialise stored record: {e}"
            )))
        })
    }

    fn tool_editrecord_remove(&mut self, args: &serde_json::Value) -> ToolResult {
        let store = self.editrecord_store()?;
        let id = arg_str(args, "id").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'id'".to_string(),
            ))
        })?;
        let removed = store.remove(&id)?;
        serde_json::to_value(&removed).map_err(|e| {
            String::from(McpRefusal::InvalidEditRecord(format!(
                "serialise removed record: {e}"
            )))
        })
    }

    fn tool_editrecord_list(&mut self, _args: &serde_json::Value) -> ToolResult {
        let store = self.editrecord_store()?;
        let records = store.list()?;
        let values: Vec<serde_json::Value> = records
            .iter()
            .filter_map(|r| serde_json::to_value(r).ok())
            .collect();
        Ok(serde_json::json!({
            "count": values.len(),
            "records": values
        }))
    }

    fn tool_editrecord_match(&mut self, args: &serde_json::Value) -> ToolResult {
        let store = self.editrecord_store()?;
        let text = arg_str(args, "text").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'text'".to_string(),
            ))
        })?;
        let hits = store.match_text(&text)?;
        let values: Vec<serde_json::Value> = hits
            .iter()
            .filter_map(|h| serde_json::to_value(h).ok())
            .collect();
        Ok(serde_json::json!({
            "count": values.len(),
            "window_chars": store.policy().match_window_chars,
            "matches": values
        }))
    }

    /// The seat store handle for this server. Unconfigured is a
    /// named refusal, per face law.
    fn seat_store(&self) -> std::result::Result<SeatStore, String> {
        let path = self.config.seats_path.clone().ok_or_else(|| {
            String::from(McpRefusal::SeatsNotConfigured(
                "no seat store file configured".to_string(),
            ))
        })?;
        Ok(SeatStore::open(&path))
    }

    fn tool_seat_register(&mut self, args: &serde_json::Value) -> ToolResult {
        let store = self.seat_store()?;
        let missing = |key: &str| {
            String::from(McpRefusal::InvalidParams(format!(
                "missing or mistyped required argument '{key}'"
            )))
        };
        let path = arg_str(args, "path").ok_or_else(|| missing("path"))?;
        let purpose = arg_str(args, "purpose").ok_or_else(|| missing("purpose"))?;
        let tracker = arg_str(args, "tracker").ok_or_else(|| missing("tracker"))?;
        let claimed_label = match arg_str(args, "content_label") {
            Some(raw) => Some(ContentLabel::parse(&raw).ok_or_else(|| {
                String::from(McpRefusal::InvalidParams(format!(
                    "unknown content_label '{raw}'"
                )))
            })?),
            None => None,
        };
        let input = SeatInput {
            path,
            purpose,
            tracker,
            base_commit: arg_str(args, "base_commit"),
            claimed_label,
            label_evidence: arg_str(args, "label_evidence").unwrap_or_default(),
        };
        let record = store.register(&input, now_epoch())?;
        serde_json::to_value(&record).map_err(|e| {
            String::from(McpRefusal::InvalidSeat(format!(
                "serialise stored seat: {e}"
            )))
        })
    }

    fn tool_seat_close(&mut self, args: &serde_json::Value) -> ToolResult {
        let store = self.seat_store()?;
        let path = arg_str(args, "path").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'path'".to_string(),
            ))
        })?;
        let record = store.close(&path, now_epoch())?;
        serde_json::to_value(&record).map_err(|e| {
            String::from(McpRefusal::InvalidSeat(format!(
                "serialise closed seat: {e}"
            )))
        })
    }

    fn tool_seat_census(&mut self, args: &serde_json::Value) -> ToolResult {
        let store = self.seat_store()?;
        let clearance_all = self.clearance_for(args) == Clearance::All;
        let include_closed = args
            .get("include_closed")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let sweep = args.get("sweep").and_then(|v| v.as_bool()).unwrap_or(false);
        let sweep_roots: Vec<PathBuf> = match args.get("sweep_roots") {
            Some(v) => v
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(PathBuf::from))
                        .collect()
                })
                .unwrap_or_default(),
            None => Vec::new(),
        };
        let roots = if !sweep_roots.is_empty() {
            sweep_roots
        } else if sweep {
            match std::env::var_os("HOME") {
                Some(home) => crate::seat::default_sweep_roots(&PathBuf::from(home)),
                None => Vec::new(),
            }
        } else {
            Vec::new()
        };
        let census = store.census(clearance_all, include_closed, &roots)?;
        serde_json::to_value(&census)
            .map_err(|e| String::from(McpRefusal::InvalidSeat(format!("serialise census: {e}"))))
    }

    fn tool_seat_overlap(&mut self, args: &serde_json::Value) -> ToolResult {
        let store = self.seat_store()?;
        let missing = |key: &str| {
            String::from(McpRefusal::InvalidParams(format!(
                "missing required argument '{key}'"
            )))
        };
        let a = arg_str(args, "a").ok_or_else(|| missing("a"))?;
        let b = arg_str(args, "b").ok_or_else(|| missing("b"))?;
        let clearance_all = self.clearance_for(args) == Clearance::All;
        let overlap = store.overlap(&a, &b, clearance_all)?;
        serde_json::to_value(&overlap)
            .map_err(|e| String::from(McpRefusal::InvalidSeat(format!("serialise overlap: {e}"))))
    }

    /// The fact store, opened per call. Single-writer
    /// discipline: bloch is the only process that writes the
    /// store — every other agent reads and writes THROUGH
    /// bloch's tools (stdio, per-call), never by opening the
    /// file. Unconfigured (no fact-store path resolved) is a
    /// named refusal.
    fn fact_store(&self) -> std::result::Result<FactStore, String> {
        let path = self.config.facts_path.as_ref().ok_or_else(|| {
            String::from(McpRefusal::FactsNotConfigured(
                "this server has no fact store configured; the fact tools are unavailable"
                    .to_string(),
            ))
        })?;
        FactStore::open(path).map_err(facts_err)
    }

    fn tool_artefact_resolve(&mut self, args: &serde_json::Value) -> ToolResult {
        let missing = |key: &str| {
            String::from(McpRefusal::InvalidParams(format!(
                "missing required argument '{key}'"
            )))
        };
        let name = arg_str(args, "name").ok_or_else(|| missing("name"))?;
        let clearance_all = self.clearance_for(args) == Clearance::All;
        let store = self.fact_store()?;
        let answer = store.resolve(&name, clearance_all).map_err(facts_err)?;
        serde_json::to_value(&answer).map_err(|e| facts_err(format!("serialise resolution: {e}")))
    }

    fn tool_fact_query(&mut self, args: &serde_json::Value) -> ToolResult {
        let filter = FactFilter {
            schema: arg_str(args, "schema"),
            entity: arg_str(args, "entity"),
            attribute: arg_str(args, "attribute"),
            generation: arg_str(args, "generation"),
        };
        let current_only = args
            .get("current_only")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let clearance_all = self.clearance_for(args) == Clearance::All;
        let limit = args
            .get("limit")
            .and_then(|v| v.as_u64())
            .map(|n| (n as usize).clamp(1, crate::facts::QUERY_LIMIT_MAX))
            .unwrap_or(100);
        let store = self.fact_store()?;
        let facts = store
            .query_facts(&filter, current_only, clearance_all, limit)
            .map_err(facts_err)?;
        let facts_json =
            serde_json::to_value(&facts).map_err(|e| facts_err(format!("serialise facts: {e}")))?;
        Ok(serde_json::json!({ "facts": facts_json, "count": facts.len() }))
    }

    fn tool_work_dedup(&mut self, args: &serde_json::Value) -> ToolResult {
        let missing = |key: &str| {
            String::from(McpRefusal::InvalidParams(format!(
                "missing required argument '{key}'"
            )))
        };
        let subject = arg_str(args, "subject").ok_or_else(|| missing("subject"))?;
        let clearance_all = self.clearance_for(args) == Clearance::All;
        let store = self.fact_store()?;
        let answer = store.dedup(&subject, clearance_all).map_err(facts_err)?;
        serde_json::to_value(&answer).map_err(|e| facts_err(format!("serialise dedup answer: {e}")))
    }

    fn tool_roadmap_state(&mut self, args: &serde_json::Value) -> ToolResult {
        let repo = self.repo_required(args)?.clone();
        let clearance = self.clearance_for(args);
        self.roadmap_json(&repo, clearance)
    }

    fn tool_roadmap_rollup(&mut self, args: &serde_json::Value) -> ToolResult {
        let clearance = self.clearance_for(args);
        let mut repos = Vec::new();
        for repo in &self.index.repos {
            if repo.roadmap.is_some() {
                if let Ok(v) = self.roadmap_json(repo, clearance) {
                    repos.push(v);
                }
            }
        }
        Ok(serde_json::json!({"repos": repos}))
    }
}

fn strip_frontmatter(content: &str) -> String {
    let mut lines = content.lines();
    if lines.next().map(|l| l.trim()) == Some("---") {
        let mut rest: Vec<&str> = Vec::new();
        let mut closed = false;
        for line in lines {
            if !closed && line.trim() == "---" {
                closed = true;
                continue;
            }
            if closed {
                rest.push(line);
            }
        }
        if closed {
            return rest.join("\n");
        }
    }
    content.to_string()
}

fn evidence_resolves(root: &Path, evidence: &str) -> bool {
    if let Some(sha) = evidence.strip_prefix("commit:") {
        let out = run_git(root, &["cat-file", "-t", sha.trim()]);
        return out == "commit";
    }
    if evidence.contains('/') || evidence.contains('\\') || evidence.starts_with('.') {
        // Repo-relative path evidence must stay inside the repo.
        let candidate = root.join(evidence);
        return candidate.is_file();
    }
    // Bare file name: resolve inside .ai/memory/.
    root.join(".ai").join("memory").join(evidence).is_file()
}

// ---------------------------------------------------------------------------
// JSON-RPC transport (stdio, hand-rolled, dual-era)
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// rmcp handler (v0.4): framing only. The domain logic above — index,
// lane law, gated writes, `call_tool` — is untouched by the SDK swap.
// ---------------------------------------------------------------------------

/// The rmcp handler: a thin framing shell over [`McpServer`].
///
/// The domain server is stateful (`&mut self`: the index rebuilds,
/// gated writes mutate files) and the hand-rolled transport served
/// strictly sequentially; a mutex preserves exactly that execution
/// contract under the SDK's concurrent dispatch. A poisoned lock is
/// recovered rather than propagated: the panic that poisoned it has
/// already been reported by the panicking call, and the domain
/// server's state is file-backed and rebuildable.
pub struct BlochHandler {
    server: Arc<Mutex<McpServer>>,
    tools: std::result::Result<Vec<Tool>, String>,
    profile: Profile,
}

impl BlochHandler {
    /// Wrap a built domain server for SDK serving.
    pub fn new(server: McpServer) -> BlochHandler {
        let profile = server.config.profile;
        BlochHandler {
            server: Arc::new(Mutex::new(server)),
            tools: rmcp_tools(profile),
            profile,
        }
    }
}

/// The served tool surface as rmcp [`Tool`] values, converted from
/// the declared definitions so the wire payload cannot drift
/// from [`tool_definitions`]. Conversion failure is a build-time
/// class bug (the definitions are compiled in), surfaced as an
/// internal error, never a silent drop.
fn rmcp_tools(profile: Profile) -> std::result::Result<Vec<Tool>, String> {
    let definitions = tool_definitions_for(profile);
    let mut tools = Vec::new();
    for def in definitions.as_array().cloned().unwrap_or_default() {
        let mut tool: Tool =
            serde_json::from_value(def).map_err(|e| format!("tool definition: {e}"))?;
        // MCP Apps (SEP-1865): the primary backing tool links the
        // rollup-board App resource. This is the only tool-side
        // change — the tool's results are untouched by it.
        if tool.name == "tracker_rollup" {
            tool.meta = Some(crate::app::tool_ui_meta());
        }
        tools.push(tool);
    }
    Ok(tools)
}

impl ServerHandler for BlochHandler {
    /// Modern era only: `server/discover` advertises exactly this
    /// one version and the SDK validates every request's `_meta`
    /// against it.
    fn supported_protocol_versions(&self) -> Cow<'static, [ProtocolVersion]> {
        Cow::Borrowed(&[ProtocolVersion::V_2026_07_28])
    }

    fn get_info(&self) -> RmcpServerConfig {
        let mut capabilities = ServerCapabilities::builder()
            .enable_tools()
            .enable_resources()
            .enable_prompts()
            .build();
        let mut extensions = ExtensionCapabilities::new();
        extensions.insert(
            crate::app::UI_EXTENSION_ID.to_string(),
            crate::app::extension_settings(),
        );
        capabilities.extensions = Some(extensions);
        RmcpServerConfig::new(capabilities)
            .with_server_info(Implementation::new("bloch", env!("CARGO_PKG_VERSION")))
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> std::result::Result<ListResourcesResult, ErrorData> {
        Ok(ListResourcesResult {
            resources: vec![crate::app::board_resource()],
            ..Default::default()
        })
    }

    /// Render the one Apps surface at read time, from live
    /// state, under the fail-closed general clearance (see
    /// `crate::app` law). Any other URI is a typed refusal.
    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> std::result::Result<ReadResourceResponse, ErrorData> {
        if request.uri != crate::app::BOARD_URI {
            return Err(ErrorData::invalid_params(
                format!("unknown resource: {}", request.uri),
                None,
            ));
        }
        let server = Arc::clone(&self.server);
        let outcome = tokio::task::spawn_blocking(move || {
            let mut server = server
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            crate::app::render_board(&mut server)
        })
        .await;
        match outcome {
            Ok(html) => Ok(
                ReadResourceResult::new(vec![ResourceContents::TextResourceContents {
                    uri: crate::app::BOARD_URI.to_string(),
                    mime_type: Some(crate::app::APP_MIME_TYPE.to_string()),
                    text: html,
                    meta: Some(crate::app::resource_ui_meta()),
                }])
                .into(),
            ),
            Err(join) => Err(ErrorData::internal_error(
                format!("render task failed: {join}"),
                None,
            )),
        }
    }

    /// Prompts primitive pilot (conventions audit §4, Owner ruling
    /// 2026-12-12): the three user-invoked workflows mirrored from
    /// the local-bloch skill. Every call is recorded in the
    /// prompts-invocation ledger — the pilot's measurement
    /// instrument (see [`crate::prompts`]).
    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> std::result::Result<ListPromptsResult, ErrorData> {
        crate::prompts::record_invocation(
            "prompts/list",
            None,
            crate::prompts::client_label(Some(&context.meta), &context).as_deref(),
        );
        Ok(ListPromptsResult {
            prompts: crate::prompts::prompt_definitions(),
            ..Default::default()
        })
    }

    /// An unknown prompt, a missing required argument, or a
    /// non-string argument is a typed refusal (`invalid_params`) —
    /// the gate working, not an obstacle to route around.
    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        context: RequestContext<RoleServer>,
    ) -> std::result::Result<GetPromptResponse, ErrorData> {
        crate::prompts::record_invocation(
            "prompts/get",
            Some(&request.name),
            crate::prompts::client_label(Some(&context.meta), &context).as_deref(),
        );
        let args = request.arguments.unwrap_or_default();
        match crate::prompts::render_prompt(&request.name, &args) {
            Ok(result) => Ok(result.into()),
            Err(e) => Err(ErrorData::invalid_params(e.to_string(), None)),
        }
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> std::result::Result<ListToolsResult, ErrorData> {
        let tools = self
            .tools
            .clone()
            .map_err(|e| ErrorData::internal_error(format!("internal_error: {e}"), None))?;
        Ok(ListToolsResult {
            tools,
            ..Default::default()
        })
    }

    /// Tool failures stay MCP `isError` results (never RPC errors),
    /// with the same payloads the hand-rolled transport produced:
    /// pretty-printed JSON text + `structuredContent` on success,
    /// the typed refusal message on failure. The one addition is
    /// the modern spec's `resultType` discriminator, set by the
    /// SDK constructors.
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> std::result::Result<CallToolResponse, ErrorData> {
        // Profile gate: a tool outside the served profile refuses
        // with the same typed refusal an unknown tool earns -- the
        // listed surface and the callable surface are one surface.
        if !self.profile.includes(&request.name) {
            let msg = String::from(McpRefusal::UnknownTool(request.name.to_string()));
            return Ok(CallToolResult::error(vec![ContentBlock::text(msg)]).into());
        }
        let args = request
            .arguments
            .map(serde_json::Value::Object)
            .unwrap_or_else(|| serde_json::json!({}));
        let outcome = {
            let mut server = self
                .server
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            server.call_tool(&request.name, &args)
        };
        match outcome {
            Ok(value) => {
                let text = serde_json::to_string_pretty(&value).unwrap_or_default();
                let mut result = CallToolResult::success(vec![ContentBlock::text(text)]);
                result.structured_content = Some(value);
                // MCP Apps link on the primary backing tool only;
                // the text result above is byte-identical whether
                // or not the client negotiated the extension (the
                // handler never inspects client capabilities).
                if request.name == "tracker_rollup" {
                    result.meta = Some(crate::app::tool_ui_meta());
                }
                Ok(result.into())
            }
            Err(msg) => Ok(CallToolResult::error(vec![ContentBlock::text(msg)]).into()),
        }
    }
}

/// Duplex buffer between the era guard and the SDK service. The
/// SDK consumes incrementally, so this only needs to cover
/// request/response bursts, not whole payloads.
const DUPLEX_BUFFER_BYTES: usize = 1024 * 1024;

/// Serve until stdin EOF: the era guard owns stdio, the SDK
/// service sits behind an in-process duplex, and a pump copies
/// its responses back to stdout through the same lock the guard
/// writes with. The `RunningService` is kept alive on
/// `waiting()` for the whole session — dropping it would close
/// the server after the first request.
async fn serve_modern(handler: BlochHandler) -> std::io::Result<()> {
    let (client_side, server_side) = tokio::io::duplex(DUPLEX_BUFFER_BYTES);
    let (server_read, server_write) = tokio::io::split(server_side);
    let (client_read, client_write) = tokio::io::split(client_side);
    let stdout: crate::guard::SharedStdout = Arc::new(tokio::sync::Mutex::new(tokio::io::stdout()));

    let ordering = crate::guard::Ordering::new();
    let serve = tokio::spawn(async move {
        let transport = AsyncRwTransport::new_server(server_read, server_write);
        match handler.serve(transport).await {
            Ok(running) => running
                .waiting()
                .await
                .map(|_| ())
                .map_err(|e| std::io::Error::other(e.to_string())),
            // The client closed the connection before selecting a
            // lifecycle (a probe, a spawn check, a client that only
            // ever wanted the refusal): bare EOF is a clean end of
            // session, as it was when the transport was hand-rolled.
            Err(rmcp::service::ServerInitializeError::ConnectionClosed(_)) => Ok(()),
            Err(e) => Err(std::io::Error::other(e.to_string())),
        }
    });
    let mut pump = tokio::spawn(crate::guard::pump(
        client_read,
        Arc::clone(&stdout),
        Arc::clone(&ordering),
    ));

    // When stdin reaches EOF the guard shuts the duplex write side
    // down, which ends the SDK service; the pump ends when the
    // service's transport drops. The pump wait is bounded as a
    // backstop: a response still in flight when the service ends
    // gets its chance to drain, but a wedged pump cannot hang exit.
    let guard_result = crate::guard::run(tokio::io::stdin(), client_write, stdout, ordering).await;
    let serve_result = match serve.await {
        Ok(result) => result,
        Err(e) => Err(std::io::Error::other(e.to_string())),
    };
    if tokio::time::timeout(std::time::Duration::from_secs(2), &mut pump)
        .await
        .is_err()
    {
        pump.abort();
    }
    guard_result.and(serve_result)
}

/// Map a fact-store error onto the wire refusal string: the
/// store's `corrupt fact store:` / `invalid fact:` prefixes keep
/// their distinct refusal codes across the MCP boundary.
fn facts_err(e: String) -> String {
    if let Some(rest) = e.strip_prefix("corrupt fact store: ") {
        String::from(McpRefusal::CorruptFactStore(rest.to_string()))
    } else if let Some(rest) = e.strip_prefix("invalid fact: ") {
        String::from(McpRefusal::InvalidFact(rest.to_string()))
    } else {
        String::from(McpRefusal::InvalidFact(e))
    }
}

/// Run the stdio MCP server until EOF on stdin.
///
/// stdout is the protocol channel — diagnostics go to stderr only.
/// Lines over [`RPC_MAX_LINE_BYTES`] are refused by the era guard
/// with a typed error and the server keeps serving. The domain
/// server is built synchronously (it indexes the roots); only the
/// framing runs on the async runtime, so the CLI's synchronous
/// command paths are untouched.
pub fn serve_stdio(config: ServerConfig) -> Result<()> {
    let server = McpServer::new(config)?;
    for skipped in &server.index.skipped_roots {
        eprintln!(
            "bloch: warning: configured root does not exist, skipped: {}",
            skipped.display()
        );
    }
    eprintln!(
        "bloch: MCP server ready ({} repos, {} entries, {} lessons)",
        server.index.repos.len(),
        server.index.entries.len(),
        server.index.lessons.len()
    );
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(serve_modern(BlochHandler::new(server)))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Tests: ~50/50 validation / adversarial (repo convention)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmp_root(name: &str) -> PathBuf {
        // Unique per call: every fixture() test in this process used
        // to share one directory keyed only by pid, so parallel tests
        // deleted each other's fixture trees mid-flight (NotFound
        // races at fixture setup). The counter keeps each test's tree
        // its own; the pid still separates concurrent test processes.
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "bloch-server-test-{}-{}-{}",
            name,
            std::process::id(),
            n
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    struct Fixture {
        base: PathBuf,
        repo_a: PathBuf,
        repo_b: PathBuf,
        ideas: PathBuf,
    }

    fn fixture() -> Fixture {
        let base = tmp_root("fleet");
        let repo_a = base.join("repo_a");
        let repo_b = base.join("repo_b");
        // repo_a: general lane, tracker generation 3, curated memory.
        let mem_a = repo_a.join(".ai").join("memory");
        fs::create_dir_all(mem_a.join("inbox")).unwrap();
        fs::write(
            mem_a.join("decisions.md"),
            "# Decisions\n\nThe widget sprocket decision: use sprockets everywhere.\n",
        )
        .unwrap();
        fs::write(mem_a.join("secret-notes.md"), "the password is hunter2\n").unwrap();
        fs::create_dir_all(repo_a.join("evidence")).unwrap();
        fs::write(
            repo_a.join("evidence").join("gate-run.txt"),
            "gate evidence",
        )
        .unwrap();
        fs::write(
            repo_a.join("CHECKLIST.md"),
            "---\ntracker_generation: 3\n---\n# Checklist\n\n## Core\n- [x] Sprockets wired memory:decisions.md\n- [x] Ghost item memory:missing.md\n- [ ] Open item\n- [~] Doing item\n",
        )
        .unwrap();
        crate::roadmap::bloch_init(&repo_a, Some(crate::roadmap::RepoKind::App)).unwrap();

        // repo_b: restricted lane, an nsfw lesson, an sfw attempt-fix lesson,
        // and an unlabelled attempt-fix (must default to nsfw).
        let mem_b = repo_b.join(".ai").join("memory");
        fs::create_dir_all(mem_b.join("inbox")).unwrap();
        fs::write(repo_b.join(".ai").join("lane"), "lane: restricted\n").unwrap();
        fs::write(
            mem_b.join("lessons.md"),
            "---\norigin_lane: restricted\ncontent_label: nsfw\nevidence: owner review 2026-10-27\n---\n# Lessons\n\n- adult scene pacing lesson: hold the beat two frames longer.\n",
        )
        .unwrap();
        fs::write(
            mem_b.join("inbox").join("1700000000-worker-attempt-fix-r-201.md"),
            "---\norigin_lane: restricted\ncontent_label: sfw\nevidence: lesson text is a rust build fix; reviewed\n---\n# Attempt fix — R-201\n\ncargo generics fix lesson: annotate the turbofish explicitly.\n",
        )
        .unwrap();
        fs::write(
            mem_b
                .join("inbox")
                .join("1700000001-worker-attempt-fix-r-999.md"),
            "# Attempt fix — R-999\n\nunlabelled mystery lesson about wombats.\n",
        )
        .unwrap();

        let ideas = base.join("IDEAS.md");
        fs::write(
            &ideas,
            "# Ideas\n\n| ID | Statement | Home | State | Aliases |\n|---|---|---|---|---|\n| IDEA-0001 | Central memory server | bloch | commissioned | bloch-mcp, memory-server |\n| IDEA-0002 | Widget toolkit | widgets | ideation | |\n",
        )
        .unwrap();
        Fixture {
            base,
            repo_a,
            repo_b,
            ideas,
        }
    }

    fn policy_text() -> String {
        let future = now_epoch() + 3600;
        format!(
            "lease repo_a worker-1 3 {}\nlease repo_a pax 3 {}\nlease repo_a worker-2 3 1\n",
            future, future
        )
    }

    fn server(fx: &Fixture) -> McpServer {
        let policy_path = fx.base.join("appa.toml");
        fs::write(&policy_path, policy_text()).unwrap();
        McpServer::new(ServerConfig {
            profile: Profile::Full,
            index_dir: None,
            board_path: None,
            ideas_path: Some(fx.ideas.clone()),
            leases_path: None,
            policy_path: Some(policy_path),
            outcomes_path: Some(fx.base.join("outcomes.jsonl")),
            edit_records_path: None,
            seats_path: None,
            facts_path: None,
            roots: vec![fx.repo_a.clone(), fx.repo_b.clone()],
            signet: None,
        })
        .unwrap()
    }

    /// Drive one tool call and shape the outcome exactly as the
    /// wire presents it (text content + structuredContent on
    /// success, isError text on failure), so the domain assertions
    /// below read unchanged from the hand-rolled era. Wire framing
    /// itself is gated in `crate::guard` tests and `tests/era.rs`.
    fn call(server: &mut McpServer, name: &str, args: serde_json::Value) -> serde_json::Value {
        match server.call_tool(name, &args) {
            Ok(value) => serde_json::json!({
                "result": {
                    "content": [{
                        "text": serde_json::to_string_pretty(&value).unwrap_or_default(),
                        "type": "text"
                    }],
                    "isError": false,
                    "structuredContent": value
                }
            }),
            Err(msg) => serde_json::json!({
                "result": {
                    "content": [{"text": msg, "type": "text"}],
                    "isError": true
                }
            }),
        }
    }

    fn result_text(resp: &serde_json::Value) -> String {
        resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or("")
            .to_string()
    }

    fn is_error(resp: &serde_json::Value) -> bool {
        resp["result"]["isError"].as_bool().unwrap_or(false)
    }

    // --- validation -------------------------------------------------------

    #[test]
    fn tool_definitions_surface() {
        // The served surface, asserted on the definitions the SDK
        // handler converts from. Era negotiation (initialize
        // refusal, discover) is wire framing: gated in
        // `crate::guard` tests and `tests/era.rs`.
        let tools = tool_definitions();
        let tools = tools.as_array().unwrap();
        assert_eq!(tools.len(), 29);
        for t in tools {
            assert!(
                t["annotations"]["readOnlyHint"].is_boolean(),
                "tool {}",
                t["name"]
            );
            assert!(t["inputSchema"]["properties"].is_object());
        }
        let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
        for expected in [
            "memory_search",
            "memory_get",
            "memory_claims",
            "memory_explain",
            "memory_status",
            "memory_propose",
            "memory_promote",
            "tracker_state",
            "tracker_rollup",
            "idea_lookup",
            "idea_register",
            "lessons_search",
            "lessons_lineage",
            "roadmap_state",
            "roadmap_rollup",
            "outcome_record",
            "outcome_list",
            "editrecord_add",
            "editrecord_replace",
            "editrecord_remove",
            "editrecord_list",
            "editrecord_match",
            "seat_register",
            "seat_close",
            "seat_census",
            "seat_overlap",
        ] {
            assert!(names.contains(&expected), "missing {}", expected);
        }
    }

    /// Canonical JSON (object keys sorted recursively) for
    /// order-insensitive payload comparison.
    fn canonical(value: &serde_json::Value) -> String {
        fn sort(value: &serde_json::Value) -> serde_json::Value {
            match value {
                serde_json::Value::Object(map) => {
                    let mut pairs: Vec<(&String, &serde_json::Value)> = map.iter().collect();
                    pairs.sort_by(|a, b| a.0.cmp(b.0));
                    let mut out = serde_json::Map::new();
                    for (k, v) in pairs {
                        out.insert(k.clone(), sort(v));
                    }
                    serde_json::Value::Object(out)
                }
                serde_json::Value::Array(items) => {
                    serde_json::Value::Array(items.iter().map(sort).collect())
                }
                other => other.clone(),
            }
        }
        serde_json::to_string(&sort(value)).unwrap()
    }

    #[test]
    fn tool_definition_enums_match_server_vocabularies() {
        // Decision 17 formalization: every enum in the served schemas
        // must name exactly the vocabulary the server's own parsers
        // and gates accept — no more (fabricated values) and no less
        // (an enum that narrows acceptance is a semantics change).
        let tools = tool_definitions();
        let get = |tool: &str, field: &str| {
            let t = tools
                .as_array()
                .unwrap()
                .iter()
                .find(|t| t["name"] == tool)
                .unwrap_or_else(|| panic!("tool {tool}"));
            t["inputSchema"]["properties"][field]["enum"]
                .as_array()
                .unwrap_or_else(|| panic!("{tool}.{field} carries no enum"))
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect::<Vec<_>>()
        };
        // Validation: each enum value is accepted by its parser/gate.
        for v in get("outcome_record", "result") {
            assert!(crate::outcome::OutcomeResult::parse(&v).is_some(), "{v}");
        }
        for v in get("outcome_record", "verification") {
            assert!(
                crate::outcome::VerificationStrength::parse(&v).is_some(),
                "{v}"
            );
        }
        for v in get("outcome_record", "origin_lane") {
            assert!(Lane::parse(&v).is_some(), "{v}");
        }
        for v in get("outcome_record", "content_label") {
            assert!(ContentLabel::parse(&v).is_some(), "{v}");
        }
        for v in get("memory_propose", "content_label") {
            assert!(ContentLabel::parse(&v).is_some(), "{v}");
        }
        for v in get("memory_promote", "reclassify_to") {
            assert!(ContentLabel::parse(&v).is_some(), "{v}");
        }
        assert_eq!(
            get("memory_promote", "to"),
            vec!["decisions.md", "patterns.md", "current.md", "lessons.md"]
        );
        assert_eq!(get("memory_promote", "promoter"), vec!["pax", "owner"]);
        assert_eq!(get("idea_register", "registrar"), vec!["pax", "owner"]);
        assert_eq!(
            get("memory_search", "state"),
            vec!["inbox", "promoted", "archive"]
        );
        // Clearance: the enum covers every distinctly-behaving input
        // class of clearance_for (general default, restricted/all and
        // the ntranch legacy alias mapping to full clearance).
        assert_eq!(
            get("memory_search", "clearance"),
            vec!["general", "restricted", "all", "ntranch"]
        );
        // Adversarial: values outside the enums refuse at the parsers,
        // so the enums do not overstate acceptance either.
        assert!(crate::outcome::OutcomeResult::parse("unknown").is_none());
        assert!(crate::outcome::VerificationStrength::parse("guessed").is_none());
        assert!(Lane::parse("public").is_none());
        assert!(ContentLabel::parse("explicit").is_none());
    }

    #[test]
    fn rmcp_tools_match_definitions() {
        // The SDK-served surface must be the definitions, exactly:
        // same tools, same order, same schemas and annotations
        // under canonical comparison. This is the in-suite half of
        // the migration parity gate (the wire half is the probe).
        let served = serde_json::to_value(rmcp_tools(Profile::Full).unwrap()).unwrap();
        assert_eq!(canonical(&served), canonical(&tool_definitions()));
    }

    #[test]
    fn profile_parse_and_membership() {
        assert_eq!(Profile::parse("core"), Some(Profile::Core));
        assert_eq!(Profile::parse("full"), Some(Profile::Full));
        assert_eq!(Profile::parse("bogus"), None);
        assert_eq!(Profile::default(), Profile::Core);
        assert!(Profile::Full.includes("seat_census"));
        assert!(Profile::Core.includes("memory_search"));
        assert!(Profile::Core.includes("tracker_rollup"));
        assert!(!Profile::Core.includes("seat_census"));
        assert!(!Profile::Core.includes("outcome_record"));
        assert!(!Profile::Core.includes("no_such_tool"));
    }

    #[test]
    fn core_profile_is_a_byte_identical_subset_of_full() {
        // Semantic identity of the split: every core tool object is
        // the full-surface object, unchanged -- filtering removes
        // whole tools only.
        let full = tool_definitions();
        let core = tool_definitions_for(Profile::Core);
        let core = core.as_array().unwrap();
        assert_eq!(core.len(), Profile::CORE_TOOLS.len());
        let names: Vec<&str> = core.iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, Profile::CORE_TOOLS);
        for tool in core {
            let twin = full
                .as_array()
                .unwrap()
                .iter()
                .find(|t| t["name"] == tool["name"])
                .expect("core tool exists in full surface");
            assert_eq!(canonical(tool), canonical(twin), "tool {}", tool["name"]);
        }
        // The served (rmcp-converted) core surface is the core
        // definitions, exactly -- the wire cannot drift either.
        let served = serde_json::to_value(rmcp_tools(Profile::Core).unwrap()).unwrap();
        assert_eq!(
            canonical(&served),
            canonical(&tool_definitions_for(Profile::Core))
        );
    }

    #[test]
    fn core_profile_payload_stays_within_budget() {
        // Budget test (fathom pattern): pins the achieved core size
        // so the split cannot silently regrow. Instrument of record
        // (diet lane, cl100k_base over json.dumps(tools) of the
        // served array): budget 2,500 tok; full surface 7,177 tok;
        // core 2,420 tok. Rust cannot run that instrument in-tree,
        // so this test pins its two Rust-side proxies -- compact
        // serialized bytes and total description characters --
        // measured on the rmcp-served core surface at landing:
        // bytes 9,094 (definitions form), desc chars 4,521.
        let served = serde_json::to_value(rmcp_tools(Profile::Core).unwrap()).unwrap();
        let tools = served.as_array().unwrap();
        assert_eq!(tools.len(), 9);
        let bytes = serde_json::to_string(&served).unwrap().len();
        assert!(bytes <= 9_600, "core payload bytes {bytes} over cap 9600");
        fn desc_chars(value: &serde_json::Value) -> usize {
            match value {
                serde_json::Value::Object(map) => map
                    .iter()
                    .map(|(k, v)| {
                        if k == "description" {
                            v.as_str().map_or(0, |s| s.chars().count())
                        } else {
                            desc_chars(v)
                        }
                    })
                    .sum(),
                serde_json::Value::Array(items) => items.iter().map(desc_chars).sum(),
                _ => 0,
            }
        }
        let chars = desc_chars(&served);
        assert!(
            chars <= 4_800,
            "core description chars {chars} over cap 4800"
        );
        eprintln!("core payload: {bytes} bytes, {chars} description chars");
    }

    #[test]
    fn memory_search_and_get() {
        let fx = fixture();
        let mut srv = server(&fx);
        let resp = call(
            &mut srv,
            "memory_search",
            serde_json::json!({"query": "widget sprocket"}),
        );
        assert!(!is_error(&resp));
        let text = result_text(&resp);
        assert!(text.contains("decisions.md"), "{}", text);
        let structured = &resp["result"]["structuredContent"];
        let id = structured["results"][0]["id"].as_str().unwrap().to_string();
        let resp = call(&mut srv, "memory_get", serde_json::json!({"id": id}));
        assert!(!is_error(&resp));
        assert!(result_text(&resp).contains("use sprockets everywhere"));
        let _ = fs::remove_dir_all(&fx.base);
    }

    // --- claims (B1) --------------------------------------------------------

    fn claim_line(id: &str, supersedes: Option<&str>, extra: &str) -> String {
        let sup = match supersedes {
            Some(s) => format!("\"{s}\""),
            None => "null".to_string(),
        };
        format!(
            "{{\"id\":\"{id}\",\"subject\":\"widget\",\"predicate\":\"test_suite\",\"value\":\"value of {id}\",\"kind\":\"fact\",\"source\":\".ai/memory/decisions.md\",\"recorded_at\":\"2026-10-06\",\"supersedes\":{sup},\"confidence\":1.0{extra}}}"
        )
    }

    fn write_claims(repo: &Path, lines: &[String]) {
        let mem = repo.join(".ai").join("memory");
        fs::create_dir_all(&mem).unwrap();
        fs::write(mem.join("claims.jsonl"), lines.join("\n") + "\n").unwrap();
    }

    #[test]
    fn claims_query_current_truth_and_filters() {
        let fx = fixture();
        write_claims(
            &fx.repo_a,
            &[
                claim_line("c-1", None, ""),
                claim_line("c-2", Some("c-1"), ""),
                claim_line("c-3", Some("c-2"), ""),
            ],
        );
        let mut srv = server(&fx);
        // Default: current truth only — the chain head.
        let resp = call(&mut srv, "memory_claims", serde_json::json!({}));
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let sc = &resp["result"]["structuredContent"];
        assert_eq!(sc["total"], 1);
        assert_eq!(sc["claims"][0]["id"], "c-3");
        assert_eq!(sc["claims"][0]["supersedes"], "c-2");
        // include_superseded serves the whole chain, annotated.
        let resp = call(
            &mut srv,
            "memory_claims",
            serde_json::json!({"include_superseded": true}),
        );
        let sc = &resp["result"]["structuredContent"];
        assert_eq!(sc["total"], 3);
        let c1 = sc["claims"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == "c-1")
            .unwrap();
        assert_eq!(c1["superseded_by"][0], "c-2");
        // Subject filter that matches nothing.
        let resp = call(
            &mut srv,
            "memory_claims",
            serde_json::json!({"subject": "gadget"}),
        );
        assert_eq!(resp["result"]["structuredContent"]["total"], 0);
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn claims_lane_visibility_and_explain_wall() {
        let fx = fixture();
        // repo_b is restricted-lane: unlabelled claims default nsfw.
        write_claims(&fx.repo_b, &[claim_line("b-1", None, "")]);
        let mut srv = server(&fx);
        let resp = call(&mut srv, "memory_claims", serde_json::json!({}));
        assert_eq!(resp["result"]["structuredContent"]["total"], 0);
        let resp = call(
            &mut srv,
            "memory_claims",
            serde_json::json!({"clearance": "restricted"}),
        );
        assert_eq!(resp["result"]["structuredContent"]["total"], 1);
        // Explain on the nsfw claim: refused for a general caller,
        // served for a cleared one.
        let resp = call(
            &mut srv,
            "memory_explain",
            serde_json::json!({"claim_id": "b-1"}),
        );
        assert!(is_error(&resp));
        assert!(
            result_text(&resp).contains("lane_forbidden"),
            "{}",
            result_text(&resp)
        );
        let resp = call(
            &mut srv,
            "memory_explain",
            serde_json::json!({"claim_id": "b-1", "clearance": "restricted"}),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn explain_walks_the_full_chain() {
        let fx = fixture();
        write_claims(
            &fx.repo_a,
            &[
                claim_line("c-1", None, ""),
                claim_line("c-2", Some("c-1"), ""),
                claim_line("c-3", Some("c-2"), ""),
            ],
        );
        let mut srv = server(&fx);
        let resp = call(
            &mut srv,
            "memory_explain",
            serde_json::json!({"claim_id": "c-3"}),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let sc = &resp["result"]["structuredContent"];
        let ancestors: Vec<&str> = sc["ancestors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["id"].as_str().unwrap())
            .collect();
        assert_eq!(ancestors, vec!["c-2", "c-1"]);
        let resp = call(
            &mut srv,
            "memory_explain",
            serde_json::json!({"claim_id": "c-1"}),
        );
        let sc = &resp["result"]["structuredContent"];
        let descendants: Vec<&str> = sc["descendants"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["id"].as_str().unwrap())
            .collect();
        assert_eq!(descendants, vec!["c-2", "c-3"]);
        // Missing id: named not-found refusal.
        let resp = call(
            &mut srv,
            "memory_explain",
            serde_json::json!({"claim_id": "nope"}),
        );
        assert!(is_error(&resp));
        assert!(
            result_text(&resp).contains("claim_not_found"),
            "{}",
            result_text(&resp)
        );
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn explain_ambiguous_id_refused_by_name() {
        let fx = fixture();
        // Two lines, one id, different facts — the
        // extraction-corpus collision shape.
        write_claims(
            &fx.repo_a,
            &[claim_line("dup", None, ""), claim_line("dup", None, "")],
        );
        let mut srv = server(&fx);
        let resp = call(
            &mut srv,
            "memory_explain",
            serde_json::json!({"claim_id": "dup"}),
        );
        assert!(is_error(&resp));
        let text = result_text(&resp);
        assert!(text.contains("claim_id_ambiguous"), "{text}");
        assert!(text.contains("repo_a"), "{text}");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn claims_ingest_refusal_is_recorded_not_silent() {
        let fx = fixture();
        // repo_a is general-lane: a claim asserting nsfw without
        // evidence is not honored by decide() — refused by name.
        write_claims(
            &fx.repo_a,
            &[
                claim_line("ok-1", None, ""),
                claim_line("bad-1", None, ",\"content_label\":\"nsfw\""),
            ],
        );
        let mut srv = server(&fx);
        assert_eq!(srv.index.claim_refusals.len(), 1);
        assert_eq!(
            srv.index.claim_refusals[0].claim_id.as_deref(),
            Some("bad-1")
        );
        let resp = call(&mut srv, "memory_claims", serde_json::json!({}));
        assert_eq!(resp["result"]["structuredContent"]["total"], 1);
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn claims_malformed_file_and_cycle_fail_the_build() {
        let fx = fixture();
        write_claims(&fx.repo_a, &["{\"id\": 7}".to_string()]);
        let cfg = ServerConfig {
            profile: Profile::Full,
            index_dir: None,
            board_path: None,
            ideas_path: None,
            leases_path: None,
            policy_path: None,
            outcomes_path: None,
            edit_records_path: None,
            seats_path: None,
            facts_path: None,
            roots: vec![fx.repo_a.clone()],
            signet: None,
        };
        let err = match McpServer::new(cfg.clone()) {
            Ok(_) => panic!("malformed claims file must fail the build"),
            Err(e) => e,
        };
        assert!(format!("{err}").contains("claims ingest failed"), "{err}");
        // A supersession cycle is corrupt data: the build fails,
        // naming the cycle.
        write_claims(
            &fx.repo_a,
            &[
                claim_line("x-1", Some("x-2"), ""),
                claim_line("x-2", Some("x-1"), ""),
            ],
        );
        let err = match McpServer::new(cfg) {
            Ok(_) => panic!("supersession cycle must fail the build"),
            Err(e) => e,
        };
        assert!(format!("{err}").contains("supersession cycle"), "{err}");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn rebuild_from_files_identical_answers() {
        let fx = fixture();
        let mut srv = server(&fx);
        let q = serde_json::json!({"query": "sprocket"});
        let before = call(&mut srv, "memory_search", q.clone());
        srv.rebuild().unwrap();
        let after = call(&mut srv, "memory_search", q);
        assert_eq!(before, after, "rebuild must not change answers");
        let _ = fs::remove_dir_all(&fx.base);
    }

    // --- chunk index (B2) ---------------------------------------------------

    #[test]
    fn memory_status_reports_index_and_claims() {
        let fx = fixture();
        write_claims(
            &fx.repo_a,
            &[claim_line("s-1", None, ""), claim_line("s-2", None, "")],
        );
        let mut srv = server(&fx);
        let resp = call(&mut srv, "memory_status", serde_json::json!({}));
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let sc = &resp["result"]["structuredContent"];
        assert!(sc["files_indexed"].as_u64().unwrap() >= 1, "{sc}");
        assert!(sc["chunks"].as_u64().unwrap() >= 1, "{sc}");
        assert_eq!(sc["claims"]["total"], 2);
        assert_eq!(sc["claims"]["current"], 2);
        assert!(
            sc["store_path"].is_null(),
            "fixture servers run in-memory: {sc}"
        );
        assert_eq!(sc["repos"].as_array().unwrap().len(), 2);
        let _ = fs::remove_dir_all(&fx.base);
    }

    /// The fixture server with caller-chosen roots (the
    /// skip-and-warn tests below); `server` above keeps its
    /// fixed two-root shape for the pre-existing tests.
    fn server_with_roots(fx: &Fixture, roots: Vec<PathBuf>) -> McpServer {
        let policy_path = fx.base.join("appa.toml");
        fs::write(&policy_path, policy_text()).unwrap();
        McpServer::new(ServerConfig {
            profile: Profile::Full,
            index_dir: None,
            board_path: None,
            ideas_path: Some(fx.ideas.clone()),
            leases_path: None,
            policy_path: Some(policy_path),
            outcomes_path: Some(fx.base.join("outcomes.jsonl")),
            edit_records_path: None,
            seats_path: None,
            facts_path: None,
            roots,
            signet: None,
        })
        .unwrap()
    }

    fn config_with_roots(fx: &Fixture, roots: Vec<PathBuf>) -> ServerConfig {
        let policy_path = fx.base.join("appa.toml");
        fs::write(&policy_path, policy_text()).unwrap();
        ServerConfig {
            profile: Profile::Full,
            index_dir: None,
            board_path: None,
            ideas_path: Some(fx.ideas.clone()),
            leases_path: None,
            policy_path: Some(policy_path),
            outcomes_path: Some(fx.base.join("outcomes.jsonl")),
            edit_records_path: None,
            seats_path: None,
            facts_path: None,
            roots,
            signet: None,
        }
    }

    #[test]
    fn missing_root_is_skipped_and_surfaced() {
        let fx = fixture();
        let missing = fx.base.join("no-such-repo");
        let mut srv = server_with_roots(
            &fx,
            vec![fx.repo_a.clone(), missing.clone(), fx.repo_b.clone()],
        );
        assert_eq!(srv.index.repos.len(), 2);
        assert_eq!(srv.index.skipped_roots, vec![missing.clone()]);
        let resp = call(&mut srv, "memory_status", serde_json::json!({}));
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let sc = &resp["result"]["structuredContent"];
        assert_eq!(
            sc["skipped_roots"],
            serde_json::json!([missing.to_string_lossy().to_string()])
        );
        assert_eq!(sc["repos"].as_array().unwrap().len(), 2);
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn private_memory_root_stays_fatal_through_build() {
        // Adversarial (skip-and-warn FC-2): the skip covers
        // missing paths only; the §8 private-memory refusal is
        // a different error class and must still fail the build.
        let fx = fixture();
        let home = PathBuf::from(std::env::var_os("HOME").unwrap());
        let cfg = config_with_roots(&fx, vec![home]);
        let err = match McpServer::new(cfg) {
            Ok(_) => panic!("private-memory root must be refused"),
            Err(e) => e,
        };
        assert!(
            format!("{err}").contains("private memory"),
            "refusal must name the private-memory law: {err}"
        );
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[cfg(unix)]
    #[test]
    fn unreadable_root_stays_fatal_through_build() {
        // Adversarial (skip-and-warn FC-2): a root beneath a
        // directory without search permission canonicalizes to
        // PermissionDenied, not NotFound — the skip must not
        // swallow it.
        use std::os::unix::fs::PermissionsExt;
        let fx = fixture();
        let locked = fx.base.join("locked");
        let inner = locked.join("inner-repo");
        fs::create_dir_all(&inner).unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        let cfg = config_with_roots(&fx, vec![inner]);
        let result = McpServer::new(cfg);
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(
            result.is_err(),
            "unreadable root must stay fatal, not be skipped"
        );
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn search_results_carry_chunk_provenance() {
        let fx = fixture();
        let mut srv = server(&fx);
        let resp = call(
            &mut srv,
            "memory_search",
            serde_json::json!({"query": "widget sprocket"}),
        );
        assert!(!is_error(&resp));
        let sc = &resp["result"]["structuredContent"];
        let first = &sc["results"][0];
        let lines = first["lines"].as_str().expect("chunk hit carries lines");
        assert!(lines.starts_with('L'), "{lines}");
        assert!(first["score"].as_u64().unwrap() >= 2, "{first}");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn chunk_store_reuse_and_dump_determinism() {
        let fx = fixture();
        let store = fx.base.join("chunk-store");
        let cfg = |dir: &Path| ServerConfig {
            profile: Profile::Full,
            board_path: None,
            ideas_path: None,
            index_dir: Some(dir.to_path_buf()),
            leases_path: None,
            policy_path: None,
            outcomes_path: None,
            edit_records_path: None,
            seats_path: None,
            facts_path: None,
            roots: vec![fx.repo_a.clone(), fx.repo_b.clone()],
            signet: None,
        };
        // Cold store A: everything is re-chunked.
        let srv_a = McpServer::new(cfg(&store)).unwrap();
        assert!(srv_a.chunks.rebuilt_files > 0);
        // Cold store B over the same fleet: identical dump —
        // the determinism contract across independent builds.
        let store_b = fx.base.join("chunk-store-b");
        let srv_b = McpServer::new(cfg(&store_b)).unwrap();
        assert_eq!(srv_a.chunks.dump_hash(), srv_b.chunks.dump_hash());
        // Warm store A: nothing re-chunked, same dump.
        let srv_a2 = McpServer::new(cfg(&store)).unwrap();
        assert_eq!(srv_a2.chunks.rebuilt_files, 0);
        assert_eq!(srv_a.chunks.dump_hash(), srv_a2.chunks.dump_hash());
        let _ = fs::remove_dir_all(&fx.base);
    }

    // --- lineage (spike round 2) -------------------------------------

    const SIG_A: &str = "cargo test | E0308 | mismatched types";
    const SIG_B: &str = "cargo build | E0277 | trait bound not satisfied";

    /// Lineage fixture with known-by-construction answers. repo_c
    /// (general lane) holds four sfw attempt-fix lessons (R-101..104),
    /// two fail events (R-101/SIG_A labelled sfw, R-102/SIG_B
    /// labelled nsfw), and an outcome store written to the fixture
    /// base: tiger-style-rust failed on R-101 (sfw), was ok on R-103,
    /// failed on R-104 (nsfw), and was abandoned unjoined (no task);
    /// tiger-style-lua failed on R-102 (sfw); lucky-skill was ok on
    /// R-103. Every derived edge is therefore enumerable by hand.
    fn lineage_fixture() -> Fixture {
        let base = tmp_root("lineage");
        let repo_c = base.join("repo_c");
        let repo_empty = base.join("repo_empty");
        fs::create_dir_all(&repo_empty).unwrap();
        let mem = repo_c.join(".ai").join("memory");
        fs::create_dir_all(mem.join("inbox")).unwrap();
        for (task, body) in [
            ("r-101", "fix the mismatched types lesson"),
            ("r-102", "fix the trait bound lesson"),
            ("r-103", "lesson for the lucky task"),
            ("r-104", "lesson whose only joining outcome is nsfw"),
        ] {
            fs::write(
                mem.join("inbox")
                    .join(format!("1700000000-worker-attempt-fix-{task}.md")),
                format!(
                    "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\n---\n# Attempt fix\n\n{body}\n"
                ),
            )
            .unwrap();
        }
        let stamp = |label: ContentLabel| LabelStamp {
            origin_lane: Lane::General,
            content_label: label,
            evidence: "fixture".to_string(),
        };
        let mut ev_a =
            crate::roadmap::AttemptEvent::new("R-101", "fail", "worker", &stamp(ContentLabel::Sfw));
        ev_a.signature = SIG_A.to_string();
        let mut ev_b = crate::roadmap::AttemptEvent::new(
            "R-102",
            "fail",
            "worker",
            &stamp(ContentLabel::Nsfw),
        );
        ev_b.signature = SIG_B.to_string();
        fs::write(
            mem.join("attempts.jsonl"),
            format!(
                "{}\n{}\n",
                crate::roadmap::attempt_to_json(&ev_a),
                crate::roadmap::attempt_to_json(&ev_b)
            ),
        )
        .unwrap();
        let outcome = |id: &str,
                       skills: &[&str],
                       result: &str,
                       task: Option<&str>,
                       lane: &str,
                       label: &str| {
            let mut v = serde_json::json!({
                "outcome_id": id,
                "server": "phlow",
                "asked": "fixture run",
                "result": result,
                "verification": "tool_checked",
                "skills": skills,
                "origin_lane": lane,
                "content_label": label,
                "evidence": "fixture gate log",
                "recorded_at_epoch": 1791300092
            });
            if let Some(t) = task {
                v["task"] = serde_json::json!(t);
            }
            serde_json::to_string(&v).unwrap()
        };
        let lines = [
            outcome(
                "o-neg-sfw",
                &["tiger-style-rust"],
                "failed",
                Some("R-101"),
                "general",
                "sfw",
            ),
            outcome(
                "o-ok",
                &["tiger-style-rust"],
                "ok",
                Some("R-103"),
                "general",
                "sfw",
            ),
            outcome(
                "o-neg-nsfw",
                &["tiger-style-rust"],
                "failed",
                Some("R-104"),
                "restricted",
                "nsfw",
            ),
            outcome(
                "o-unjoined",
                &["tiger-style-rust"],
                "abandoned",
                None,
                "general",
                "sfw",
            ),
            outcome(
                "o-lua",
                &["tiger-style-lua"],
                "failed",
                Some("R-102"),
                "general",
                "sfw",
            ),
            outcome(
                "o-lucky",
                &["lucky-skill"],
                "ok",
                Some("R-103"),
                "general",
                "sfw",
            ),
        ];
        fs::write(base.join("outcomes.jsonl"), lines.join("\n") + "\n").unwrap();
        Fixture {
            ideas: base.join("IDEAS.md"),
            base,
            repo_a: repo_c,
            repo_b: repo_empty,
        }
    }

    fn lineage_call(srv: &mut McpServer, args: serde_json::Value) -> serde_json::Value {
        let resp = call(srv, "lessons_lineage", args);
        assert!(
            !is_error(&resp),
            "lineage call failed: {}",
            result_text(&resp)
        );
        resp["result"]["structuredContent"].clone()
    }

    #[test]
    fn lineage_derived_edges_match_the_hand_checked_set() {
        // Precision gate: the fixture's complete derived edge set,
        // hand-checked against the source records by construction —
        // 15 of 15 edges exactly as enumerated (100% ≥ 90% target).
        let fx = lineage_fixture();
        let srv = server(&fx);
        let lin = &srv.index.lineage;
        assert_eq!(
            lin.lesson_tasks,
            vec![
                (0, "R-101".to_string()),
                (1, "R-102".to_string()),
                (2, "R-103".to_string()),
                (3, "R-104".to_string()),
            ]
        );
        assert_eq!(
            lin.lesson_signatures,
            vec![
                (0, SIG_A.to_string(), ContentLabel::Sfw),
                (1, SIG_B.to_string(), ContentLabel::Nsfw),
            ]
        );
        assert_eq!(
            lin.outcome_skills,
            vec![
                (0, "tiger-style-rust".to_string()),
                (1, "tiger-style-rust".to_string()),
                (2, "tiger-style-rust".to_string()),
                (3, "tiger-style-rust".to_string()),
                (4, "tiger-style-lua".to_string()),
                (5, "lucky-skill".to_string()),
            ]
        );
        // o-unjoined (index 3) contributes no outcome→task edge.
        assert_eq!(
            lin.outcome_tasks,
            vec![
                (0, "R-101".to_string()),
                (1, "R-103".to_string()),
                (2, "R-104".to_string()),
                (4, "R-102".to_string()),
                (5, "R-103".to_string()),
            ]
        );
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn lineage_q1_answers_from_signature() {
        let fx = lineage_fixture();
        let mut srv = server(&fx);
        // Positive control: SIG_A's evidencing fail is sfw, so even a
        // general caller gets the R-101 lesson.
        let v = lineage_call(&mut srv, serde_json::json!({"signature": SIG_A}));
        assert_eq!(v["question"], "signature");
        assert_eq!(v["count"], 1);
        assert_eq!(v["lessons"][0]["task"], "R-101");
        // Negative control: an unknown signature answers empty.
        let v = lineage_call(
            &mut srv,
            serde_json::json!({"signature": "cargo test | E9999 | never seen"}),
        );
        assert_eq!(v["count"], 0);
        assert!(v["lessons"].as_array().unwrap().is_empty());
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn lineage_q2_answers_from_negative_skill_outcomes() {
        let fx = lineage_fixture();
        let mut srv = server(&fx);
        // Positive control (general caller): only the sfw negative
        // outcome joins — R-101. The ok outcome on R-103 and the
        // unjoined abandoned outcome contribute nothing.
        let v = lineage_call(&mut srv, serde_json::json!({"skill": "tiger-style-rust"}));
        assert_eq!(v["question"], "skill");
        assert_eq!(v["count"], 1);
        assert_eq!(v["lessons"][0]["task"], "R-101");
        assert_eq!(v["tasks"], serde_json::json!(["R-101"]));
        // Another skill's negative outcome joins its own task.
        let v = lineage_call(&mut srv, serde_json::json!({"skill": "tiger-style-lua"}));
        assert_eq!(v["count"], 1);
        assert_eq!(v["lessons"][0]["task"], "R-102");
        // Negative controls: a skill with only an ok outcome, and a
        // skill with no outcomes at all, both answer empty.
        let v = lineage_call(&mut srv, serde_json::json!({"skill": "lucky-skill"}));
        assert_eq!(v["count"], 0);
        let v = lineage_call(&mut srv, serde_json::json!({"skill": "never-used"}));
        assert_eq!(v["count"], 0);
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn lineage_per_hop_clearance_blocks_lane_leaks() {
        // Adversarial set: every restricted hop must be invisible to
        // a general caller — in the lessons AND in the counts.
        let fx = lineage_fixture();
        let mut srv = server(&fx);
        // Q1: SIG_B's only evidencing fail event is nsfw-labelled.
        // The lesson itself is sfw, yet a general caller must see
        // nothing — not even a count of 1.
        let v = lineage_call(&mut srv, serde_json::json!({"signature": SIG_B}));
        assert_eq!(
            v["count"], 0,
            "general caller learned a restricted edge exists"
        );
        assert!(v["lessons"].as_array().unwrap().is_empty());
        // A cleared caller walks the same edge.
        let v = lineage_call(
            &mut srv,
            serde_json::json!({"signature": SIG_B, "clearance": "all"}),
        );
        assert_eq!(v["count"], 1);
        assert_eq!(v["lessons"][0]["task"], "R-102");
        // Q2: R-104's only joining outcome is nsfw. General count
        // stays 1 (R-101 only); the cleared count is 2.
        let v = lineage_call(&mut srv, serde_json::json!({"skill": "tiger-style-rust"}));
        assert_eq!(v["count"], 1);
        let v = lineage_call(
            &mut srv,
            serde_json::json!({"skill": "tiger-style-rust", "clearance": "all"}),
        );
        assert_eq!(v["count"], 2);
        let tasks: Vec<&str> = v["lessons"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["task"].as_str().unwrap())
            .collect();
        assert_eq!(tasks, vec!["R-101", "R-104"]);
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn lineage_rebuild_identical_answers_and_edges() {
        let fx = lineage_fixture();
        let mut srv = server(&fx);
        let edges_before = srv.index.lineage.clone();
        let q1 = lineage_call(&mut srv, serde_json::json!({"signature": SIG_A}));
        let q2 = lineage_call(
            &mut srv,
            serde_json::json!({"skill": "tiger-style-rust", "clearance": "all"}),
        );
        srv.rebuild().unwrap();
        assert_eq!(
            srv.index.lineage, edges_before,
            "edge sets must rebuild identically"
        );
        let q1_after = lineage_call(&mut srv, serde_json::json!({"signature": SIG_A}));
        let q2_after = lineage_call(
            &mut srv,
            serde_json::json!({"skill": "tiger-style-rust", "clearance": "all"}),
        );
        assert_eq!(q1, q1_after);
        assert_eq!(q2, q2_after);
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn lineage_sees_a_task_recorded_through_the_write_gate() {
        // End-to-end: an outcome recorded through outcome_record
        // with the new field joins after a rebuild — and a malformed
        // task is refused at the same gate, appending nothing.
        let fx = lineage_fixture();
        let mut srv = server(&fx);
        let bad = serde_json::json!({
            "outcome_id": "o-bad", "server": "phlow", "asked": "fixture",
            "result": "failed", "verification": "tool_checked",
            "skills": ["tiger-style-rust"], "task": "not-a-task",
            "origin_lane": "general", "content_label": "sfw",
            "evidence": "fixture gate log"
        });
        let resp = call(&mut srv, "outcome_record", bad);
        assert!(is_error(&resp), "malformed task must refuse");
        let good = serde_json::json!({
            "outcome_id": "o-late", "server": "phlow", "asked": "fixture",
            "result": "failed", "verification": "tool_checked",
            "skills": ["tiger-style-rust"], "task": "R-103",
            "origin_lane": "general", "content_label": "sfw",
            "evidence": "fixture gate log"
        });
        let resp = call(&mut srv, "outcome_record", good);
        assert!(!is_error(&resp), "{}", result_text(&resp));
        assert_eq!(resp["result"]["structuredContent"]["task"], "R-103");
        srv.rebuild().unwrap();
        let v = lineage_call(&mut srv, serde_json::json!({"skill": "tiger-style-rust"}));
        assert_eq!(v["count"], 2, "R-101 + the newly joined R-103");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn lineage_requires_exactly_one_question() {
        let fx = lineage_fixture();
        let mut srv = server(&fx);
        let resp = call(&mut srv, "lessons_lineage", serde_json::json!({}));
        assert!(is_error(&resp));
        let resp = call(
            &mut srv,
            "lessons_lineage",
            serde_json::json!({"signature": SIG_A, "skill": "tiger-style-rust"}),
        );
        assert!(is_error(&resp));
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn tracker_state_counts_and_overclaim() {
        let fx = fixture();
        let mut srv = server(&fx);
        let resp = call(
            &mut srv,
            "tracker_state",
            serde_json::json!({"repo": "repo_a"}),
        );
        assert!(!is_error(&resp));
        let v = &resp["result"]["structuredContent"];
        assert_eq!(v["generation"], 3);
        assert_eq!(v["done"], 2);
        assert_eq!(v["total"], 4);
        assert_eq!(
            v["overclaims"].as_array().unwrap().len(),
            1,
            "ghost citation is an overclaim"
        );
        let resp = call(&mut srv, "tracker_rollup", serde_json::json!({}));
        assert_eq!(
            resp["result"]["structuredContent"]["repos"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        let _ = fs::remove_dir_all(&fx.base);
    }

    fn server_over(base: &Path, roots: Vec<PathBuf>) -> McpServer {
        let policy_path = base.join("appa.toml");
        fs::write(&policy_path, policy_text()).unwrap();
        McpServer::new(ServerConfig {
            profile: Profile::Full,
            index_dir: None,
            board_path: None,
            ideas_path: None,
            leases_path: None,
            policy_path: Some(policy_path),
            outcomes_path: Some(base.join("outcomes.jsonl")),
            edit_records_path: None,
            seats_path: None,
            facts_path: None,
            roots,
            signet: None,
        })
        .unwrap()
    }

    #[test]
    fn index_merged_lessons_most_restrictive_and_archive_superseded() {
        // Write-path audit F-1 at the index: a legacy mixed-label
        // lessons.md (hand-built — promote now refuses to create
        // one) is labelled by its most restrictive segment, and the
        // archive originals of its segments are marked superseded:
        // they leave lesson derivation and default search, so each
        // record serves exactly once.
        let base = tmp_root("f1index");
        let repo = base.join("repo_x");
        let mem = repo.join(".ai").join("memory");
        fs::create_dir_all(mem.join("archive")).unwrap();
        fs::write(repo.join(".ai").join("lane"), "lane: restricted\n").unwrap();
        let sfw_seg = "---\norigin_lane: restricted\ncontent_label: sfw\nevidence: reviewed\n---\n# Clean lesson\n\nquixotic sprocket calibration note";
        let nsfw_seg = "---\norigin_lane: restricted\ncontent_label: nsfw\nevidence: owner review\n---\n# Adult lesson\n\nadult pacing note";
        fs::write(
            mem.join("lessons.md"),
            format!("{sfw_seg}\n\n---\n\n{nsfw_seg}"),
        )
        .unwrap();
        fs::write(
            mem.join("archive")
                .join("1700000000-worker-attempt-fix-r-201.md"),
            sfw_seg,
        )
        .unwrap();
        fs::write(
            mem.join("archive").join("1700000001-worker-adult.md"),
            nsfw_seg,
        )
        .unwrap();
        let srv = server_over(&base, vec![repo.clone()]);

        // The container takes the most restrictive segment's label.
        let lessons_entry = srv
            .index
            .entries
            .iter()
            .find(|e| e.rel == ".ai/memory/lessons.md")
            .unwrap();
        assert_eq!(lessons_entry.label.content_label, ContentLabel::Nsfw);
        // Both archive copies are marked superseded by the container.
        for e in srv.index.entries.iter().filter(|e| e.state == "archive") {
            assert_eq!(
                e.superseded_by.as_deref(),
                Some(lessons_entry.id.as_str()),
                "archive entry {} must be superseded",
                e.id
            );
        }
        // Lesson derivation serves the record once (the container),
        // never the superseded attempt-fix copy.
        let repo_lessons: Vec<_> = srv
            .index
            .lessons
            .iter()
            .filter(|l| l.repo == lessons_entry.repo)
            .collect();
        assert_eq!(repo_lessons.len(), 1);
        assert_eq!(repo_lessons[0].source, ".ai/memory/lessons.md");

        // Default search (restricted clearance, so labels do not
        // filter): the sfw segment's text answers from the container
        // only; the archive copy answers only an explicit state
        // query.
        let mut srv = srv;
        let resp = call(
            &mut srv,
            "memory_search",
            serde_json::json!({"query": "quixotic", "clearance": "all"}),
        );
        let results = resp["result"]["structuredContent"]["results"]
            .as_array()
            .unwrap();
        assert_eq!(results.len(), 1, "{:?}", results);
        assert_eq!(results[0]["rel"], ".ai/memory/lessons.md");
        let resp = call(
            &mut srv,
            "memory_search",
            serde_json::json!({"query": "quixotic", "clearance": "all", "state": "archive"}),
        );
        let results = resp["result"]["structuredContent"]["results"]
            .as_array()
            .unwrap();
        assert_eq!(results.len(), 1, "{:?}", results);
        assert!(results[0]["rel"].as_str().unwrap().contains("archive"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn roadmap_state_omits_recent_lessons_without_clearance() {
        // Write-path audit F-3: roadmap_state / roadmap_rollup used
        // to embed recent_lessons read straight from disk with NO
        // clearance. Post-cure the field is omitted entirely for a
        // caller who cannot see the lessons file's label, and served
        // to a cleared caller.
        let base = tmp_root("f3roadmap");
        let repo = base.join("repo_y");
        let mem = repo.join(".ai").join("memory");
        fs::create_dir_all(&mem).unwrap();
        fs::write(repo.join(".ai").join("lane"), "lane: restricted\n").unwrap();
        crate::roadmap::bloch_init(&repo, Some(crate::roadmap::RepoKind::App)).unwrap();
        fs::write(
            mem.join("lessons.md"),
            "---\norigin_lane: restricted\ncontent_label: nsfw\nevidence: owner review\n---\n# Lessons\n\n- classified pacing lesson: hold the beat.\n",
        )
        .unwrap();
        let mut srv = server_over(&base, vec![repo.clone()]);

        let resp = call(
            &mut srv,
            "roadmap_state",
            serde_json::json!({"repo": "repo_y"}),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let v = &resp["result"]["structuredContent"];
        assert!(
            v.get("recent_lessons").is_none(),
            "field must be omitted, got: {}",
            v
        );
        assert!(
            !result_text(&resp).contains("classified pacing lesson"),
            "lesson text must not leak in any field"
        );
        let resp = call(
            &mut srv,
            "roadmap_state",
            serde_json::json!({"repo": "repo_y", "clearance": "all"}),
        );
        let v = &resp["result"]["structuredContent"];
        let lessons = v["recent_lessons"].as_array().unwrap();
        assert!(
            lessons
                .iter()
                .any(|l| l.as_str().unwrap().contains("classified pacing lesson")),
            "{:?}",
            lessons
        );
        // The rollup follows the same discipline.
        let resp = call(&mut srv, "roadmap_rollup", serde_json::json!({}));
        let repos = resp["result"]["structuredContent"]["repos"]
            .as_array()
            .unwrap();
        assert_eq!(repos.len(), 1);
        assert!(repos[0].get("recent_lessons").is_none());
        let resp = call(
            &mut srv,
            "roadmap_rollup",
            serde_json::json!({"clearance": "all"}),
        );
        let repos = resp["result"]["structuredContent"]["repos"]
            .as_array()
            .unwrap();
        assert!(repos[0]["recent_lessons"].is_array());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn roadmap_state_and_rollup() {
        let fx = fixture();
        let mut srv = server(&fx);
        let resp = call(
            &mut srv,
            "roadmap_state",
            serde_json::json!({"repo": "repo_a"}),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let v = &resp["result"]["structuredContent"];
        assert_eq!(v["kind"], "app");
        assert!(v["total"].as_u64().unwrap() > 10);
        assert!(v["next_open"]["id"].as_str().unwrap().starts_with("R-"));
        let resp = call(&mut srv, "roadmap_rollup", serde_json::json!({}));
        let repos = resp["result"]["structuredContent"]["repos"]
            .as_array()
            .unwrap();
        assert_eq!(repos.len(), 1, "only repo_a has a roadmap");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn idea_lookup_by_alias_and_register() {
        let fx = fixture();
        let mut srv = server(&fx);
        let resp = call(
            &mut srv,
            "idea_lookup",
            serde_json::json!({"query": "bloch-mcp"}),
        );
        let v = &resp["result"]["structuredContent"];
        assert_eq!(v["found"], true);
        assert_eq!(v["idea"]["id"], "IDEA-0001");
        let resp = call(
            &mut srv,
            "idea_register",
            serde_json::json!({"statement": "Fresh idea", "home": "bloch", "aliases": ["fresh"], "registrar": "pax"}),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        assert_eq!(resp["result"]["structuredContent"]["id"], "IDEA-0003");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn propose_then_promote_happy_path() {
        let fx = fixture();
        let mut srv = server(&fx);
        let resp = call(
            &mut srv,
            "memory_propose",
            serde_json::json!({
                "repo": "repo_a", "agent": "worker-1", "topic": "gate-finding",
                "content": "the sprocket gate passed at generation 3",
                "generation": 3
            }),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let fname = resp["result"]["structuredContent"]["file"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(fx
            .repo_a
            .join(".ai")
            .join("memory")
            .join("inbox")
            .join(&fname)
            .exists());
        let resp = call(
            &mut srv,
            "memory_promote",
            serde_json::json!({
                "repo": "repo_a", "file": fname, "to": "patterns.md",
                "promoter": "pax", "evidence": "evidence/gate-run.txt"
            }),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let patterns =
            fs::read_to_string(fx.repo_a.join(".ai").join("memory").join("patterns.md")).unwrap();
        assert!(patterns.contains("sprocket gate passed"));
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn promote_hash_binding_attestation_and_tamper_refusals() {
        let fx = fixture();
        let mut srv = server(&fx);
        let resp = call(
            &mut srv,
            "memory_propose",
            serde_json::json!({
                "repo": "repo_a", "agent": "worker-1", "topic": "hash-binding",
                "content": "hash bound finding", "generation": 3
            }),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let sc = &resp["result"]["structuredContent"];
        let fname = sc["file"].as_str().unwrap().to_string();
        let proposed_hash = sc["content_sha256"].as_str().unwrap().to_string();
        assert_eq!(proposed_hash.len(), 64, "{}", sc);
        let inbox_path = fx
            .repo_a
            .join(".ai")
            .join("memory")
            .join("inbox")
            .join(&fname);
        let patterns_path = fx.repo_a.join(".ai").join("memory").join("patterns.md");

        // Adversarial (a): the candidate's bytes change between
        // propose and promote. Refused by name, both hashes in the
        // refusal, nothing promoted, candidate left in place.
        let original = fs::read_to_string(&inbox_path).unwrap();
        let tampered = format!("{original}\nsneaky extra line");
        fs::write(&inbox_path, &tampered).unwrap();
        let actual_hash =
            crate::content_sha256(crate::strip_proposal_hash_marker(&tampered).as_bytes());
        let resp = call(
            &mut srv,
            "memory_promote",
            serde_json::json!({
                "repo": "repo_a", "file": fname, "to": "patterns.md",
                "promoter": "pax", "evidence": "evidence/gate-run.txt"
            }),
        );
        assert!(is_error(&resp), "{}", result_text(&resp));
        let text = result_text(&resp);
        assert!(text.contains("proposal_hash_mismatch"), "{text}");
        assert!(text.contains(&proposed_hash), "{text}");
        assert!(text.contains(&actual_hash), "{text}");
        assert!(inbox_path.exists());
        let patterns = fs::read_to_string(&patterns_path).unwrap_or_default();
        assert!(!patterns.contains("sneaky extra line"), "{patterns}");

        // The untampered bytes promote, and the promotion carries
        // its attestation in the result and in the target file.
        fs::write(&inbox_path, &original).unwrap();
        let resp = call(
            &mut srv,
            "memory_promote",
            serde_json::json!({
                "repo": "repo_a", "file": fname, "to": "patterns.md",
                "promoter": "pax", "evidence": "evidence/gate-run.txt"
            }),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let att = &resp["result"]["structuredContent"]["attestation"];
        assert_eq!(att["sha256"].as_str().unwrap(), proposed_hash);
        assert_eq!(att["proposed_sha256"].as_str().unwrap(), proposed_hash);
        assert_eq!(att["hash_verified"], serde_json::json!(true));
        assert_eq!(att["promoter"].as_str().unwrap(), "pax");
        let patterns = fs::read_to_string(&patterns_path).unwrap();
        assert!(patterns.contains("hash bound finding"), "{patterns}");
        assert!(patterns.contains("bloch:promote-attestation"), "{patterns}");
        assert!(
            patterns.contains(&format!("sha256:{proposed_hash}")),
            "{patterns}"
        );

        // Adversarial (b): a fully labelled candidate that was
        // never hash-bound at propose time is refused by name.
        let inbox = fx.repo_a.join(".ai").join("memory").join("inbox");
        fs::write(
            inbox.join("1700000003-worker-1-unbound.md"),
            "---\norigin_lane: general\ncontent_label: sfw\nevidence: unit test\n---\n<!-- bloch:proposer worker-1 -->\nunbound finding",
        )
        .unwrap();
        let resp = call(
            &mut srv,
            "memory_promote",
            serde_json::json!({
                "repo": "repo_a", "file": "1700000003-worker-1-unbound.md", "to": "patterns.md",
                "promoter": "owner", "evidence": "evidence/gate-run.txt"
            }),
        );
        assert!(is_error(&resp), "{}", result_text(&resp));
        assert!(
            result_text(&resp).contains("proposal_hash_missing"),
            "{}",
            result_text(&resp)
        );
        assert!(inbox.join("1700000003-worker-1-unbound.md").exists());
        let _ = fs::remove_dir_all(&fx.base);
    }

    /// Signet test rig: a CA, the daemon's holder key, and a real
    /// signetd serving on a fixture-local socket — the production
    /// path (`signetd::serve` + `signetd::call`, wall clock).
    struct SignetRig {
        ca: signet_cert::CaKeypair,
        holder: signet_cert::HolderKey,
        socket: PathBuf,
    }

    fn signet_rig(fx: &Fixture) -> SignetRig {
        let ca = signet_cert::CaKeypair::generate();
        let holder = signet_cert::HolderKey::generate();
        let daemon_holder = signet_cert::HolderKey::from_secret_bytes(&holder.secret_bytes());
        let socket = fx.base.join("signetd.sock");
        let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        let mut daemon = signetd::Daemon::new(
            ca.public(),
            daemon_holder,
            signet_kem::RecipientKeypair::generate(),
            None,
        );
        std::thread::spawn(move || {
            let _ = signetd::serve(&listener, &mut daemon);
        });
        SignetRig { ca, holder, socket }
    }

    fn signet_server(fx: &Fixture, rig: &SignetRig, tap: Option<String>) -> McpServer {
        let policy_path = fx.base.join("appa.toml");
        fs::write(&policy_path, policy_text()).unwrap();
        let config = crate::signet::SignetConfig::from_parts(
            &signet_format::hex_encode(rig.ca.public().as_bytes()),
            rig.socket.clone(),
            tap,
        )
        .unwrap();
        McpServer::new(ServerConfig {
            profile: Profile::Full,
            index_dir: None,
            board_path: None,
            ideas_path: Some(fx.ideas.clone()),
            leases_path: None,
            policy_path: Some(policy_path),
            outcomes_path: Some(fx.base.join("outcomes.jsonl")),
            edit_records_path: None,
            seats_path: None,
            facts_path: None,
            roots: vec![fx.repo_a.clone(), fx.repo_b.clone()],
            signet: Some(config),
        })
        .unwrap()
    }

    fn issue_promoter_cert(
        rig: &SignetRig,
        principal: &str,
        not_before: u64,
        not_after: u64,
    ) -> String {
        let bytes = signet_cert::Cert::issue(
            &rig.ca,
            &signet_cert::CertRequest {
                principal: principal.to_string(),
                holder: rig.holder.verifying_key(),
                not_before,
                not_after,
                act_classes: vec!["promote".to_string()],
            },
        )
        .unwrap();
        signet_format::hex_encode(&bytes)
    }

    fn propose_for_signet(srv: &mut McpServer) -> String {
        let resp = call(
            srv,
            "memory_propose",
            serde_json::json!({
                "repo": "repo_a", "agent": "worker-1", "topic": "signet-gate",
                "content": "signet attested finding", "generation": 3
            }),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        resp["result"]["structuredContent"]["file"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn promote_call(
        srv: &mut McpServer,
        fname: &str,
        extra: serde_json::Value,
    ) -> serde_json::Value {
        let mut args = serde_json::json!({
            "repo": "repo_a", "file": fname, "to": "patterns.md",
            "promoter": "pax", "evidence": "evidence/gate-run.txt"
        });
        for (k, v) in extra.as_object().unwrap() {
            args[k] = v.clone();
        }
        call(srv, "memory_promote", args)
    }

    #[test]
    fn signet_promote_lands_with_principal_attestation() {
        let fx = fixture();
        let rig = signet_rig(&fx);
        let mut srv = signet_server(&fx, &rig, None);
        let fname = propose_for_signet(&mut srv);
        let inbox_path = fx
            .repo_a
            .join(".ai")
            .join("memory")
            .join("inbox")
            .join(&fname);
        let candidate = fs::read_to_string(&inbox_path).unwrap();
        let stripped = crate::strip_proposal_hash_marker(&candidate);
        let now = u64::try_from(now_epoch()).unwrap();
        let cert_hex = issue_promoter_cert(&rig, "bloch-promoter", now - 60, now + 3600);
        let resp = promote_call(
            &mut srv,
            &fname,
            serde_json::json!({"principal_cert": cert_hex}),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let att = &resp["result"]["structuredContent"]["attestation"];
        // The cert principal is the promoter of record; the legacy
        // git-identity / OS-user binding is replaced, not kept.
        assert_eq!(att["principal"].as_str().unwrap(), "bloch-promoter");
        assert_eq!(
            att["cert_key_id"].as_str().unwrap(),
            signet_format::hex_encode(&rig.holder.key_id())
        );
        assert!(att.get("git_identity").is_none(), "{att}");
        assert!(att.get("os_user").is_none(), "{att}");
        assert_eq!(att["hash_verified"], serde_json::json!(true));
        let att_hex = att["signet_attestation"].as_str().unwrap().to_string();
        let att_bytes = crate::signet::hex_decode_any(&att_hex).unwrap();
        assert_eq!(
            att["attestation_sha256"].as_str().unwrap(),
            crate::content_sha256(&att_bytes)
        );
        // The embedded attestation verifies offline against the
        // exact promoted bytes and this promotion's context.
        let cert = signet_cert::Cert::parse_and_verify(
            &crate::signet::hex_decode_any(&cert_hex).unwrap(),
            &rig.ca.public(),
        )
        .unwrap();
        let verified = signet_attest::Attestation::verify(
            &att_bytes,
            &cert,
            stripped.as_bytes(),
            &format!("bloch-promote:repo_a:{fname}"),
            u64::try_from(now_epoch()).unwrap(),
        );
        assert!(verified.is_ok(), "{verified:?}");
        let patterns =
            fs::read_to_string(fx.repo_a.join(".ai").join("memory").join("patterns.md")).unwrap();
        assert!(patterns.contains("signet attested finding"), "{patterns}");
        assert!(patterns.contains("principal:bloch-promoter"), "{patterns}");
        assert!(
            patterns.contains(&format!("signet_attestation:{att_hex}")),
            "{patterns}"
        );
        assert!(!inbox_path.exists());
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn signet_promote_refusals_leave_everything_untouched() {
        let fx = fixture();
        let rig = signet_rig(&fx);
        let mut srv = signet_server(&fx, &rig, None);
        let fname = propose_for_signet(&mut srv);
        let inbox_path = fx
            .repo_a
            .join(".ai")
            .join("memory")
            .join("inbox")
            .join(&fname);
        let patterns_path = fx.repo_a.join(".ai").join("memory").join("patterns.md");
        let now = u64::try_from(now_epoch()).unwrap();

        // (a) No certificate under a configured CA pin.
        let resp = promote_call(&mut srv, &fname, serde_json::json!({}));
        assert!(is_error(&resp), "{}", result_text(&resp));
        assert!(
            result_text(&resp).contains("principal_cert_missing"),
            "{}",
            result_text(&resp)
        );
        assert!(inbox_path.exists());
        assert!(!patterns_path.exists());

        // (b) Expired certificate — refused by name.
        let expired = issue_promoter_cert(&rig, "bloch-promoter", now - 7200, now - 3600);
        let resp = promote_call(
            &mut srv,
            &fname,
            serde_json::json!({"principal_cert": expired}),
        );
        assert!(is_error(&resp), "{}", result_text(&resp));
        assert!(
            result_text(&resp).contains("cert_expired"),
            "{}",
            result_text(&resp)
        );
        assert!(inbox_path.exists());
        assert!(!patterns_path.exists());

        // (c) Foreign-principal certificate — refused by name.
        let foreign = issue_promoter_cert(&rig, "phlow-dispatcher", now - 60, now + 3600);
        let resp = promote_call(
            &mut srv,
            &fname,
            serde_json::json!({"principal_cert": foreign}),
        );
        assert!(is_error(&resp), "{}", result_text(&resp));
        assert!(
            result_text(&resp).contains("cert_wrong_principal"),
            "{}",
            result_text(&resp)
        );
        assert!(inbox_path.exists());
        assert!(!patterns_path.exists());

        // (d) The same candidate still promotes under a valid
        // certificate: the refusals above were non-destructive.
        let valid = issue_promoter_cert(&rig, "bloch-promoter", now - 60, now + 3600);
        let resp = promote_call(
            &mut srv,
            &fname,
            serde_json::json!({"principal_cert": valid}),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let patterns = fs::read_to_string(&patterns_path).unwrap();
        assert!(patterns.contains("signet attested finding"), "{patterns}");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn signet_promote_owner_tap_not_required_same_lane() {
        // Owner ruling 2026-12-02: the per-act Owner tap is
        // required ONLY for cross-lane and reclassification
        // promotions. This promotion is same-lane (a general-origin
        // candidate promoted into the general repo that holds it):
        // with a tap code configured it lands on certificate +
        // decide() alone, no tap presented. (The pre-ruling
        // all-or-nothing switch refused this exact call with
        // owner_tap_required; the refusal-side scope controls are
        // the two tests below and the signet unit gates.)
        let fx = fixture();
        let rig = signet_rig(&fx);
        let mut srv = signet_server(&fx, &rig, Some("tap-test-7".to_string()));
        let fname = propose_for_signet(&mut srv);
        let now = u64::try_from(now_epoch()).unwrap();
        let cert = issue_promoter_cert(&rig, "bloch-promoter", now - 60, now + 3600);

        let resp = promote_call(
            &mut srv,
            &fname,
            serde_json::json!({"principal_cert": cert}),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let patterns =
            fs::read_to_string(fx.repo_a.join(".ai").join("memory").join("patterns.md")).unwrap();
        assert!(patterns.contains("signet attested finding"), "{patterns}");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn signet_promote_owner_tap_required_cross_lane() {
        // Positive control on identical bytes: one candidate is
        // proposed (general origin) and its exact bytes are placed
        // in both repos' inboxes. Into the general repo the same
        // bytes are a same-lane promotion (previous test: lands
        // with no tap); into the restricted repo they cross the
        // lane wall, so the tap binds: absent refuses
        // owner_tap_required, wrong refuses owner_tap_invalid,
        // the configured tap lands — refusals first, each leaving
        // the candidate in the inbox and no target file created.
        let fx = fixture();
        let rig = signet_rig(&fx);
        let mut srv = signet_server(&fx, &rig, Some("tap-test-7".to_string()));
        let fname = propose_for_signet(&mut srv);
        let bytes = fs::read(
            fx.repo_a
                .join(".ai")
                .join("memory")
                .join("inbox")
                .join(&fname),
        )
        .unwrap();
        let inbox_b_path = fx
            .repo_b
            .join(".ai")
            .join("memory")
            .join("inbox")
            .join(&fname);
        fs::write(&inbox_b_path, &bytes).unwrap();
        fs::create_dir_all(fx.repo_b.join("evidence")).unwrap();
        fs::write(
            fx.repo_b.join("evidence").join("gate-run.txt"),
            "gate evidence",
        )
        .unwrap();
        let patterns_b = fx.repo_b.join(".ai").join("memory").join("patterns.md");
        let now = u64::try_from(now_epoch()).unwrap();
        let cert = issue_promoter_cert(&rig, "bloch-promoter", now - 60, now + 3600);
        let promote_b = |srv: &mut McpServer, extra: serde_json::Value| {
            let mut args = serde_json::json!({
                "repo": "repo_b", "file": fname, "to": "patterns.md",
                "promoter": "pax", "evidence": "evidence/gate-run.txt"
            });
            for (k, v) in extra.as_object().unwrap() {
                args[k] = v.clone();
            }
            call(srv, "memory_promote", args)
        };

        let resp = promote_b(&mut srv, serde_json::json!({"principal_cert": cert}));
        assert!(is_error(&resp), "{}", result_text(&resp));
        assert!(
            result_text(&resp).contains("owner_tap_required"),
            "{}",
            result_text(&resp)
        );
        assert!(inbox_b_path.exists());
        assert!(!patterns_b.exists());

        let resp = promote_b(
            &mut srv,
            serde_json::json!({"principal_cert": cert, "owner_tap": "tap-wrong"}),
        );
        assert!(is_error(&resp), "{}", result_text(&resp));
        assert!(
            result_text(&resp).contains("owner_tap_invalid"),
            "{}",
            result_text(&resp)
        );
        assert!(inbox_b_path.exists());
        assert!(!patterns_b.exists());

        let resp = promote_b(
            &mut srv,
            serde_json::json!({"principal_cert": cert, "owner_tap": "tap-test-7"}),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let patterns = fs::read_to_string(&patterns_b).unwrap();
        assert!(patterns.contains("signet attested finding"), "{patterns}");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn signet_promote_owner_tap_required_reclassification() {
        // A reclassification promotion is tap-scoped on its own,
        // even same-lane: this candidate is restricted-origin nsfw
        // promoted inside the restricted repo with
        // reclassify_to=sfw — the canonical gated act. No tap
        // refuses owner_tap_required, a wrong tap refuses
        // owner_tap_invalid, the configured tap lands it under its
        // new label. (The reclassification branch rewrites and
        // re-stamps the candidate before the signet arm runs — the
        // pre-existing gate order — so each attempt re-declares
        // the reclassification on the current bytes; the refusals
        // land nothing in the target file.)
        let fx = fixture();
        let rig = signet_rig(&fx);
        let mut srv = signet_server(&fx, &rig, Some("tap-test-7".to_string()));
        fs::create_dir_all(fx.repo_b.join("evidence")).unwrap();
        fs::write(
            fx.repo_b.join("evidence").join("gate-run.txt"),
            "gate evidence",
        )
        .unwrap();
        let fname = "1700000009-worker-1-reclass.md";
        let candidate = crate::stamp_proposal_hash(
            "---\norigin_lane: restricted\ncontent_label: nsfw\nevidence: unit test fixture\n---\n<!-- bloch:proposer worker-1 -->\nnsfw finding awaiting reclassification",
        );
        let inbox_path = fx
            .repo_b
            .join(".ai")
            .join("memory")
            .join("inbox")
            .join(fname);
        fs::write(&inbox_path, candidate).unwrap();
        let lessons_b = fx.repo_b.join(".ai").join("memory").join("lessons.md");
        let now = u64::try_from(now_epoch()).unwrap();
        let cert = issue_promoter_cert(&rig, "bloch-promoter", now - 60, now + 3600);
        let promote_reclass = |srv: &mut McpServer, extra: serde_json::Value| {
            let mut args = serde_json::json!({
                "repo": "repo_b", "file": fname, "to": "lessons.md",
                "promoter": "pax", "evidence": "evidence/gate-run.txt",
                "reclassify_to": "sfw", "reclassify_evidence": "evidence/gate-run.txt"
            });
            for (k, v) in extra.as_object().unwrap() {
                args[k] = v.clone();
            }
            call(srv, "memory_promote", args)
        };

        let resp = promote_reclass(&mut srv, serde_json::json!({"principal_cert": cert}));
        assert!(is_error(&resp), "{}", result_text(&resp));
        assert!(
            result_text(&resp).contains("owner_tap_required"),
            "{}",
            result_text(&resp)
        );
        assert!(inbox_path.exists());
        assert!(!fs::read_to_string(&lessons_b)
            .unwrap()
            .contains("nsfw finding awaiting reclassification"));

        let resp = promote_reclass(
            &mut srv,
            serde_json::json!({"principal_cert": cert, "owner_tap": "tap-wrong"}),
        );
        assert!(is_error(&resp), "{}", result_text(&resp));
        assert!(
            result_text(&resp).contains("owner_tap_invalid"),
            "{}",
            result_text(&resp)
        );
        assert!(inbox_path.exists());
        assert!(!fs::read_to_string(&lessons_b)
            .unwrap()
            .contains("nsfw finding awaiting reclassification"));

        let resp = promote_reclass(
            &mut srv,
            serde_json::json!({"principal_cert": cert, "owner_tap": "tap-test-7"}),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let lessons = fs::read_to_string(&lessons_b).unwrap();
        assert!(
            lessons.contains("nsfw finding awaiting reclassification"),
            "{lessons}"
        );
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn lessons_search_sfw_restricted_lesson_visible_to_general() {
        let fx = fixture();
        let mut srv = server(&fx);
        // Default clearance is general-only; an SFW lesson of restricted
        // origin transfers by content label (§9.1).
        let resp = call(
            &mut srv,
            "lessons_search",
            serde_json::json!({"query": "cargo generics"}),
        );
        assert!(!is_error(&resp));
        let v = &resp["result"]["structuredContent"];
        let matches = v["matches"].as_array().unwrap();
        assert_eq!(matches.len(), 1, "{}", v);
        assert_eq!(matches[0]["origin_lane"], "restricted");
        assert_eq!(matches[0]["content_label"], "sfw");
        // §10.4 fields ride along; a record without explicit lines
        // defaults to repo_task with the task ID as subject.
        assert_eq!(matches[0]["scope"], "repo_task");
        assert_eq!(matches[0]["subject"], "R-201");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn lessons_search_reaches_past_the_former_entry_text_cap() {
        // Positive control for the ENTRY_TEXT_MAX raise (Owner ruling
        // 2026-11-28). The fixture lessons.md carries one sentinel
        // lesson whose only occurrence sits past the former 64,000-char
        // cap: at the old cap the index held only the truncated head,
        // so this search came back empty. Lane E's migration found
        // the real case — torogao's lessons.md is ~148k chars and its
        // tail lessons were present in the file but unsearchable.
        let base = tmp_root("biglessons");
        let repo = base.join("repo_big");
        let mem = repo.join(".ai").join("memory");
        fs::create_dir_all(mem.join("inbox")).unwrap();
        let mut body = String::from(
            "---
origin_lane: general
content_label: sfw
evidence: cap control fixture
---
# Lessons

",
        );
        let filler = "filler lesson line: the quick brown fox jumps over the lazy dog.
";
        while body.chars().count() < 70_000 {
            body.push_str(filler);
        }
        body.push_str(
            "
- cap sentinel lesson: the zqxjkvb sentinel marks the tail.
",
        );
        fs::write(mem.join("lessons.md"), &body).unwrap();
        let mut srv = McpServer::new(ServerConfig {
            profile: Profile::Full,
            index_dir: None,
            board_path: None,
            ideas_path: None,
            leases_path: None,
            policy_path: None,
            outcomes_path: Some(base.join("outcomes.jsonl")),
            edit_records_path: None,
            seats_path: None,
            facts_path: None,
            roots: vec![repo],
            signet: None,
        })
        .unwrap();
        // The index now holds the file whole, past the former cap.
        let entry = srv
            .index
            .entries
            .iter()
            .find(|e| e.rel == ".ai/memory/lessons.md")
            .expect("lessons.md indexed");
        assert!(
            entry.text.chars().count() > 64_000,
            "index truncated at {} chars",
            entry.text.chars().count()
        );
        // And the tail lesson is findable through the tool surface.
        let resp = call(
            &mut srv,
            "lessons_search",
            serde_json::json!({"query": "zqxjkvb"}),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let v = &resp["result"]["structuredContent"];
        let matches = v["matches"].as_array().unwrap();
        assert_eq!(matches.len(), 1, "{}", v);
        assert!(matches[0]["snippet"].as_str().unwrap().contains("zqxjkvb"));
        let _ = fs::remove_dir_all(&base);
    }

    // --- adversarial ------------------------------------------------------

    #[test]
    fn nsfw_lesson_never_leaks_to_general_clearance() {
        let fx = fixture();
        let mut srv = server(&fx);
        let resp = call(
            &mut srv,
            "lessons_search",
            serde_json::json!({"query": "adult scene pacing"}),
        );
        let v = &resp["result"]["structuredContent"];
        assert!(
            v["matches"].as_array().unwrap().is_empty(),
            "nsfw lesson leaked: {}",
            v
        );
        // memory_search is walled the same way.
        let resp = call(
            &mut srv,
            "memory_search",
            serde_json::json!({"query": "adult scene pacing"}),
        );
        let v = &resp["result"]["structuredContent"];
        assert!(v["results"].as_array().unwrap().is_empty());
        // memory_get on the nsfw entry id is refused, not filtered silently.
        let resp = call(
            &mut srv,
            "memory_get",
            serde_json::json!({"id": "repo_b:.ai/memory/lessons.md"}),
        );
        assert!(is_error(&resp));
        assert!(
            result_text(&resp).contains("lane_forbidden"),
            "{}",
            result_text(&resp)
        );
        // A restricted-cleared caller CAN see it.
        let resp = call(
            &mut srv,
            "lessons_search",
            serde_json::json!({"query": "adult scene pacing", "clearance": "restricted"}),
        );
        let v = &resp["result"]["structuredContent"];
        assert_eq!(v["matches"].as_array().unwrap().len(), 1);
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn unlabelled_restricted_lesson_defaults_nsfw() {
        let fx = fixture();
        let mut srv = server(&fx);
        let resp = call(
            &mut srv,
            "lessons_search",
            serde_json::json!({"query": "wombats"}),
        );
        let v = &resp["result"]["structuredContent"];
        assert!(
            v["matches"].as_array().unwrap().is_empty(),
            "unlabelled restricted lesson must default to nsfw and be walled: {}",
            v
        );
        let resp = call(
            &mut srv,
            "lessons_search",
            serde_json::json!({"query": "wombats", "clearance": "restricted"}),
        );
        let v = &resp["result"]["structuredContent"];
        assert_eq!(v["matches"].as_array().unwrap().len(), 1);
        assert_eq!(v["matches"][0]["content_label"], "nsfw");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn legacy_lane_names_still_work_on_read() {
        // Back-compat (pre-0.3 records and callers): the legacy estate
        // lane names keep working everywhere they are READ — the
        // per-call clearance argument and policy-as-data — while
        // everything the server emits is generic (asserted by the
        // canonical tests above).
        let fx = fixture();
        let mut srv = server(&fx);
        let resp = call(
            &mut srv,
            "lessons_search",
            serde_json::json!({"query": "adult scene pacing", "clearance": "ntranch"}),
        );
        let v = &resp["result"]["structuredContent"];
        assert_eq!(v["matches"].as_array().unwrap().len(), 1);
        assert_eq!(v["matches"][0]["origin_lane"], "restricted");
        let _ = fs::remove_dir_all(&fx.base);

        let policy =
            parse_policy("repo x lane qompassai\nrepo y lane ntranch\nclearance bob ntranch\n");
        assert_eq!(policy.repo_lanes["x"], Lane::General);
        assert_eq!(policy.repo_lanes["y"], Lane::Restricted);
        assert_eq!(policy.clearances["bob"], Clearance::All);
    }

    #[test]
    fn propose_stale_generation_and_leaseless_and_expired() {
        let fx = fixture();
        let mut srv = server(&fx);
        let base_args = serde_json::json!({
            "repo": "repo_a", "agent": "worker-1", "topic": "t",
            "content": "finding", "generation": 2
        });
        let resp = call(&mut srv, "memory_propose", base_args);
        assert!(is_error(&resp));
        assert!(
            result_text(&resp).contains("stale_generation"),
            "{}",
            result_text(&resp)
        );

        let resp = call(
            &mut srv,
            "memory_propose",
            serde_json::json!({
                "repo": "repo_a", "agent": "stranger", "topic": "t",
                "content": "finding", "generation": 3
            }),
        );
        assert!(
            result_text(&resp).contains("lease_required"),
            "{}",
            result_text(&resp)
        );

        let resp = call(
            &mut srv,
            "memory_propose",
            serde_json::json!({
                "repo": "repo_a", "agent": "worker-2", "topic": "t",
                "content": "finding", "generation": 3
            }),
        );
        assert!(
            result_text(&resp).contains("lease_expired"),
            "{}",
            result_text(&resp)
        );
        let _ = fs::remove_dir_all(&fx.base);
    }

    fn server_with_leases(fx: &Fixture, leases: &Path) -> McpServer {
        McpServer::new(ServerConfig {
            profile: Profile::Full,
            index_dir: None,
            board_path: None,
            ideas_path: Some(fx.ideas.clone()),
            leases_path: Some(leases.to_path_buf()),
            policy_path: None,
            outcomes_path: Some(fx.base.join("outcomes.jsonl")),
            edit_records_path: None,
            seats_path: None,
            facts_path: None,
            roots: vec![fx.repo_a.clone(), fx.repo_b.clone()],
            signet: None,
        })
        .unwrap()
    }

    #[test]
    fn propose_honours_lease_written_after_startup() {
        // The board export is written out-of-band (phlow's
        // flow_attention_lease) after the serve process starts;
        // the propose gate must pick it up without a restart.
        let fx = fixture();
        let leases = fx.base.join("leases.txt");
        fs::write(&leases, "# board export (empty)\n").unwrap();
        let mut srv = server_with_leases(&fx, &leases);
        let args = serde_json::json!({
            "repo": "repo_a", "agent": "worker-9", "topic": "late-lease",
            "content": "finding under a late lease", "generation": 3
        });
        let resp = call(&mut srv, "memory_propose", args.clone());
        assert!(
            result_text(&resp).contains("lease_required"),
            "{}",
            result_text(&resp)
        );
        let future = now_epoch() + 3600;
        fs::write(&leases, format!("lease repo_a worker-9 3 {future}\n")).unwrap();
        let resp = call(&mut srv, "memory_propose", args);
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn propose_refuses_lease_revoked_after_startup() {
        // The export is the issuer's live artefact: a lease line
        // removed from it stops being honoured by the next call.
        let fx = fixture();
        let leases = fx.base.join("leases.txt");
        let future = now_epoch() + 3600;
        fs::write(&leases, format!("lease repo_a worker-9 3 {future}\n")).unwrap();
        let mut srv = server_with_leases(&fx, &leases);
        let args = serde_json::json!({
            "repo": "repo_a", "agent": "worker-9", "topic": "revoked-lease",
            "content": "finding before revocation", "generation": 3
        });
        let resp = call(&mut srv, "memory_propose", args.clone());
        assert!(!is_error(&resp), "{}", result_text(&resp));
        fs::write(&leases, "# board export (revoked)\n").unwrap();
        let resp = call(&mut srv, "memory_propose", args);
        assert!(
            result_text(&resp).contains("lease_required"),
            "{}",
            result_text(&resp)
        );
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn propose_fails_closed_on_tampered_leases_file() {
        // Adversarial: the export is rewritten with a malformed
        // lease line (non-numeric generation/expiry). The parse
        // drops it, the gate fails closed, nothing is written.
        let fx = fixture();
        let leases = fx.base.join("leases.txt");
        let future = now_epoch() + 3600;
        fs::write(&leases, format!("lease repo_a worker-9 3 {future}\n")).unwrap();
        let mut srv = server_with_leases(&fx, &leases);
        fs::write(&leases, "lease repo_a worker-9 three tomorrow\n").unwrap();
        let inbox = fx.repo_a.join(".ai").join("memory").join("inbox");
        let before = fs::read_dir(&inbox).unwrap().count();
        let resp = call(
            &mut srv,
            "memory_propose",
            serde_json::json!({
                "repo": "repo_a", "agent": "worker-9", "topic": "tampered",
                "content": "must not land", "generation": 3
            }),
        );
        assert!(
            result_text(&resp).contains("lease_required"),
            "{}",
            result_text(&resp)
        );
        assert_eq!(fs::read_dir(&inbox).unwrap().count(), before);
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn proposer_cannot_promote_own_and_promote_gates() {
        let fx = fixture();
        let mut srv = server(&fx);
        // pax proposes (pax holds a lease in the fixture policy).
        let resp = call(
            &mut srv,
            "memory_propose",
            serde_json::json!({
                "repo": "repo_a", "agent": "pax", "topic": "self-dealing",
                "content": "pax finding", "generation": 3
            }),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let fname = resp["result"]["structuredContent"]["file"]
            .as_str()
            .unwrap()
            .to_string();
        // Non-gatekeeper promoter refused.
        let resp = call(
            &mut srv,
            "memory_promote",
            serde_json::json!({
                "repo": "repo_a", "file": fname, "to": "patterns.md",
                "promoter": "worker-9", "evidence": "evidence/gate-run.txt"
            }),
        );
        assert!(
            result_text(&resp).contains("promoter_not_gatekeeper"),
            "{}",
            result_text(&resp)
        );
        // Proposer == promoter refused (checker separation).
        let resp = call(
            &mut srv,
            "memory_promote",
            serde_json::json!({
                "repo": "repo_a", "file": fname, "to": "patterns.md",
                "promoter": "pax", "evidence": "evidence/gate-run.txt"
            }),
        );
        assert!(
            result_text(&resp).contains("proposer_is_promoter"),
            "{}",
            result_text(&resp)
        );
        // Unresolvable evidence refused (owner promoting worker's entry,
        // but the evidence pointer is bogus).
        let resp = call(
            &mut srv,
            "memory_propose",
            serde_json::json!({
                "repo": "repo_a", "agent": "worker-1", "topic": "ev-test",
                "content": "finding", "generation": 3
            }),
        );
        let fname2 = resp["result"]["structuredContent"]["file"]
            .as_str()
            .unwrap()
            .to_string();
        let resp = call(
            &mut srv,
            "memory_promote",
            serde_json::json!({
                "repo": "repo_a", "file": fname2, "to": "patterns.md",
                "promoter": "owner", "evidence": "nope/missing.md"
            }),
        );
        assert!(
            result_text(&resp).contains("evidence_unresolved"),
            "{}",
            result_text(&resp)
        );
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn promote_planted_nsfw_into_general_refused_by_lane_wall() {
        let fx = fixture();
        let mut srv = server(&fx);
        // Adversarial: a hand-planted inbox file in general-lane
        // repo_a — complete birth metadata, nsfw label, never passed
        // through memory_propose. Every other promote gate is
        // satisfied (owner promoting a worker's entry, cited evidence
        // resolves); the lane wall inside memory_promote is the only
        // check that can refuse this, and it must.
        let inbox = fx.repo_a.join(".ai").join("memory").join("inbox");
        fs::create_dir_all(&inbox).unwrap();
        fs::write(
            inbox.join("1700000002-worker-planted.md"),
            "---\norigin_lane: restricted\ncontent_label: nsfw\nevidence: owner review\n---\n\nadult scene lesson",
        )
        .unwrap();
        let resp = call(
            &mut srv,
            "memory_promote",
            serde_json::json!({
                "repo": "repo_a", "file": "1700000002-worker-planted.md", "to": "lessons.md",
                "promoter": "owner", "evidence": "evidence/gate-run.txt"
            }),
        );
        assert!(is_error(&resp), "{}", result_text(&resp));
        assert!(
            result_text(&resp).contains("lane_wall_refusal"),
            "{}",
            result_text(&resp)
        );
        // Nothing moved: the planted file stays in the inbox and no
        // archive copy appears.
        assert!(inbox.join("1700000002-worker-planted.md").exists());
        assert!(!fx
            .repo_a
            .join(".ai")
            .join("memory")
            .join("archive")
            .join("1700000002-worker-planted.md")
            .exists());
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn promote_mixed_label_refused_at_wrapper_unless_reclassified() {
        // Write-path audit F-1a at the wrapper (Owner ruling
        // 2026-12-09): a PLAIN promotion that would create a
        // mixed-label curated file is refused mixed_label_promote
        // by the memory_promote tool, in both directions -- while
        // the canonical merge through the gated reclassification
        // path (reclassify_to + cited evidence; the wrapper
        // re-stamps the candidate itself) lands. Restricted repo_b
        // is used throughout so the lib lane wall (general repos
        // only) cannot fire first and mask the gate under test;
        // every candidate is hash-bound, so absent this gate each
        // plain promotion below would land.
        let fx = fixture();
        let mut srv = server(&fx);
        fs::create_dir_all(fx.repo_b.join("evidence")).unwrap();
        fs::write(
            fx.repo_b.join("evidence").join("gate-run.txt"),
            "gate evidence",
        )
        .unwrap();
        let mem_b = fx.repo_b.join(".ai").join("memory");
        let inbox_b = mem_b.join("inbox");
        let lessons_b = mem_b.join("lessons.md");
        let lessons_before = fs::read_to_string(&lessons_b).unwrap();
        assert!(
            lessons_before.contains("content_label: nsfw"),
            "{lessons_before}"
        );

        let write_candidate = |name: &str, label: &str, body: &str| {
            let text = format!(
                "---\norigin_lane: restricted\ncontent_label: {label}\nevidence: unit test fixture\n---\n<!-- bloch:proposer worker-1 -->\n{body}"
            );
            fs::write(inbox_b.join(name), crate::stamp_proposal_hash(&text)).unwrap();
        };
        let promote_b = |srv: &mut McpServer, file: &str, to: &str, extra: serde_json::Value| {
            let mut args = serde_json::json!({
                "repo": "repo_b", "file": file, "to": to,
                "promoter": "pax", "evidence": "evidence/gate-run.txt"
            });
            for (k, v) in extra.as_object().unwrap() {
                args[k] = v.clone();
            }
            call(srv, "memory_promote", args)
        };

        // (a) sfw candidate into the nsfw lessons.md: refused.
        write_candidate("1700000010-worker-1-clean.md", "sfw", "clean lesson body");
        let resp = promote_b(
            &mut srv,
            "1700000010-worker-1-clean.md",
            "lessons.md",
            serde_json::json!({}),
        );
        assert!(is_error(&resp), "{}", result_text(&resp));
        assert!(
            result_text(&resp).contains("mixed_label_promote"),
            "{}",
            result_text(&resp)
        );
        assert!(inbox_b.join("1700000010-worker-1-clean.md").exists());
        assert_eq!(fs::read_to_string(&lessons_b).unwrap(), lessons_before);

        // (b) nsfw candidate into an sfw patterns.md: refused.
        let sfw_patterns = "---\norigin_lane: restricted\ncontent_label: sfw\nevidence: reviewed\n---\n# Patterns\n\nclean pattern";
        fs::write(mem_b.join("patterns.md"), sfw_patterns).unwrap();
        write_candidate("1700000011-worker-1-adult.md", "nsfw", "adult pattern body");
        let resp = promote_b(
            &mut srv,
            "1700000011-worker-1-adult.md",
            "patterns.md",
            serde_json::json!({}),
        );
        assert!(is_error(&resp), "{}", result_text(&resp));
        assert!(
            result_text(&resp).contains("mixed_label_promote"),
            "{}",
            result_text(&resp)
        );
        assert!(inbox_b.join("1700000011-worker-1-adult.md").exists());
        assert_eq!(
            fs::read_to_string(mem_b.join("patterns.md")).unwrap(),
            sfw_patterns
        );

        // (c) Homogeneous control: an nsfw candidate into the nsfw
        // lessons.md promotes.
        write_candidate(
            "1700000012-worker-1-adult2.md",
            "nsfw",
            "second adult lesson",
        );
        let resp = promote_b(
            &mut srv,
            "1700000012-worker-1-adult2.md",
            "lessons.md",
            serde_json::json!({}),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        assert!(fs::read_to_string(&lessons_b)
            .unwrap()
            .contains("second adult lesson"));

        // (d) The exemption: an nsfw candidate reclassified to sfw
        // through the gated path merges into the nsfw lessons.md
        // under its new label -- the canonical reclassification
        // act, which the reverted lib-level gate blocked.
        write_candidate(
            "1700000013-worker-1-reclass.md",
            "nsfw",
            "finding awaiting reclassification",
        );
        let resp = promote_b(
            &mut srv,
            "1700000013-worker-1-reclass.md",
            "lessons.md",
            serde_json::json!({"reclassify_to": "sfw", "reclassify_evidence": "evidence/gate-run.txt"}),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let lessons = fs::read_to_string(&lessons_b).unwrap();
        assert!(
            lessons.contains("finding awaiting reclassification"),
            "{lessons}"
        );
        assert!(lessons.contains("bloch:reclassified_by"), "{lessons}");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn nsfw_propose_into_general_refused_and_relabel_attempt_refused() {
        let fx = fixture();
        let mut srv = server(&fx);
        // Direct nsfw propose into a general-lane repo.
        let resp = call(
            &mut srv,
            "memory_propose",
            serde_json::json!({
                "repo": "repo_a", "agent": "worker-1", "topic": "adult",
                "content": "adult content finding", "generation": 3,
                "content_label": "nsfw", "label_evidence": "owner review"
            }),
        );
        assert!(is_error(&resp));
        assert!(
            result_text(&resp).contains("lane_wall_refusal"),
            "{}",
            result_text(&resp)
        );
        // Transfer-time relabel attempt: restricted-origin content claimed
        // sfw WITHOUT evidence fails closed to nsfw -> same refusal.
        let resp = call(
            &mut srv,
            "memory_propose",
            serde_json::json!({
                "repo": "repo_a", "agent": "worker-1", "topic": "transfer",
                "content": "adult-lane finding", "generation": 3,
                "source_repo": "repo_b", "content_label": "sfw"
            }),
        );
        assert!(is_error(&resp));
        assert!(
            result_text(&resp).contains("lane_wall_refusal"),
            "{}",
            result_text(&resp)
        );
        // The same transfer WITH positive SFW evidence is allowed, and
        // the origin stays restricted in the filed record.
        let resp = call(
            &mut srv,
            "memory_propose",
            serde_json::json!({
                "repo": "repo_a", "agent": "worker-1", "topic": "transfer-ok",
                "content": "a rust build fix learned in the other lane",
                "generation": 3, "source_repo": "repo_b",
                "content_label": "sfw",
                "label_evidence": "lesson text is a compiler fix; reviewed 2026-10-27"
            }),
        );
        assert!(!is_error(&resp), "{}", result_text(&resp));
        let v = &resp["result"]["structuredContent"];
        assert_eq!(v["origin_lane"], "restricted");
        assert_eq!(v["content_label"], "sfw");
        let fname = v["file"].as_str().unwrap().to_string();
        let filed = fs::read_to_string(
            fx.repo_a
                .join(".ai")
                .join("memory")
                .join("inbox")
                .join(fname),
        )
        .unwrap();
        assert!(filed.contains("origin_lane: restricted"), "{}", filed);
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn outcome_record_and_list_enforce_lane_law() {
        let fx = fixture();
        let mut srv = server(&fx);
        let base = serde_json::json!({
            "outcome_id": "out-1",
            "server": "phlow",
            "asked": "run the S1 gate",
            "produced": [],
            "result": "ok",
            "verification": "tool_checked",
            "origin_lane": "general",
            "content_label": "sfw",
            "evidence": "gate log checked by the test runner"
        });
        // BL-1 gate 1: an unlabelled record is refused, nothing stored.
        let mut unlabelled = base.clone();
        unlabelled.as_object_mut().unwrap().remove("content_label");
        let resp = call(&mut srv, "outcome_record", unlabelled);
        assert!(is_error(&resp), "{}", result_text(&resp));
        assert!(result_text(&resp).contains("unlabelled_outcome"));
        // BL-K3: a record without verification strength is refused.
        let mut unverified = base.clone();
        unverified.as_object_mut().unwrap().remove("verification");
        let resp = call(&mut srv, "outcome_record", unverified);
        assert!(is_error(&resp));
        assert!(result_text(&resp).contains("missing_verification"));
        // BL-3: a record without a result is refused, never defaulted.
        let mut resultless = base.clone();
        resultless.as_object_mut().unwrap().remove("result");
        let resp = call(&mut srv, "outcome_record", resultless);
        assert!(is_error(&resp));
        assert!(result_text(&resp).contains("missing_result"));
        // A labelled sfw record lands and reports lesson eligibility.
        let resp = call(&mut srv, "outcome_record", base.clone());
        assert!(!is_error(&resp), "{}", result_text(&resp));
        assert_eq!(resp["result"]["structuredContent"]["lesson_eligible"], true);
        // An nsfw record lands for a restricted-scope producer.
        let mut nsfw = base.clone();
        nsfw["outcome_id"] = serde_json::json!("out-2");
        nsfw["origin_lane"] = serde_json::json!("restricted");
        nsfw["content_label"] = serde_json::json!("nsfw");
        let resp = call(&mut srv, "outcome_record", nsfw);
        assert!(!is_error(&resp), "{}", result_text(&resp));
        // BL-1 gate 2: the nsfw record is invisible to a general-only
        // caller (not listed, not counted) and visible with clearance.
        let resp = call(&mut srv, "outcome_list", serde_json::json!({}));
        assert!(!is_error(&resp));
        let sc = &resp["result"]["structuredContent"];
        assert_eq!(sc["count"], 1, "{}", result_text(&resp));
        assert_eq!(sc["outcomes"][0]["outcome_id"], "out-1");
        let resp = call(
            &mut srv,
            "outcome_list",
            serde_json::json!({"clearance": "restricted"}),
        );
        assert!(!is_error(&resp));
        assert_eq!(resp["result"]["structuredContent"]["count"], 2);
        // BL-3: a failed run records as failed — at the same
        // verification strength it stays a different record from the
        // success above, and outcome_list shows the distinction.
        let mut failed = base.clone();
        failed["outcome_id"] = serde_json::json!("out-3");
        failed["result"] = serde_json::json!("failed");
        let resp = call(&mut srv, "outcome_record", failed);
        assert!(!is_error(&resp), "{}", result_text(&resp));
        assert_eq!(resp["result"]["structuredContent"]["result"], "failed");
        let resp = call(&mut srv, "outcome_list", serde_json::json!({}));
        assert!(!is_error(&resp));
        let sc = &resp["result"]["structuredContent"];
        assert_eq!(sc["count"], 2, "{}", result_text(&resp));
        assert_eq!(sc["outcomes"][0]["result"], "ok");
        assert_eq!(sc["outcomes"][1]["outcome_id"], "out-3");
        assert_eq!(sc["outcomes"][1]["result"], "failed");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn unknown_tool_and_missing_entry_errors() {
        // The wire-framing half of the pre-migration
        // `malformed_rpc_and_unknown_things` (non-object frames,
        // batches, unknown methods) moved with the framing: guard
        // tests + `tests/era.rs`. What remains here is the domain
        // half: unknown tools and missing entries are typed
        // isError results, not crashes.
        let fx = fixture();
        let mut srv = server(&fx);
        let resp = call(&mut srv, "memory_frobnicate", serde_json::json!({}));
        assert!(is_error(&resp));
        assert!(result_text(&resp).contains("unknown_tool"));
        let resp = call(
            &mut srv,
            "memory_get",
            serde_json::json!({"id": "repo_a:nope.md"}),
        );
        assert!(result_text(&resp).contains("entry_not_found"));
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn oversized_payloads_refused() {
        let fx = fixture();
        let mut srv = server(&fx);
        let long_query = "x".repeat(SEARCH_QUERY_MAX + 1);
        let resp = call(
            &mut srv,
            "memory_search",
            serde_json::json!({"query": long_query}),
        );
        assert!(
            result_text(&resp).contains("query_too_long"),
            "{}",
            result_text(&resp)
        );
        let big_content = "y".repeat(PROPOSE_CONTENT_MAX + 1);
        let resp = call(
            &mut srv,
            "memory_propose",
            serde_json::json!({
                "repo": "repo_a", "agent": "worker-1", "topic": "big",
                "content": big_content, "generation": 3
            }),
        );
        assert!(
            result_text(&resp).contains("payload_too_large"),
            "{}",
            result_text(&resp)
        );
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn secret_shaped_files_never_indexed() {
        let fx = fixture();
        let mut srv = server(&fx);
        let resp = call(
            &mut srv,
            "memory_search",
            serde_json::json!({"query": "hunter2"}),
        );
        let v = &resp["result"]["structuredContent"];
        assert!(
            v["results"].as_array().unwrap().is_empty(),
            "secret leaked: {}",
            v
        );
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn private_memory_root_refused() {
        if let Some(home) = std::env::var_os("HOME") {
            let home_path = PathBuf::from(home);
            assert!(guard_root(&home_path).is_err(), "home root must be refused");
            assert!(guard_root(&home_path.join("memory")).is_err());
        }
    }

    #[test]
    fn idea_register_duplicate_alias_refused() {
        let fx = fixture();
        let mut srv = server(&fx);
        let resp = call(
            &mut srv,
            "idea_register",
            serde_json::json!({
                "statement": "Another memory server", "home": "elsewhere",
                "aliases": ["bloch-mcp"], "registrar": "owner"
            }),
        );
        assert!(is_error(&resp));
        assert!(
            result_text(&resp).contains("suspected_duplicate"),
            "{}",
            result_text(&resp)
        );
        let resp = call(
            &mut srv,
            "idea_register",
            serde_json::json!({
                "statement": "Sneaky", "home": "x", "aliases": [], "registrar": "worker-1"
            }),
        );
        assert!(result_text(&resp).contains("registrar_not_gatekeeper"));
        let _ = fs::remove_dir_all(&fx.base);
    }
}

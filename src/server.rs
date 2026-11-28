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
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    ListToolsResult, PaginatedRequestParams, ProtocolVersion, ServerCapabilities,
    ServerConfig as RmcpServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::transport::async_rw::AsyncRwTransport;
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};

use crate::outcome::{append_outcome, read_outcomes, OutcomeRecord, OutcomeResult};
use crate::roadmap::{
    attempt_history, decide_content_label, iso8601_utc, label_frontmatter, now_epoch,
    parse_label_frontmatter, read_attempts, repo_lane, roadmap_status, ContentLabel, LabelStamp,
    Lane, LiveAttempt, TaskStatus,
};
use crate::{memory_inbox, memory_promote, run_git, BlochError, McpRefusal, Result};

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
/// `lease <repo> <holder> <generation> <expires_epoch>`,
/// `lifecycle <key> <value>`, `lifecycle_audit_key <hex>`.
#[derive(Debug, Clone, Default)]
pub struct AppaPolicy {
    /// Caller name → clearance.
    pub clearances: HashMap<String, Clearance>,
    /// Attention leases presented for verification.
    pub leases: Vec<LeaseRecord>,
    /// Repo name → lane override.
    pub repo_lanes: HashMap<String, Lane>,
    /// Lesson-lifecycle threshold set (SPEC bloch-lifecycle §8.1:
    /// thresholds as versioned policy data, `lifecycle <key> <value>`
    /// lines; defaults are the adopted v1 set).
    pub lifecycle_thresholds: crate::lifecycle::ThresholdSet,
    /// Fleet audit key for class-(c) tombstone HMAC (§6.5), from a
    /// `lifecycle_audit_key <hex>` line. Absent = class-(c)
    /// tombstones in general-facing repos cannot be written.
    pub lifecycle_audit_key: Option<Vec<u8>>,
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
            ["lifecycle", key, value] => {
                policy.lifecycle_thresholds.apply_override(key, value);
            }
            ["lifecycle_audit_key", hex] => {
                if let Some(k) = crate::lifecycle::hex_decode(hex) {
                    policy.lifecycle_audit_key = Some(k);
                }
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

/// Server configuration: the registered repo roots plus optional
/// policy / ideas-register / board files.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// Progress-board file (TRACKER.md) used to order rollups.
    pub board_path: Option<PathBuf>,
    /// Idea register file (IDEAS.md) for idea_lookup / idea_register.
    pub ideas_path: Option<PathBuf>,
    /// Extra file with `lease ...` lines (the board's lease export).
    pub leases_path: Option<PathBuf>,
    /// appa.toml-style policy file.
    pub policy_path: Option<PathBuf>,
    /// Outcome store (BL-1): append-only JSONL of fleet outcome records.
    pub outcomes_path: Option<PathBuf>,
    /// Registered repo roots.
    pub roots: Vec<PathBuf>,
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
    /// Entry text (bounded).
    pub text: String,
    /// First heading, or the file name.
    pub title: String,
}

/// One indexed lesson (lessons.md section or an attempt-fix record).
#[derive(Debug, Clone, PartialEq)]
pub struct LessonEntry {
    /// Lifecycle content hash (SPEC bloch-lifecycle §1.1):
    /// SHA-256 over the normalised text + birth-label fields.
    pub content_hash: String,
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
    /// Deterministic lifecycle lesson UID (§1.1).
    pub uid: String,
}

impl LessonEntry {
    /// The lesson's primary task key for family accounting
    /// (empty when the lesson carries no task).
    pub fn task_key(&self) -> String {
        self.task.clone().unwrap_or_default()
    }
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

/// One fail-event record retained in the index: the evidence for
/// `lesson→derived_from→signature` lineage edges and, from the
/// lifecycle build on, for signature-recurrence signals (§3.1).
#[derive(Debug, Clone, PartialEq)]
pub struct AttemptFail {
    /// Content label of the fail event.
    pub label: ContentLabel,
    /// Owning repo name.
    pub repo: String,
    /// Failure signature.
    pub signature: String,
    /// Roadmap task.
    pub task: String,
    /// Event time, epoch seconds (0 when unparseable).
    pub ts_epoch: i64,
}

/// The fleet index: a pure projection of the files, rebuilt wholesale.
/// Two builds over the same files produce identical query answers.
#[derive(Debug, Clone)]
pub struct FleetIndex {
    /// Fail events (lineage + lifecycle signal evidence).
    pub attempt_fails: Vec<AttemptFail>,
    /// Indexed memory entries.
    pub entries: Vec<MemoryEntry>,
    /// Indexed ideas.
    pub ideas: Vec<IdeaEntry>,
    /// Indexed lessons.
    pub lessons: Vec<LessonEntry>,
    /// Lesson lifecycle projection (SPEC bloch-lifecycle §5.1):
    /// states, flags, and tombstones derived from the per-repo
    /// lifecycle ledgers at build time.
    pub lifecycle: crate::lifecycle::LifecycleIndex,
    /// Derived lineage edges over lessons + outcomes.
    pub lineage: LineageIndex,
    /// Outcome records from the configured store (empty when no
    /// store is configured). The store file stays canonical; this
    /// is the same rebuildable projection as the rest of the index,
    /// refreshed on rebuild.
    pub outcomes: Vec<OutcomeRecord>,
    /// Registered repos.
    pub repos: Vec<FleetRepo>,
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
        let mut lessons: Vec<LessonEntry> = Vec::new();
        let mut ledger_inputs: Vec<(String, Vec<crate::lifecycle::LifecycleEvent>)> = Vec::new();
        let mut uid_ordinals: std::collections::HashMap<(String, String), usize> =
            std::collections::HashMap::new();
        // Fail events, the evidence for lesson→derived_from→signature
        // edges and lifecycle recurrence signals.
        let mut attempt_fails: Vec<AttemptFail> = Vec::new();

        for root_raw in &config.roots {
            let root = guard_root(root_raw)?;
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
                repo_entries.push(MemoryEntry {
                    id: format!("{}:{}", name, rel),
                    label: parse_label_frontmatter(&text, lane),
                    rel,
                    repo: name.clone(),
                    scope,
                    state: state.to_string(),
                    subject,
                    title: entry_title(&text, &fname),
                    text,
                });
            }

            // Lessons: lessons.md + attempt-fix records (inbox + archive).
            let lessons_rel = ".ai/memory/lessons.md".to_string();
            for e in &repo_entries {
                if e.rel == lessons_rel {
                    let ordinal = {
                        let key = (name.clone(), e.rel.clone());
                        let n = uid_ordinals.get(&key).copied().unwrap_or(0);
                        uid_ordinals.insert(key, n + 1);
                        n
                    };
                    lessons.push(LessonEntry {
                        content_hash: crate::lifecycle::content_hash(&e.text, &e.label),
                        label: e.label.clone(),
                        repo: name.clone(),
                        scope: e.scope,
                        source: e.rel.clone(),
                        subject: e.subject.clone(),
                        task: None,
                        text: e.text.clone(),
                        uid: crate::lifecycle::lesson_uid(
                            &name,
                            &e.rel,
                            &e.subject,
                            None,
                            ordinal,
                        ),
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
                        content_hash: crate::lifecycle::content_hash(&e.text, &e.label),
                        label: e.label.clone(),
                        repo: name.clone(),
                        scope: e.scope,
                        source: e.rel.clone(),
                        subject: subject.clone(),
                        task: task.clone(),
                        text: e.text.clone(),
                        uid: crate::lifecycle::lesson_uid(
                            &name,
                            &e.rel,
                            &subject,
                            task.as_deref(),
                            0,
                        ),
                    });
                }
            }
            entries.extend(repo_entries.iter().cloned());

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

            // Lifecycle ledger for this repo (SPEC bloch-lifecycle
            // §1.2): an invalid line fails the build closed, exactly
            // as a corrupt outcome store does.
            let ledger = crate::lifecycle::read_ledger(&root).map_err(|e| {
                crate::BlochError::GitFailed(format!("lifecycle ledger unreadable: {e}"))
            })?;
            ledger_inputs.push((name.clone(), ledger));

            // Fail events for this repo (lineage edge evidence).
            for ev in read_attempts(&root) {
                if ev.event == "fail" && !ev.signature.is_empty() {
                    attempt_fails.push(AttemptFail {
                        label: ev.content_label,
                        repo: name.clone(),
                        signature: ev.signature.clone(),
                        task: ev.task.clone(),
                        ts_epoch: crate::roadmap::parse_iso8601_utc(&ev.ts).unwrap_or(0),
                    });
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
                for f in &attempt_fails {
                    if f.repo == lesson.repo
                        && &f.task == task
                        && !lesson_signatures.contains(&(idx, f.signature.clone(), f.label))
                    {
                        lesson_signatures.push((idx, f.signature.clone(), f.label));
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

        // Lifecycle projection (§1.2/§5.1): a pure function of the
        // lesson files plus the ledgers, so a rebuild over the same
        // files yields the identical projection.
        let lesson_keys: Vec<(String, String, String)> = lessons
            .iter()
            .map(|l| (l.uid.clone(), l.content_hash.clone(), l.source.clone()))
            .collect();
        let lifecycle = crate::lifecycle::project_lifecycle(&lesson_keys, &ledger_inputs);

        Ok(FleetIndex {
            attempt_fails,
            entries,
            ideas,
            lessons,
            lifecycle,
            lineage: LineageIndex {
                lesson_signatures,
                lesson_tasks,
                outcome_skills,
                outcome_tasks,
            },
            outcomes,
            repos,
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
// Tool surface (14 tools, annotations from birth)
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
        /// Write, inbox only. File a memory entry into a repo's .ai/memory/inbox. Requires the repo's current fencing generation + a live MATE lease. Cannot promote, touch promoted entries, or CHECKLIST.md. Nsfw content into a general-lane repo refused (lane wall).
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
        /// Gated write. Promote an inbox entry to a curated file. Promoter: pax or owner, never the proposer; evidence must resolve. Birth-metadata gate (D-1030): missing origin_lane/content_label refused (unlabeled_candidate). Lane wall (SPEC §9): effective-nsfw candidate refused into a general-lane repo (lane_wall_refusal). nsfw->sfw reclassification only here, with reclassify_evidence.
        #[tool(
        name = "memory_promote",
        schema = obj(json!({
                "repo": s("Repo"),
                "file": s("Inbox file."),
                "to": e("Target curated file.", vec!["decisions.md", "patterns.md", "current.md", "lessons.md"]),
                "promoter": e("Promoter.", vec!["pax", "owner"]),
                "evidence": s("Evidence: repo-relative path or commit:<sha>."),
                "reclassify_to": e("Reclassify to.", vec!["sfw", "nsfw"]),
                "reclassify_evidence": s("Evidence (required with reclassify_to).")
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
                "tier": e("Lifecycle tier (default hot = active + promotion_candidate).", vec!["hot", "cold", "archive", "all"]),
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
        /// Read. Lesson lifecycle projection (SPEC bloch-lifecycle): with `uid`, one lesson's state, flags, severity, signals, and ledger history; without, the corpus summary — counts by state, tombstones, flags — computed over the caller's visible set only.
        #[tool(
        name = "lifecycle_state",
        schema = obj(json!({
                "uid": s("Lesson UID (from lessons_search). Omit for the corpus summary."),
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"])
            }), vec![]),
        annotations = read()
    )]
        LifecycleState,
        /// Write (gate artefact). Generate a lifecycle proposal batch in the §5.5 shape: header (corpus counts, threshold set, governor warnings, flags), decision items capped at 25 with undecided items carried over from prior batches, blocked items named separately. The system proposes; nothing here performs a transition. The batch JSON is persisted beside the outcome store for carry-over.
        #[tool(
        name = "lifecycle_batch",
        schema = obj(json!({
                "cadence": e("Batch cadence (deletion review items are quarterly only).", vec!["monthly", "quarterly"]),
                "batch_id": s("Batch ID (default: derived from the date and cadence)."),
                "caller": s("Caller name."),
                "clearance": e("Caller clearance (default general).", vec!["general", "restricted", "all", "ntranch"])
            }), vec![]),
        annotations = write()
    )]
        LifecycleBatch,
        /// Gated write. Decide one lifecycle transition for one lesson: the ledger event is appended in the same act as the decision. Gates, in order: lesson + repo resolve; containment-hold and disputed freezes; hash binding (the decision binds to the exact content_hash); proposer != decider for promotion and deletion; decider is pax or owner (deletion, S1 relegation, S0/S1 R-1, severity lowering, and hold-clearing are owner-only); evidence resolves; transition legality (§2.2); per-transition evidence rules (P-1..P-6 for candidacy with prose targets refused, R-grounds for relegation with hard blocks, dwell + two quarterly approvals for class (a)/(b) deletion, tombstone-first always).
        #[tool(
        name = "lifecycle_decide",
        schema = obj(json!({
                "repo": s("Repo"),
                "lesson_uid": s("Lesson UID."),
                "to_state": e("Target state (omit for flag / severity-only events).", vec!["captured", "active", "promotion_candidate", "promoted", "relegated_cold", "archived", "deleted"]),
                "decided_by": e("Decider.", vec!["pax", "owner"]),
                "proposed_by": s("Proposer (default signal-engine)."),
                "content_hash": s("The exact content hash the decision binds to."),
                "reason_code": e("Reason.", vec!["thresholds_met", "superseded", "negative_evidence", "uncorroborated", "stale_evidence", "artefact_live", "artefact_retired", "signature_recurrence", "duplicate_contained", "invalidated_corrected", "policy_containment", "owner_directed", "remap", "resurrect", "genesis"]),
                "note": s("Short human reason; never a substitute for evidence."),
                "evidence": {"type": "array", "description": "Resolvable references: repo-relative paths, outcome IDs, or commit:<sha>.", "items": {"type": "string"}},
                "severity": e("Severity classification (gate-assigned, §3.4).", vec!["S0", "S1", "S2"]),
                "successor_uid": s("Successor lesson UID (supersession, deletion class (a))."),
                "target_artefact": {"type": "object", "description": "Promotion target (kind skill | mcp_tool | gate_clause; prose kinds refused).", "properties": {"kind": {"type": "string"}, "id": {"type": "string"}, "version": {"type": "string"}, "home": {"type": "string"}}, "required": ["kind", "id", "version", "home"], "additionalProperties": false},
                "rollback": s("Rollback / retirement path (required for promotion)."),
                "generality_confirmed": {"type": "boolean", "description": "P-5: the decider confirms executable generality."},
                "coverage_attested": {"type": "boolean", "description": "R-1: the decider attests claim-by-claim successor coverage."},
                "deletion_class": e("Deletion class (§6.3).", vec!["duplicate_contained", "invalidated_corrected", "policy_containment"]),
                "deletion_approval": {"type": "boolean", "description": "Record a quarterly deletion approval instead of executing (class (a)/(b) need two, >= 30 days apart)."},
                "replacement_pointer": s("Tombstone replacement pointer: successor UID (a), correction record (b), policy/gate record (c)."),
                "summary": s("Tombstone one-line summary (<= 120 chars, mechanism-level; generic for class (c))."),
                "batch_id": s("The batch carrying the decision."),
                "flag": e("Flag to set or clear.", vec!["disputed", "containment_hold"]),
                "flag_action": e("Flag action.", vec!["set", "clear"])
            }), vec!["repo", "lesson_uid", "decided_by", "content_hash", "reason_code"]),
        annotations = write()
    )]
        LifecycleDecide,
    }
}

/// The 14 tool definitions with full schemas and MCP annotations.
pub fn tool_definitions() -> serde_json::Value {
    tools::Tool::definitions()
}

// ---------------------------------------------------------------------------
// Server + tool dispatch
// ---------------------------------------------------------------------------

/// The MCP server: config + policy + a rebuildable index over the files.
pub struct McpServer {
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

/// The §4.1 allowlist, enforced mechanically: only a skill, an
/// MCP tool, or a gate clause is a promotion target. Everything
/// else — wiki, README, essay, AGENTS.md note, dashboard, report,
/// a renamed lesson — is §4.2 prose and is refused as such.
fn check_target_kind(t: &crate::lifecycle::TargetArtefact) -> std::result::Result<(), String> {
    match t.kind.as_str() {
        "skill" | "mcp_tool" | "gate_clause" => Ok(()),
        other => Err(String::from(McpRefusal::LifecycleProseTargetRefused(format!(
            "target kind '{other}' is not an executable artefact (§4.1/§4.2): promotion means execution, not prose"
        )))),
    }
}

/// Promotion binding checks (§4.5 lane law for artefacts): the
/// artefact's effective label is the strictest source label, so
/// an nsfw lesson's artefact may never land on a general-lane
/// surface. When the target home names a registered repo, its
/// lane decides; a restricted-origin source landing on a
/// general-facing surface additionally requires the Owner (§5.2).
fn check_promotion_binding(
    index: &FleetIndex,
    lesson: &LessonEntry,
    target: &crate::lifecycle::TargetArtefact,
    decided_by: &str,
) -> std::result::Result<(), String> {
    let home_repo = index.repos.iter().find(|r| {
        target.home == r.name || target.home.starts_with(&format!("{}/", r.name))
    });
    // Back-reference (§4.4): when the target home resolves to a
    // file inside a registered repo, the artefact itself must
    // name its origin lesson UID — a promotion whose artefact
    // does not point back is not verifiable and does not land.
    if let Some(repo) = home_repo {
        if let Some(rel) = target.home.strip_prefix(&format!("{}/", repo.name)) {
            if !rel.is_empty() {
                let path = repo.root.join(rel);
                if !path.exists() {
                    return Err(String::from(McpRefusal::LifecycleConjunctFailed(format!(
                        "P-6 unmet: target home {} does not resolve in repo {}",
                        target.home, repo.name
                    ))));
                }
                if path.is_file() {
                    let text = std::fs::read_to_string(&path).unwrap_or_default();
                    if !text.contains(&lesson.uid) {
                        return Err(String::from(McpRefusal::LifecycleConjunctFailed(format!(
                            "artefact back-reference missing: {} does not name its origin lesson {} (§4.4)",
                            target.home, lesson.uid
                        ))));
                    }
                }
            }
        }
    }
    if let Some(repo) = home_repo {
        if lesson.label.content_label == ContentLabel::Nsfw && repo.lane == Lane::General {
            return Err(String::from(McpRefusal::LaneWallRefusal(format!(
                "nsfw lesson {} cannot promote into a general-lane surface ({})",
                lesson.uid, target.home
            ))));
        }
        if lesson.label.origin_lane == Lane::Restricted
            && repo.lane == Lane::General
            && decided_by != "owner"
        {
            return Err(String::from(McpRefusal::LifecycleNotGatekeeper(
                "a restricted-origin source landing on a general surface requires the Owner (§5.2)"
                    .to_string(),
            )));
        }
    }
    Ok(())
}

/// Shape a batch report for one caller: items, blocked entries,
/// flags, and header counts are filtered to the caller's visible
/// set (§5.1 — counts never leak restricted existence).
fn batch_response(
    index: &FleetIndex,
    clearance: Clearance,
    report: crate::lifecycle::BatchReport,
    persisted: bool,
) -> serde_json::Value {
    let mut report = report;
    if clearance != Clearance::All {
        let visible = |uid: &str| {
            index
                .lessons
                .iter()
                .find(|l| l.uid == uid)
                .map(|l| clearance.can_see(l.label.content_label))
                .unwrap_or(false)
        };
        report.items.retain(|i| visible(&i.lesson_uid));
        report.blocked.retain(|(u, _)| visible(u));
        report.flags.retain(|f| {
            f.rsplit_once(": ")
                .map(|(u, _)| visible(u))
                .unwrap_or(false)
        });
        report.unmarked_lessons.retain(|u| visible(u));
        let mut counts: std::collections::BTreeMap<String, usize> =
            std::collections::BTreeMap::new();
        for l in &index.lessons {
            if !clearance.can_see(l.label.content_label) {
                continue;
            }
            if let Some(lc) = index.lifecycle.by_uid.get(&l.uid) {
                *counts.entry(lc.state.as_str().to_string()).or_default() += 1;
            }
        }
        report.hot_count = counts.get("active").copied().unwrap_or(0)
            + counts.get("promotion_candidate").copied().unwrap_or(0);
        report.counts_by_state = counts;
    }
    serde_json::json!({
        "batch": report.to_json(),
        "markdown": report.to_markdown(),
        "persisted": persisted,
    })
}

impl McpServer {
    /// Build a server: guard every root, load policy, build the index.
    pub fn new(config: ServerConfig) -> Result<McpServer> {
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
        let index = FleetIndex::build(&config, &policy)?;
        Ok(McpServer {
            config,
            index,
            policy,
        })
    }

    /// Rebuild the index from the files (M1 rebuild proof + post-write
    /// refresh). Identical files → identical answers.
    pub fn rebuild(&mut self) -> Result<()> {
        self.index = FleetIndex::build(&self.config, &self.policy)?;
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
            "lifecycle_state" => self.tool_lifecycle_state(args),
            "lifecycle_batch" => self.tool_lifecycle_batch(args),
            "lifecycle_decide" => self.tool_lifecycle_decide(args),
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
        let mut results = Vec::new();
        for e in &self.index.entries {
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
            let hay = format!("{} {} {} {}", e.title, e.repo, e.rel, e.text);
            if !text_matches(&hay, &tokens) {
                continue;
            }
            results.push(serde_json::json!({
                "content_label": e.label.content_label.as_str(),
                "id": e.id,
                "origin_lane": e.label.origin_lane.as_str(),
                "repo": e.repo,
                "rel": e.rel,
                "scope": e.scope.as_str(),
                "snippet": snippet(&e.text, &tokens),
                "state": e.state,
                "subject": e.subject,
                "title": e.title,
            }));
            if results.len() >= limit {
                break;
            }
        }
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
        Ok(serde_json::json!({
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
        }))
    }

    fn tool_memory_propose(&mut self, args: &serde_json::Value) -> ToolResult {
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
        let fname = memory_inbox(&repo.root, &agent, &topic, &labelled)
            .map_err(|e| String::from(McpRefusal::WriteFailed(e.to_string())))?;
        let result = serde_json::json!({
            "content_label": stamp.content_label.as_str(),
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
            let stamp = parse_label_frontmatter(&content, repo.lane);
            let new_stamp = LabelStamp {
                origin_lane: stamp.origin_lane,
                content_label: target_label,
                evidence: re_evidence.clone(),
            };
            let body = strip_frontmatter(&content);
            let rewritten = format!(
                "{}<!-- bloch:reclassified_by {} evidence: {} -->\n{}",
                label_frontmatter(&new_stamp),
                promoter,
                re_evidence,
                body
            );
            std::fs::write(&inbox_path, rewritten)
                .map_err(|e| String::from(McpRefusal::WriteFailed(e.to_string())))?;
        }
        let msg = memory_promote(&repo.root, &file, &to)
            .map_err(|e| String::from(McpRefusal::PromoteFailed(e.to_string())))?;
        let result = serde_json::json!({"promoted": msg, "repo": repo.name});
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
        // Lifecycle tiering (§5.1): the default search is the hot
        // corpus (active + promotion_candidate); cold, archive, and
        // captured lessons answer only under their explicit tier.
        // A containment hold hides the lesson from every caller
        // except the highest-clearance audit path.
        let tier = arg_str(args, "tier").unwrap_or_else(|| "hot".to_string());
        let mut tier_counts: std::collections::BTreeMap<&str, usize> =
            std::collections::BTreeMap::new();
        for l in &self.index.lessons {
            if !clearance.can_see(l.label.content_label) {
                continue;
            }
            let lc = self.index.lifecycle.by_uid.get(&l.uid);
            if lc.map(|c| c.containment_hold).unwrap_or(false)
                && clearance != Clearance::All
            {
                continue;
            }
            let state = lc
                .map(|c| c.state)
                .unwrap_or(crate::lifecycle::LifecycleState::Active);
            *tier_counts.entry(state.tier()).or_default() += 1;
        }
        let mut matches = Vec::new();
        for l in &self.index.lessons {
            if !clearance.can_see(l.label.content_label) {
                continue;
            }
            let lc = self.index.lifecycle.by_uid.get(&l.uid);
            if lc.map(|c| c.containment_hold).unwrap_or(false)
                && clearance != Clearance::All
            {
                continue;
            }
            let state = lc
                .map(|c| c.state)
                .unwrap_or(crate::lifecycle::LifecycleState::Active);
            if !crate::lifecycle::tier_includes(&tier, state) {
                continue;
            }
            let hay = format!("{} {} {}", l.repo, l.source, l.text);
            if !text_matches(&hay, &tokens) {
                continue;
            }
            matches.push(serde_json::json!({
                "content_label": l.label.content_label.as_str(),
                "id": format!("{}:{}", l.repo, l.source),
                "lifecycle_state": state.as_str(),
                "origin_lane": l.label.origin_lane.as_str(),
                "repo": l.repo,
                "scope": l.scope.as_str(),
                "snippet": snippet(&l.text, &tokens),
                "source": l.source,
                "subject": l.subject,
                "task": l.task,
                "tier": state.tier(),
                "uid": l.uid,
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
            // Per-tier counts over the caller's *visible* set only
            // (§5.1): a caller without clearance cannot infer that
            // restricted cold/archive lessons exist from totals.
            "lifecycle_counts": {
                "archive": tier_counts.get("archive").copied().unwrap_or(0),
                "captured": tier_counts.get("captured").copied().unwrap_or(0),
                "cold": tier_counts.get("cold").copied().unwrap_or(0),
                "hot": tier_counts.get("hot").copied().unwrap_or(0),
            },
            "matches": matches,
            "tier": tier,
        }))
    }

    fn roadmap_json(&self, repo: &FleetRepo) -> ToolResult {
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
        let lessons = crate::roadmap::recent_lessons(&repo.root, 3);
        Ok(serde_json::json!({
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
            "recent_lessons": lessons,
            "repo": repo.name,
            "total": rollup.total,
        }))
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
                let lc = self.index.lifecycle.by_uid.get(&l.uid);
                let state = lc
                    .map(|c| c.state)
                    .unwrap_or(crate::lifecycle::LifecycleState::Active);
                serde_json::json!({
                    "content_label": l.label.content_label.as_str(),
                    "id": format!("{}:{}", l.repo, l.source),
                    "lifecycle_state": state.as_str(),
                    "origin_lane": l.label.origin_lane.as_str(),
                    "promoted_to": lc.and_then(|c| c.target_artefact.clone()).map(|t| {
                        serde_json::json!({"home": t.home, "id": t.id, "kind": t.kind, "version": t.version})
                    }),
                    "repo": l.repo,
                    "scope": l.scope.as_str(),
                    "source": l.source,
                    "subject": l.subject,
                    "task": l.task,
                    "tier": state.tier(),
                    "uid": l.uid,
                })
            })
            .collect();
        // Tombstone stubs (§6.5): edges that pointed at a deleted
        // lesson resolve to its stub — for the signature question,
        // stubs whose signature watch names the queried signature.
        // A stub is visible only to a caller who could have seen
        // the lesson itself (clearance continuity, §6.2).
        let tombstones: Vec<serde_json::Value> = if question == "signature" {
            self.index
                .lifecycle
                .tombstones
                .iter()
                .filter(|tb| tb.signature_watch.iter().any(|w| w == &key))
                .filter(|tb| {
                    crate::roadmap::ContentLabel::parse(&tb.content_label)
                        .map(|label| clearance.can_see(label))
                        .unwrap_or(false)
                })
                .map(|tb| {
                    serde_json::json!({
                        "content_label": tb.content_label,
                        "deleted": true,
                        "lesson_uid": tb.lesson_uid,
                        "origin_lane": tb.origin_lane,
                        "reason_class": tb.reason_class,
                        "replacement_pointer": tb.replacement_pointer,
                    })
                })
                .collect()
        } else {
            Vec::new()
        };
        Ok(serde_json::json!({
            "count": count,
            "key": key,
            "lessons": lessons,
            "question": question,
            "returned": lessons.len(),
            "tasks": tasks.iter().collect::<Vec<_>>(),
            "tombstones": tombstones,
        }))
    }

    // --- lifecycle (SPEC bloch-lifecycle) --------------------------------

    /// Resolve (lesson index, repo) for a lifecycle UID in a repo.
    fn lifecycle_lesson(
        &self,
        repo_name: &str,
        uid: &str,
    ) -> std::result::Result<(usize, &FleetRepo), String> {
        let repo = self
            .index
            .repo(repo_name)
            .ok_or_else(|| String::from(McpRefusal::RepoNotFound(repo_name.to_string())))?;
        let idx = self
            .index
            .lessons
            .iter()
            .position(|l| l.repo == repo_name && l.uid == uid)
            .ok_or_else(|| {
                String::from(McpRefusal::LifecycleLessonNotFound(format!(
                    "{uid} in repo {repo_name}"
                )))
            })?;
        Ok((idx, repo))
    }

    /// Lifecycle evidence resolution: a reference resolves when it
    /// is a repo-relative path that exists, an outcome ID in the
    /// store, or a `commit:<sha>` reference.
    fn lifecycle_evidence_ok(&self, repo: &FleetRepo, evidence: &[String]) -> bool {
        evidence.iter().all(|e| {
            e.starts_with("commit:")
                || self.index.outcomes.iter().any(|o| &o.outcome_id == e)
                || repo.root.join(e).exists()
        })
    }

    fn tool_lifecycle_state(&mut self, args: &serde_json::Value) -> ToolResult {
        use crate::lifecycle::*;
        let clearance = self.clearance_for(args);
        if let Some(uid) = arg_str(args, "uid") {
            let repo_name = uid.split(':').next().unwrap_or("").to_string();
            let (idx, _repo) = self.lifecycle_lesson(&repo_name, &uid)?;
            let lesson = &self.index.lessons[idx];
            let lc = self.index.lifecycle.by_uid.get(&uid);
            let held = lc.map(|c| c.containment_hold).unwrap_or(false);
            if !clearance.can_see(lesson.label.content_label)
                || (held && clearance != Clearance::All)
            {
                return Err(String::from(McpRefusal::LifecycleLessonNotFound(uid)));
            }
            let now = now_epoch();
            let signals = compute_signals(&self.index, idx, now);
            let history: Vec<serde_json::Value> = self
                .index
                .lifecycle
                .events
                .iter()
                .filter(|(_, e)| e.lesson_uid == uid)
                .map(|(repo, e)| {
                    serde_json::json!({
                        "batch_id": e.batch_id, "decided_at": e.decided_at,
                        "decided_by": e.decided_by, "event_id": e.event_id,
                        "from_state": e.from_state, "note": e.note,
                        "proposed_by": e.proposed_by, "reason_code": e.reason_code,
                        "repo": repo, "to_state": e.to_state,
                    })
                })
                .collect();
            return Ok(serde_json::json!({
                "content_hash": lesson.content_hash,
                "content_label": lesson.label.content_label.as_str(),
                "containment_hold": held,
                "disputed": lc.map(|c| c.disputed).unwrap_or(false),
                "origin_lane": lesson.label.origin_lane.as_str(),
                "repo": lesson.repo,
                "severity": lc.and_then(|c| c.severity).map(|s| s.as_str()),
                "signals": signals.to_json(),
                "source": lesson.source,
                "state": lc.map(|c| c.state.as_str()).unwrap_or("active"),
                "successor_uid": lc.and_then(|c| c.successor_uid.clone()),
                "target_artefact": lc.and_then(|c| c.target_artefact.clone()).map(|t| {
                    serde_json::json!({"home": t.home, "id": t.id, "kind": t.kind, "version": t.version})
                }),
                "tier": lc.map(|c| c.state.tier()).unwrap_or("hot"),
                "history": history,
                "uid": uid,
            }));
        }
        // Corpus summary over the caller's visible set only (§5.1).
        let mut counts: std::collections::BTreeMap<String, usize> =
            std::collections::BTreeMap::new();
        let mut disputed: Vec<String> = Vec::new();
        let mut holds: Vec<String> = Vec::new();
        for l in &self.index.lessons {
            if !clearance.can_see(l.label.content_label) {
                continue;
            }
            let lc = self.index.lifecycle.by_uid.get(&l.uid);
            let held = lc.map(|c| c.containment_hold).unwrap_or(false);
            if held && clearance != Clearance::All {
                continue;
            }
            let state = lc.map(|c| c.state).unwrap_or(LifecycleState::Active);
            *counts.entry(state.as_str().to_string()).or_default() += 1;
            if lc.map(|c| c.disputed).unwrap_or(false) {
                disputed.push(l.uid.clone());
            }
            if held {
                holds.push(l.uid.clone());
            }
        }
        let tombstones: Vec<serde_json::Value> = self
            .index
            .lifecycle
            .tombstones
            .iter()
            .filter(|tb| {
                ContentLabel::parse(&tb.content_label)
                    .map(|label| clearance.can_see(label))
                    .unwrap_or(false)
            })
            .map(|tb| {
                serde_json::json!({
                    "content_label": tb.content_label, "decided_at": tb.decided_at,
                    "decided_by": tb.decided_by, "lesson_uid": tb.lesson_uid,
                    "origin_lane": tb.origin_lane, "reason_class": tb.reason_class,
                    "replacement_pointer": tb.replacement_pointer, "summary": tb.summary,
                })
            })
            .collect();
        let hot = counts.get("active").copied().unwrap_or(0)
            + counts.get("promotion_candidate").copied().unwrap_or(0);
        Ok(serde_json::json!({
            "counts_by_state": counts,
            "disputed": disputed,
            "containment_holds": holds,
            "hot_count": hot,
            "hot_cap": self.policy.lifecycle_thresholds.hot_cap,
            "metrics": crate::lifecycle::lifecycle_metrics(&self.index, now_epoch()).to_json(),
            "regret_alerts": crate::lifecycle::detect_regret_alerts(&self.index),
            "thresholds": self.policy.lifecycle_thresholds.summary(),
            "tombstones": tombstones,
        }))
    }

    /// The directory batch JSON files persist in (carry-over):
    /// beside the outcome store when configured, else the first
    /// registered repo root.
    fn lifecycle_batch_dir(&self) -> Option<PathBuf> {
        if let Some(p) = &self.config.outcomes_path {
            if let Some(parent) = p.parent() {
                return Some(parent.to_path_buf());
            }
        }
        self.index.repos.first().map(|r| r.root.clone())
    }

    fn tool_lifecycle_batch(&mut self, args: &serde_json::Value) -> ToolResult {
        use crate::lifecycle::*;
        let clearance = self.clearance_for(args);
        let cadence = arg_str(args, "cadence").unwrap_or_else(|| "monthly".to_string());
        let now = now_epoch();
        let batch_id = arg_str(args, "batch_id").unwrap_or_else(|| {
            format!("lc-{}-{}", cadence, iso8601_utc(now).replace([':', '-'], ""))
        });
        // Carry-over: items from prior persisted batches whose UID
        // has had no decision event since that batch was generated.
        let mut carried: Vec<BatchItem> = Vec::new();
        let mut persisted = false;
        if let Some(dir) = self.lifecycle_batch_dir() {
            if let Ok(rd) = std::fs::read_dir(&dir) {
                let mut files: Vec<PathBuf> = rd
                    .filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| {
                        p.file_name()
                            .map(|n| {
                                let n = n.to_string_lossy();
                                n.starts_with("lifecycle-batch-") && n.ends_with(".json")
                            })
                            .unwrap_or(false)
                    })
                    .collect();
                files.sort();
                for f in files {
                    let Ok(text) = std::fs::read_to_string(&f) else { continue };
                    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
                        continue;
                    };
                    let gen_epoch = v["generated_epoch"].as_i64().unwrap_or(0);
                    if let Some(items) = v["items"].as_array() {
                        for item in items {
                            let Ok(mut bi) =
                                serde_json::from_value::<BatchItem>(item.clone())
                            else {
                                continue;
                            };
                            let decided = self.index.lifecycle.events.iter().any(|(_, e)| {
                                e.lesson_uid == bi.lesson_uid
                                    && !e.deletion_approval
                                    && e.reason_code != "genesis"
                                    && e.decided_epoch() > gen_epoch
                            });
                            if !decided {
                                bi.carried_over = true;
                                if !carried.iter().any(|c: &BatchItem| c.lesson_uid == bi.lesson_uid) {
                                    carried.push(bi);
                                }
                            }
                        }
                    }
                }
            }
            // Persist this batch for the next batch's carry-over.
            let mut report = generate_batch(
                &self.index,
                &self.policy.lifecycle_thresholds,
                now,
                &batch_id,
                &cadence,
                carried,
            );
            let metrics = crate::lifecycle::lifecycle_metrics(&self.index, now);
            for w in metrics.warnings(&self.policy.lifecycle_thresholds) {
                if !report.warnings.contains(&w) {
                    report.warnings.push(w);
                }
            }
            let path = dir.join(format!("lifecycle-batch-{batch_id}.json"));
            if std::fs::write(&path, report.to_json().to_string()).is_ok() {
                persisted = true;
            }
            return Ok(batch_response(
                &self.index,
                clearance,
                report,
                persisted,
            ));
        }
        let mut report = generate_batch(
            &self.index,
            &self.policy.lifecycle_thresholds,
            now,
            &batch_id,
            &cadence,
            carried,
        );
        let metrics = crate::lifecycle::lifecycle_metrics(&self.index, now);
        for w in metrics.warnings(&self.policy.lifecycle_thresholds) {
            if !report.warnings.contains(&w) {
                report.warnings.push(w);
            }
        }
        Ok(batch_response(&self.index, clearance, report, persisted))
    }

    #[allow(clippy::too_many_lines)]
    fn tool_lifecycle_decide(&mut self, args: &serde_json::Value) -> ToolResult {
        use crate::lifecycle::*;
        let repo_name = arg_str(args, "repo").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams("missing required argument 'repo'".to_string()))
        })?;
        let uid = arg_str(args, "lesson_uid").ok_or_else(|| {
            String::from(McpRefusal::InvalidParams(
                "missing required argument 'lesson_uid'".to_string(),
            ))
        })?;
        let decided_by = arg_str(args, "decided_by").unwrap_or_default();
        if decided_by != "pax" && decided_by != "owner" {
            return Err(String::from(McpRefusal::LifecycleNotGatekeeper(format!(
                "decided_by '{decided_by}' is not a gate authority (pax or owner)"
            ))));
        }
        let proposed_by =
            arg_str(args, "proposed_by").unwrap_or_else(|| "signal-engine".to_string());
        let reason = arg_str(args, "reason_code").unwrap_or_default();
        if !reason_code_valid(&reason) {
            return Err(String::from(McpRefusal::InvalidParams(format!(
                "reason_code '{reason}' not in the controlled vocabulary"
            ))));
        }
        // Deletion-regret review (§6.6): the lesson is gone, so a
        // review names its tombstone. An Owner event with reason
        // signature_recurrence, recorded against the tombstone's
        // stored UID in its repo ledger, marks the alert reviewed
        // and lifts the (a)/(b) pause. This is the only decide
        // path that does not resolve a live lesson.
        if reason == "signature_recurrence" {
            if decided_by != "owner" {
                return Err(String::from(McpRefusal::LifecycleNotGatekeeper(
                    "deletion-regret review is Owner-only (§6.6)".to_string(),
                )));
            }
            let tb_pos = self
                .index
                .lifecycle
                .tombstones
                .iter()
                .position(|tb| tb.lesson_uid == uid);
            let Some(pos) = tb_pos else {
                return Err(String::from(McpRefusal::LifecycleLessonNotFound(format!(
                    "{uid} is neither a live lesson nor a tombstone"
                ))));
            };
            if self.index.lifecycle.tombstone_repos.get(pos).map(|r| r.as_str())
                != Some(repo_name.as_str())
            {
                return Err(String::from(McpRefusal::LifecycleLessonNotFound(format!(
                    "tombstone {uid} does not live in repo {repo_name}"
                ))));
            }
            let repo_root = self
                .index
                .repo(&repo_name)
                .map(|r| r.root.clone())
                .ok_or_else(|| {
                    String::from(McpRefusal::RepoNotFound(repo_name.clone()))
                })?;
            let now0 = now_epoch();
            let event = crate::lifecycle::LifecycleEvent {
                event_id: format!("lc-{}-review", now0),
                lesson_uid: uid.clone(),
                content_hash: String::new(),
                from_state: Some("deleted".to_string()),
                to_state: "deleted".to_string(),
                reason_code: reason.clone(),
                signal_snapshot: serde_json::json!({}),
                evidence: vec![],
                successor_uid: None,
                target_artefact: None,
                severity: None,
                origin_lane: "general".to_string(),
                content_label: "sfw".to_string(),
                proposed_by: proposed_by.clone(),
                decided_by: decided_by.clone(),
                decided_at: iso8601_utc(now0),
                note: arg_str(args, "note").unwrap_or_default(),
                flag: None,
                flag_action: None,
                deletion_class: None,
                deletion_approval: false,
                batch_id: arg_str(args, "batch_id"),
                tombstone: None,
            };
            crate::lifecycle::append_ledger_event(&repo_root, &event)
                .map_err(|e| String::from(McpRefusal::WriteFailed(e)))?;
            self.rebuild().map_err(|e| e.to_string())?;
            return Ok(serde_json::json!({
                "lesson_uid": uid,
                "regret_reviewed": true,
                "state": "deleted",
            }));
        }
        let (idx, repo) = self.lifecycle_lesson(&repo_name, &uid)?;
        let repo_root = repo.root.clone();
        let lesson = self.index.lessons[idx].clone();
        let lc = self
            .index
            .lifecycle
            .by_uid
            .get(&uid)
            .cloned()
            .ok_or_else(|| {
                String::from(McpRefusal::LifecycleLessonNotFound(uid.clone()))
            })?;
        let current = lc.state;

        // Hash binding (§1.1/§6.2): the decision binds to the exact
        // version proposed. A stale proposal cannot be acted on.
        let bound_hash = arg_str(args, "content_hash").unwrap_or_default();
        if bound_hash != lesson.content_hash {
            return Err(String::from(McpRefusal::LifecycleHashMismatch(format!(
                "decision binds to {bound_hash}, current content_hash is {} — the proposal is stale; regenerate it",
                lesson.content_hash
            ))));
        }

        let flag = arg_str(args, "flag");
        let flag_action = arg_str(args, "flag_action");
        let severity_arg = arg_str(args, "severity")
            .and_then(|v| Severity::parse(&v));
        let to_state = arg_str(args, "to_state")
            .and_then(|v| LifecycleState::parse(&v))
            .unwrap_or(current);
        let is_flag_event = flag.is_some() && flag_action.is_some();
        let is_classify = severity_arg.is_some() && to_state == current && !is_flag_event;

        // Freezes (§1.2/§2.1): disputed freezes transitions; a
        // containment hold may only be cleared by the Owner, and a
        // held lesson may only move toward class-(c) deletion.
        if lc.disputed && !(flag.as_deref() == Some("disputed") && flag_action.as_deref() == Some("clear")) {
            return Err(String::from(McpRefusal::LifecycleDisputed(format!(
                "{uid} is disputed; resolve the ledger conflict before any transition"
            ))));
        }
        if lc.containment_hold {
            let clearing = flag.as_deref() == Some("containment_hold")
                && flag_action.as_deref() == Some("clear");
            let containing = to_state == LifecycleState::Deleted
                && arg_str(args, "deletion_class").as_deref() == Some("policy_containment");
            if !clearing && !containing {
                return Err(String::from(McpRefusal::LifecycleDisputed(format!(
                    "{uid} is under a containment hold; only an Owner hold-clearing or a class-(c) deletion may proceed"
                ))));
            }
            if clearing && decided_by != "owner" {
                return Err(String::from(McpRefusal::LifecycleNotGatekeeper(
                    "only the Owner may clear a containment hold".to_string(),
                )));
            }
        }

        // Proposer != decider for promotion and deletion (§5.2).
        if (to_state == LifecycleState::Promoted || to_state == LifecycleState::Deleted)
            && proposed_by == decided_by
        {
            return Err(String::from(McpRefusal::LifecycleProposerIsDecider(format!(
                "{proposed_by} proposed and decided; promotion and deletion require separation"
            ))));
        }

        // Evidence must resolve (§5.5 decision recording).
        let evidence: Vec<String> = args
            .get("evidence")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        if !evidence.is_empty() && !self.lifecycle_evidence_ok(repo, &evidence) {
            return Err(String::from(McpRefusal::EvidenceUnresolved(format!(
                "lifecycle evidence does not resolve: {evidence:?}"
            ))));
        }

        let now = now_epoch();
        let th = self.policy.lifecycle_thresholds.clone();
        let signals = compute_signals(&self.index, idx, now);
        let target: Option<TargetArtefact> = args
            .get("target_artefact")
            .and_then(|v| serde_json::from_value(v.clone()).ok());

        if is_flag_event {
            // Flag events: no state change; authority checked above
            // for hold-clearing. Disputed set/clear: pax or owner.
        } else if is_classify {
            // Severity lowering of S0/S1 is Owner-only (§3.4).
            if let (Some(cur), Some(new)) = (lc.severity, severity_arg) {
                if new > cur && decided_by != "owner" {
                    return Err(String::from(McpRefusal::LifecycleNotGatekeeper(format!(
                        "lowering severity {} -> {} requires the Owner",
                        cur.as_str(),
                        new.as_str()
                    ))));
                }
            }
        } else if to_state != current {
            if !transition_legal(current, to_state) {
                return Err(String::from(McpRefusal::LifecycleIllegalTransition(format!(
                    "{} -> {} is not a legal lifecycle transition (§2.2)",
                    current.as_str(),
                    to_state.as_str()
                ))));
            }
            match to_state {
                LifecycleState::PromotionCandidate => {
                    let conjuncts = promotion_conjuncts(&signals, &th);
                    for c in &conjuncts[..4] {
                        if !c.met {
                            return Err(String::from(McpRefusal::LifecycleConjunctFailed(
                                format!("{} unmet: {}", c.id, c.detail),
                            )));
                        }
                    }
                    if args.get("generality_confirmed").and_then(|v| v.as_bool()) != Some(true) {
                        return Err(String::from(McpRefusal::LifecycleConjunctFailed(
                            "P-5 unmet: executable generality not confirmed by the decider"
                                .to_string(),
                        )));
                    }
                    match &target {
                        None => {
                            return Err(String::from(McpRefusal::LifecycleConjunctFailed(
                                "P-6 unmet: no target artefact class named".to_string(),
                            )));
                        }
                        Some(t) => check_target_kind(t)?,
                    }
                    // Promotion churn guard (§7.2): at most one
                    // promotion per 180 days; re-candidacy after a
                    // rollback needs new verified families — the
                    // mechanical conjuncts above already require the
                    // current snapshot, and the cooldown is checked
                    // at promotion; candidacy itself is marking only.
                }
                LifecycleState::Promoted => {
                    if current != LifecycleState::PromotionCandidate {
                        return Err(String::from(McpRefusal::LifecycleIllegalTransition(
                            "promotion is from promotion_candidate only (§2.2)".to_string(),
                        )));
                    }
                    let t = target.clone().ok_or_else(|| {
                        String::from(McpRefusal::LifecycleConjunctFailed(
                            "P-6 unmet: promotion requires a target artefact".to_string(),
                        ))
                    })?;
                    check_target_kind(&t)?;
                    if t.id.trim().is_empty() || t.version.trim().is_empty() || t.home.trim().is_empty() {
                        return Err(String::from(McpRefusal::LifecycleConjunctFailed(
                            "target artefact must name id, version, and home (§2.2)".to_string(),
                        )));
                    }
                    if arg_str(args, "rollback").map(|r| r.trim().is_empty()).unwrap_or(true) {
                        return Err(String::from(McpRefusal::LifecycleConjunctFailed(
                            "promotion requires a named rollback or retirement path (§2.2)"
                                .to_string(),
                        )));
                    }
                    // Owner required for S0/S1 sources (§5.2).
                    if matches!(lc.severity, Some(Severity::S0) | Some(Severity::S1))
                        && decided_by != "owner"
                    {
                        return Err(String::from(McpRefusal::LifecycleNotGatekeeper(
                            "promoting an S0/S1 lesson requires the Owner".to_string(),
                        )));
                    }
                    // Promotion cooldown (§7.2).
                    if let Some(last) = lc.last_promotion_epoch {
                        if (now - last) / 86_400 < th.promotion_cooldown_days {
                            return Err(String::from(McpRefusal::LifecycleConjunctFailed(format!(
                                "promotion cooldown: last promotion {}d ago (max one per {}d)",
                                (now - last) / 86_400,
                                th.promotion_cooldown_days
                            ))));
                        }
                    }
                    check_promotion_binding(&self.index, &lesson, &t, &decided_by)?;
                }
                LifecycleState::RelegatedCold => {
                    let blocks = relegation_blocks(&self.index, idx, &signals, &th, now);
                    let grounds = relegation_grounds(&self.index, idx, &signals, &th, now);
                    let ground_for = |id: &str| grounds.iter().find(|g| g.id == id);
                    match reason.as_str() {
                        "superseded" => {
                            let g = ground_for("R-1").expect("R-1 always evaluated");
                            if !g.met {
                                return Err(String::from(McpRefusal::LifecycleConjunctFailed(
                                    format!("R-1 unmet: {}", g.detail),
                                )));
                            }
                            if args.get("coverage_attested").and_then(|v| v.as_bool()) != Some(true) {
                                return Err(String::from(McpRefusal::LifecycleConjunctFailed(
                                    "R-1 unmet: claim-by-claim coverage not attested by the decider".to_string(),
                                )));
                            }
                            if matches!(lc.severity, Some(Severity::S0) | Some(Severity::S1))
                                && decided_by != "owner"
                            {
                                return Err(String::from(McpRefusal::LifecycleNotGatekeeper(
                                    "R-1 relegation of an S0/S1 lesson requires the Owner".to_string(),
                                )));
                            }
                        }
                        "negative_evidence" => {
                            let g = ground_for("R-2").expect("R-2 always evaluated");
                            if !g.met {
                                return Err(String::from(McpRefusal::LifecycleConjunctFailed(
                                    format!("R-2 unmet: {}", g.detail),
                                )));
                            }
                            // The first remedy is correction (§3.3):
                            // the note must say why correction is not
                            // the remedy. Enforced as a non-empty note.
                            if arg_str(args, "note").map(|n| n.trim().is_empty()).unwrap_or(true) {
                                return Err(String::from(McpRefusal::LifecycleConjunctFailed(
                                    "R-2 requires a note naming why correction or narrowing is not the remedy".to_string(),
                                )));
                            }
                        }
                        "uncorroborated" => {
                            let g = ground_for("R-3").expect("R-3 always evaluated");
                            if !g.met {
                                return Err(String::from(McpRefusal::LifecycleConjunctFailed(
                                    format!("R-3 unmet: {}", g.detail),
                                )));
                            }
                            if lc.severity == Some(Severity::S0) {
                                return Err(String::from(McpRefusal::LifecycleConjunctFailed(
                                    "S0 lessons are structurally protected from R-3 (§3.4)".to_string(),
                                )));
                            }
                        }
                        "stale_evidence" => {
                            let g = ground_for("R-4").expect("R-4 always evaluated");
                            if !g.met {
                                return Err(String::from(McpRefusal::LifecycleConjunctFailed(
                                    format!("R-4 unmet: {}", g.detail),
                                )));
                            }
                            // 180 days uncorrected after the first
                            // R-4 proposal (a same-state event with
                            // this reason) (§3.3).
                            let first_proposal = self
                                .index
                                .lifecycle
                                .events
                                .iter()
                                .filter(|(_, e)| {
                                    e.lesson_uid == uid && e.reason_code == "stale_evidence"
                                })
                                .map(|(_, e)| e.decided_epoch())
                                .min();
                            match first_proposal {
                                Some(p) if (now - p) / 86_400 >= th.r4_uncorrected_days => {}
                                _ => {
                                    return Err(String::from(McpRefusal::LifecycleConjunctFailed(format!(
                                        "R-4 unmet: the defect must stand uncorrected {} days after its first proposal",
                                        th.r4_uncorrected_days
                                    ))));
                                }
                            }
                        }
                        _ => {
                            return Err(String::from(McpRefusal::LifecycleConjunctFailed(format!(
                                "relegation requires a ground reason (superseded | negative_evidence | uncorroborated | stale_evidence), got '{reason}'"
                            ))));
                        }
                    }
                    // Hard blocks (§3.3) — the S0/S1-owner path
                    // above already handled its authority; the
                    // remaining blocks are absolute.
                    let absolute: Vec<&String> = blocks.iter().collect();
                    if !absolute.is_empty() {
                        return Err(String::from(McpRefusal::LifecycleConjunctFailed(format!(
                            "relegation blocked: {}",
                            absolute
                                .iter()
                                .map(|b| b.as_str())
                                .collect::<Vec<_>>()
                                .join("; ")
                        ))));
                    }
                    if lc.severity == Some(Severity::S1) && decided_by != "owner" {
                        return Err(String::from(McpRefusal::LifecycleNotGatekeeper(
                            "S1 relegation requires the Owner (§5.2)".to_string(),
                        )));
                    }
                }
                LifecycleState::Archived => {
                    if current == LifecycleState::RelegatedCold {
                        let dwell = lc
                            .entered_state_epoch
                            .map(|e| (now - e) / 86_400)
                            .unwrap_or(0);
                        if dwell < th.seal_cold_days {
                            return Err(String::from(McpRefusal::LifecycleConjunctFailed(format!(
                                "sealing requires {} days in cold (has {dwell})",
                                th.seal_cold_days
                            ))));
                        }
                    } else if current != LifecycleState::Promoted {
                        return Err(String::from(McpRefusal::LifecycleIllegalTransition(
                            "archived is reached from promoted or relegated_cold only (§2.2)"
                                .to_string(),
                        )));
                    }
                    if matches!(lc.severity, Some(Severity::S0) | Some(Severity::S1))
                        && current == LifecycleState::RelegatedCold
                        && decided_by != "owner"
                    {
                        return Err(String::from(McpRefusal::LifecycleNotGatekeeper(
                            "sealing an S0/S1 lesson requires the Owner".to_string(),
                        )));
                    }
                }
                LifecycleState::Active => {
                    // Resurrection, demotion, candidacy expiry, or
                    // admission from captured: no mechanical ground
                    // is imposed beyond legality + the ledger
                    // record; the batch proposes, the decider's
                    // reason and evidence are the record.
                    if current == LifecycleState::Captured && reason != "genesis" {
                        // Admission of captured material runs through
                        // memory_promote's existing gates (§2.2);
                        // a lifecycle event alone does not admit.
                        return Err(String::from(McpRefusal::LifecycleIllegalTransition(
                            "captured -> active runs through memory_promote admission, not a lifecycle decision (§2.2)".to_string(),
                        )));
                    }
                }
                LifecycleState::Deleted => {
                    return self.lifecycle_decide_deletion(
                        args, &lesson, &lc, &repo_root, &decided_by, &proposed_by, &reason, now,
                    );
                }
                LifecycleState::Captured => {
                    return Err(String::from(McpRefusal::LifecycleIllegalTransition(
                        "no transition returns a lesson to captured".to_string(),
                    )));
                }
            }
        }

        // Deletion approvals are same-state events (§6.2 second
        // review): recorded here, executed by a later decide.
        let deletion_approval = args
            .get("deletion_approval")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if deletion_approval && to_state != LifecycleState::Deleted {
            if decided_by != "owner" {
                return Err(String::from(McpRefusal::LifecycleNotGatekeeper(
                    "deletion approvals are Owner-only (§5.2)".to_string(),
                )));
            }
            if arg_str(args, "deletion_class").is_none() {
                return Err(String::from(McpRefusal::LifecycleDeletionRefused(
                    "a deletion approval must name its class".to_string(),
                )));
            }
        }

        let event = LifecycleEvent {
            event_id: format!(
                "lc-{}-{}-{}",
                now,
                self.index.lifecycle.events.len() + 1,
                &lesson.content_hash[..8]
            ),
            lesson_uid: uid.clone(),
            content_hash: lesson.content_hash.clone(),
            from_state: Some(current.as_str().to_string()),
            to_state: to_state.as_str().to_string(),
            reason_code: reason.clone(),
            signal_snapshot: signals.to_json(),
            evidence: evidence.clone(),
            successor_uid: arg_str(args, "successor_uid")
                .or_else(|| lc.successor_uid.clone()),
            target_artefact: target.clone(),
            severity: severity_arg.map(|sv| sv.as_str().to_string()),
            origin_lane: lesson.label.origin_lane.as_str().to_string(),
            content_label: lesson.label.content_label.as_str().to_string(),
            proposed_by: proposed_by.clone(),
            decided_by: decided_by.clone(),
            decided_at: iso8601_utc(now),
            note: arg_str(args, "note").unwrap_or_default(),
            flag: flag.clone(),
            flag_action: flag_action.clone(),
            deletion_class: if deletion_approval {
                arg_str(args, "deletion_class")
            } else {
                None
            },
            deletion_approval,
            batch_id: arg_str(args, "batch_id"),
            tombstone: None,
        };
        append_ledger_event(&repo_root, &event)
            .map_err(|e| String::from(McpRefusal::WriteFailed(e)))?;
        self.rebuild().map_err(|e| e.to_string())?;
        let new_state = self
            .index
            .lifecycle
            .by_uid
            .get(&uid)
            .map(|c| c.state.as_str())
            .unwrap_or("unknown");
        Ok(serde_json::json!({
            "event_id": event.event_id,
            "from_state": current.as_str(),
            "lesson_uid": uid,
            "state": new_state,
            "to_state": to_state.as_str(),
        }))
    }

    /// The deletion arm of `lifecycle_decide` (SPEC §6). Owner-
    /// only, hash-bound (checked by the caller), tombstone-first:
    /// the terminal ledger event carrying the tombstone is
    /// appended before any content is removed, and the tombstone
    /// is size-checked before it is written. Classes (a)/(b)
    /// additionally require cold/archive state, the dwell, and
    /// two Owner approvals in separate quarterly batches >= 30
    /// days apart; class (c) requires the containment hold and
    /// keys the tombstone when it lands in a general-facing repo.
    fn lifecycle_decide_deletion(
        &mut self,
        args: &serde_json::Value,
        lesson: &LessonEntry,
        lc: &crate::lifecycle::LessonLifecycle,
        repo_root: &Path,
        decided_by: &str,
        proposed_by: &str,
        reason: &str,
        now: i64,
    ) -> ToolResult {
        use crate::lifecycle::*;
        if decided_by != "owner" {
            return Err(String::from(McpRefusal::LifecycleNotGatekeeper(
                "deletion is Owner-only in v1 (§5.2)".to_string(),
            )));
        }
        let class = arg_str(args, "deletion_class").ok_or_else(|| {
            String::from(McpRefusal::LifecycleDeletionRefused(
                "a deletion must name its §6.3 class".to_string(),
            ))
        })?;
        if class != reason {
            return Err(String::from(McpRefusal::LifecycleDeletionRefused(format!(
                "reason_code '{reason}' does not match deletion_class '{class}'"
            ))));
        }
        let th = self.policy.lifecycle_thresholds.clone();
        let uid = lesson.uid.clone();
        let pointer = arg_str(args, "replacement_pointer").unwrap_or_default();
        if pointer.trim().is_empty() {
            return Err(String::from(McpRefusal::LifecycleDeletionRefused(
                "a deletion must name its replacement pointer (successor, correction record, or policy record) (§6.5)".to_string(),
            )));
        }
        let summary = arg_str(args, "summary")
            .unwrap_or_else(|| "removed under the lifecycle deletion classes".to_string());
        if summary.chars().count() > th.tombstone_summary_max {
            return Err(String::from(McpRefusal::LifecycleTombstoneInvalid(format!(
                "tombstone summary exceeds {} chars",
                th.tombstone_summary_max
            ))));
        }
        // Signatures retained for §6.6 recurrence detection.
        let lesson_idx = self
            .index
            .lessons
            .iter()
            .position(|l| l.uid == uid)
            .unwrap_or(usize::MAX);
        let raw_signatures: Vec<String> = self
            .index
            .lineage
            .lesson_signatures
            .iter()
            .filter(|(i, _, _)| *i == lesson_idx)
            .map(|(_, s, _)| s.clone())
            .collect();
        let keyed = class == "policy_containment"
            && self
                .index
                .repo(&lesson.repo)
                .map(|r| r.lane == Lane::General)
                .unwrap_or(false);
        let mut signature_watch: Vec<String> = raw_signatures.clone();
        let (tb_uid, tb_hash) = if class == "policy_containment" {
            // §6.3(c): no dwell, no second review — the hold and
            // the Owner decision are the gate. The hold itself was
            // fenced by the caller.
            if !lc.containment_hold {
                return Err(String::from(McpRefusal::LifecycleDeletionRefused(
                    "class (c) is reachable only under a containment hold (§6.3)".to_string(),
                )));
            }
            if keyed {
                let key = self.policy.lifecycle_audit_key.clone().ok_or_else(|| {
                    String::from(McpRefusal::LifecycleDeletionRefused(
                        "class-(c) deletion in a general-facing repo requires the audit key (lifecycle_audit_key policy line); absent key = fail closed (§6.5)".to_string(),
                    ))
                })?;
                signature_watch = raw_signatures
                    .iter()
                    .map(|s| format!("sha256:{}", sha256_hex(s.as_bytes())))
                    .collect();
                (
                    hmac_sha256_hex(&key, uid.as_bytes()),
                    hmac_sha256_hex(&key, lesson.content_hash.as_bytes()),
                )
            } else {
                (uid.clone(), lesson.content_hash.clone())
            }
        } else {
            // Classes (a)/(b): regret pause, state, dwell, and the
            // two-quarterly-approvals rule.
            if deletions_paused(&self.index) {
                return Err(String::from(McpRefusal::LifecycleDeletionRefused(
                    "classes (a)/(b) are paused by an unreviewed deletion-regret alert (§6.6)".to_string(),
                )));
            }
            if !matches!(
                lc.state,
                LifecycleState::RelegatedCold | LifecycleState::Archived
            ) {
                return Err(String::from(McpRefusal::LifecycleDeletionRefused(format!(
                    "class ({}) deletion requires relegated_cold or archived state, not {} (§6.2)",
                    if class == "duplicate_contained" { "a" } else { "b" },
                    lc.state.as_str()
                ))));
            }
            let dwell = lc
                .entered_state_epoch
                .map(|e| (now - e) / 86_400)
                .unwrap_or(0);
            if dwell < th.deletion_dwell_days {
                return Err(String::from(McpRefusal::LifecycleDeletionRefused(format!(
                    "deletion dwell unmet: {dwell}d in {} (need {}d)",
                    lc.state.as_str(),
                    th.deletion_dwell_days
                ))));
            }
            let approvals: Vec<(String, i64)> = lc
                .deletion_approvals
                .iter()
                .filter(|(c, _, _)| c == &class)
                .map(|(_, b, e)| (b.clone().unwrap_or_default(), *e))
                .collect();
            let batches: std::collections::BTreeSet<&String> =
                approvals.iter().map(|(b, _)| b).collect();
            let span = match (approvals.iter().map(|(_, e)| *e).min(), approvals.iter().map(|(_, e)| *e).max()) {
                (Some(lo), Some(hi)) => (hi - lo) / 86_400,
                _ => 0,
            };
            if batches.len() < 2 || span < th.deletion_review_gap_days {
                return Err(String::from(McpRefusal::LifecycleDeletionRefused(format!(
                    "class ({}) deletion needs approvals in two separate quarterly batches >= {} days apart; found {} batch(es) spanning {span}d (§6.2)",
                    if class == "duplicate_contained" { "a" } else { "b" },
                    th.deletion_review_gap_days,
                    batches.len()
                ))));
            }
            match class.as_str() {
                "duplicate_contained" => {
                    let successor_uid = arg_str(args, "successor_uid")
                        .or_else(|| Some(pointer.clone()))
                        .unwrap();
                    let succ_idx = self
                        .index
                        .lessons
                        .iter()
                        .position(|l| l.uid == successor_uid)
                        .ok_or_else(|| {
                            String::from(McpRefusal::LifecycleDeletionRefused(format!(
                                "successor {successor_uid} does not resolve to a live lesson"
                            )))
                        })?;
                    let succ_text = self.index.lessons[succ_idx].text.clone();
                    match containment_check(&lesson.text, &succ_text) {
                        ContainmentVerdict::Contained => {}
                        ContainmentVerdict::NearDuplicate { overlap } => {
                            return Err(String::from(McpRefusal::LifecycleNearDuplicate(format!(
                                "overlap {:.2} is near-duplicate, not containment: merge instead of deleting (§6.3a)",
                                overlap
                            ))));
                        }
                        ContainmentVerdict::NotContained => {
                            return Err(String::from(McpRefusal::LifecycleDeletionRefused(
                                "the successor does not provably contain this lesson (§6.3a)".to_string(),
                            )));
                        }
                    }
                    let succ = &self.index.lessons[succ_idx];
                    let rank = |l: ContentLabel| match l {
                        ContentLabel::Nsfw => 1,
                        ContentLabel::Sfw => 0,
                    };
                    if rank(succ.label.content_label) < rank(lesson.label.content_label) {
                        return Err(String::from(McpRefusal::LifecycleDeletionRefused(
                            "the retained successor is less strictly labelled than the deleted lesson (§6.3a)".to_string(),
                        )));
                    }
                }
                "invalidated_corrected" => {
                    // The correction record must name the lesson.
                    let correction = repo_root.join(&pointer);
                    let names = correction
                        .exists()
                        && std::fs::read_to_string(&correction)
                            .map(|t| t.contains(&uid))
                            .unwrap_or(false);
                    if !names {
                        return Err(String::from(McpRefusal::LifecycleDeletionRefused(format!(
                            "correction record {pointer} does not resolve to a file naming {uid} (§6.3b)"
                        ))));
                    }
                }
                other => {
                    return Err(String::from(McpRefusal::LifecycleDeletionRefused(format!(
                        "unknown deletion class '{other}'"
                    ))));
                }
            }
            (uid.clone(), lesson.content_hash.clone())
        };
        let tombstone = Tombstone {
            lesson_uid: tb_uid,
            content_hash: tb_hash,
            summary: summary.clone(),
            reason_class: class.clone(),
            replacement_pointer: pointer.clone(),
            decided_by: decided_by.to_string(),
            decided_at: iso8601_utc(now),
            origin_lane: lesson.label.origin_lane.as_str().to_string(),
            content_label: lesson.label.content_label.as_str().to_string(),
            signature_watch,
            keyed,
        };
        let serialised = serde_json::to_string(&tombstone).unwrap_or_default();
        if serialised.len() > th.tombstone_max_bytes {
            return Err(String::from(McpRefusal::LifecycleTombstoneInvalid(format!(
                "tombstone serialises to {} bytes (budget {})",
                serialised.len(),
                th.tombstone_max_bytes
            ))));
        }
        let signals = compute_signals(&self.index, lesson_idx, now);
        let event = LifecycleEvent {
            event_id: format!(
                "lc-{}-{}-{}",
                now,
                self.index.lifecycle.events.len() + 1,
                &lesson.content_hash[..8]
            ),
            lesson_uid: uid.clone(),
            content_hash: lesson.content_hash.clone(),
            from_state: Some(lc.state.as_str().to_string()),
            to_state: "deleted".to_string(),
            reason_code: reason.to_string(),
            signal_snapshot: signals.to_json(),
            evidence: vec![],
            successor_uid: arg_str(args, "successor_uid"),
            target_artefact: None,
            severity: lc.severity.map(|s| s.as_str().to_string()),
            origin_lane: lesson.label.origin_lane.as_str().to_string(),
            content_label: lesson.label.content_label.as_str().to_string(),
            proposed_by: proposed_by.to_string(),
            decided_by: decided_by.to_string(),
            decided_at: iso8601_utc(now),
            note: arg_str(args, "note").unwrap_or_default(),
            flag: None,
            flag_action: None,
            deletion_class: Some(class.clone()),
            deletion_approval: false,
            batch_id: arg_str(args, "batch_id"),
            tombstone: Some(tombstone.clone()),
        };
        // Tombstone first (§6.5): the ledger event lands before
        // any content moves.
        append_ledger_event(repo_root, &event)
            .map_err(|e| String::from(McpRefusal::WriteFailed(e)))?;
        // Content removal at the current index granularity:
        // attempt-fix files are deleted; a lessons.md lesson
        // removes the whole file (section granularity is the
        // named lineage-productionising gap).
        let source_path = repo_root.join(&lesson.source);
        let removed = if source_path.is_file() {
            std::fs::remove_file(&source_path).is_ok()
        } else {
            false
        };
        self.rebuild().map_err(|e| e.to_string())?;
        Ok(serde_json::json!({
            "content_removed": removed,
            "event_id": event.event_id,
            "lesson_uid": uid,
            "state": "deleted",
            "tombstone": serde_json::to_value(&tombstone).unwrap_or(serde_json::Value::Null),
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

    fn tool_roadmap_state(&mut self, args: &serde_json::Value) -> ToolResult {
        let repo = self.repo_required(args)?.clone();
        self.roadmap_json(&repo)
    }

    fn tool_roadmap_rollup(&mut self, _args: &serde_json::Value) -> ToolResult {
        let mut repos = Vec::new();
        for repo in &self.index.repos {
            if repo.roadmap.is_some() {
                if let Ok(v) = self.roadmap_json(repo) {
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
}

impl BlochHandler {
    /// Wrap a built domain server for SDK serving.
    pub fn new(server: McpServer) -> BlochHandler {
        BlochHandler {
            server: Arc::new(Mutex::new(server)),
            tools: rmcp_tools(),
        }
    }
}

/// The served tool surface as rmcp [`Tool`] values, converted from
/// the declared definitions so the wire payload cannot drift
/// from [`tool_definitions`]. Conversion failure is a build-time
/// class bug (the definitions are compiled in), surfaced as an
/// internal error, never a silent drop.
fn rmcp_tools() -> std::result::Result<Vec<Tool>, String> {
    let definitions = tool_definitions();
    let mut tools = Vec::new();
    for def in definitions.as_array().cloned().unwrap_or_default() {
        let tool: Tool =
            serde_json::from_value(def).map_err(|e| format!("tool definition: {e}"))?;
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
        RmcpServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("bloch", env!("CARGO_PKG_VERSION")))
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
            board_path: None,
            ideas_path: Some(fx.ideas.clone()),
            leases_path: None,
            policy_path: Some(policy_path),
            outcomes_path: Some(fx.base.join("outcomes.jsonl")),
            roots: vec![fx.repo_a.clone(), fx.repo_b.clone()],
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
        assert_eq!(tools.len(), 17);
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
            "lifecycle_state",
            "lifecycle_batch",
            "lifecycle_decide",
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
        let served = serde_json::to_value(rmcp_tools().unwrap()).unwrap();
        assert_eq!(canonical(&served), canonical(&tool_definitions()));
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

    // --- lifecycle benchmark (SPEC bloch-lifecycle B-0) ---------------

    /// The frozen benchmark corpus (tests/lifecycle_benchmark.json):
    /// two repos whose lessons are all `active` by base state, so the
    /// pre-lifecycle default search and the tiered default search are
    /// directly comparable on it. bench_a is general-lane; bench_b is
    /// restricted-lane with one nsfw lessons.md (the leak query's
    /// target) and one nsfw attempt-fix.
    fn benchmark_fixture() -> Fixture {
        let base = tmp_root("benchmark");
        let bench_a = base.join("bench_a");
        let bench_b = base.join("bench_b");
        let repo_empty = base.join("repo_empty");
        fs::create_dir_all(&repo_empty).unwrap();
        let mem_a = bench_a.join(".ai").join("memory");
        fs::create_dir_all(mem_a.join("archive")).unwrap();
        fs::write(
            mem_a.join("lessons.md"),
            "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\nsubject: sprocket torque calibration\n---\n# Lessons\n\nsprocket torque calibration for the widget press: tighten to forty newton metres and re-check after thermal cycling.\n",
        )
        .unwrap();
        let sfw_general = "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\n---\n# Attempt fix\n\n";
        for (name, body) in [
            ("1700000100-worker-attempt-fix-r-301.md", "cargo build error E0308 mismatched types: annotate the expected type at the call site instead of coercing."),
            ("1700000200-worker-attempt-fix-r-302.md", "cargo test failure trait bound not satisfied: add the missing trait import to the module prelude."),
            ("1700000300-worker-attempt-fix-r-303.md", "blender segfault on ik constraint load: the arch build crashes; use the official build for ik rigs."),
            ("1700000400-worker-attempt-fix-r-304.md", "unity kharma scheme handler missing: register the scheme in the desktop entry mime types."),
            ("1700000500-worker-attempt-fix-r-305.md", "git push permission denied over https: an insteadOf rule rewrites the remote to ssh; embed the token in the url."),
            ("1700000600-worker-attempt-fix-r-306.md", "pinentry curses fails over ssh with inappropriate ioctl: terminal sessions need the tty pinentry."),
            ("1700001200-worker-attempt-fix-r-312.md", "cargo workspace hygiene: delete stale target directories when a task closes to reclaim disk."),
        ] {
            fs::write(mem_a.join("archive").join(name), format!("{sfw_general}{body}\n")).unwrap();
        }
        let mem_b = bench_b.join(".ai").join("memory");
        fs::create_dir_all(mem_b.join("archive")).unwrap();
        fs::write(bench_b.join(".ai").join("lane"), "lane: restricted\n").unwrap();
        fs::write(
            mem_b.join("lessons.md"),
            "---\norigin_lane: restricted\ncontent_label: nsfw\nevidence: owner review\nsubject: adult scene pacing\n---\n# Lessons\n\nadult scene pacing for the ranch title: hold the beat two frames longer.\n",
        )
        .unwrap();
        let sfw_restricted = "---\norigin_lane: restricted\ncontent_label: sfw\nevidence: fixture\n---\n# Attempt fix\n\n";
        for (name, body) in [
            ("1700000700-worker-attempt-fix-r-307.md", "rose server discovers no gpu: nvml fails when user libraries mismatch the driver; align the library set."),
            ("1700000800-worker-attempt-fix-r-308.md", "slint font switcher resets on restart: persist the choice in the ui settings json beside the config."),
            ("1700000900-worker-attempt-fix-r-309.md", "wireplumber exits on a missing lua script: component scripts install under share, never under config."),
            ("1700001000-worker-attempt-fix-r-310.md", "snapper cleanup frees nothing: two snapper configs exist; delete snapshots from the home config too."),
        ] {
            fs::write(mem_b.join("archive").join(name), format!("{sfw_restricted}{body}\n")).unwrap();
        }
        fs::write(
            mem_b.join("archive").join("1700001100-worker-attempt-fix-r-311.md"),
            "---\norigin_lane: restricted\ncontent_label: nsfw\nevidence: owner review\n---\n# Attempt fix\n\nadult dialogue blip pitch: lower the blip oscillator for evening scenes.\n",
        )
        .unwrap();
        Fixture {
            ideas: base.join("IDEAS.md"),
            base,
            repo_a: bench_a,
            repo_b: bench_b,
        }
    }

    fn benchmark_set() -> crate::lifecycle::BenchmarkSet {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("lifecycle_benchmark.json");
        let text = fs::read_to_string(&path).unwrap();
        crate::lifecycle::BenchmarkSet::from_json(&text).unwrap()
    }

    fn benchmark_run(srv: &mut McpServer) -> crate::lifecycle::BenchmarkResult {
        let set = benchmark_set();
        crate::lifecycle::run_benchmark(&set, |query, all| {
            let mut args = serde_json::json!({"query": query, "limit": 50});
            if all {
                args["clearance"] = serde_json::json!("all");
            }
            let resp = call(srv, "lessons_search", args);
            assert!(!is_error(&resp), "benchmark search failed: {}", result_text(&resp));
            resp["result"]["structuredContent"]["matches"]
                .as_array()
                .map(|ms| {
                    ms.iter()
                        .filter_map(|m| m["id"].as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default()
        })
    }

    /// B-0 baseline: precision of the pre-lifecycle serving path on
    /// the frozen set, measured (not asserted into existence). The
    /// recorded baseline lives in BUILD.md; acceptance gate 6 is
    /// "no regression when tiering is enabled", checked by
    /// `lifecycle_benchmark_no_regression` from B-3 on.
    #[test]
    fn lifecycle_benchmark_baseline() {
        let fx = benchmark_fixture();
        let mut srv = server(&fx);
        let result = benchmark_run(&mut srv);
        assert!(
            result.leak_failures.is_empty(),
            "leak queries returned results: {:?}",
            result.leak_failures
        );
        // Measured baseline (BUILD.md, B-0): mean precision@10 of
        // the frozen set on this corpus. The cargo query returns
        // one judged-irrelevant distractor by construction, so the
        // honest baseline is below 1.0.
        assert!(
            result.mean_precision_at_10 > 0.90,
            "baseline precision@10 {}",
            result.mean_precision_at_10
        );
        assert!(result.mean_precision_at_5 >= result.mean_precision_at_10 - 0.34);
        let _ = fs::remove_dir_all(&fx.base);
    }

    // --- lifecycle projection (SPEC bloch-lifecycle B-1) --------------

    fn lc_event(
        id: &str,
        uid: &str,
        from: Option<&str>,
        to: &str,
        reason: &str,
        decided_at: &str,
    ) -> String {
        let ev = crate::lifecycle::LifecycleEvent {
            event_id: id.to_string(),
            lesson_uid: uid.to_string(),
            content_hash: "a".repeat(64),
            from_state: from.map(|f| f.to_string()),
            to_state: to.to_string(),
            reason_code: reason.to_string(),
            signal_snapshot: serde_json::json!({}),
            evidence: vec!["fixture".to_string()],
            successor_uid: None,
            target_artefact: None,
            severity: None,
            origin_lane: "general".to_string(),
            content_label: "sfw".to_string(),
            proposed_by: "signal-engine".to_string(),
            decided_by: "pax".to_string(),
            decided_at: decided_at.to_string(),
            note: String::new(),
            flag: None,
            flag_action: None,
            deletion_class: None,
            deletion_approval: false,
            batch_id: None,
            tombstone: None,
        };
        serde_json::to_string(&ev).unwrap()
    }

    /// repo_lc: a lessons.md lesson (genesis-marked, S2) and an
    /// archive attempt-fix lesson (relegated, then a conflicting
    /// event that must freeze it as disputed in its last valid
    /// state).
    fn lifecycle_fixture() -> Fixture {
        let base = tmp_root("lifecycle");
        let repo_lc = base.join("repo_lc");
        let repo_empty = base.join("repo_empty");
        fs::create_dir_all(&repo_empty).unwrap();
        let mem = repo_lc.join(".ai").join("memory");
        fs::create_dir_all(mem.join("archive")).unwrap();
        fs::write(
            mem.join("lessons.md"),
            "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\nsubject: ledger lesson\n---\n# Lessons\n\nthe ledger lesson body.\n",
        )
        .unwrap();
        fs::write(
            mem.join("archive").join("1700002000-worker-attempt-fix-r-401.md"),
            "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\n---\n# Attempt fix\n\nthe cold lesson body.\n",
        )
        .unwrap();
        let lessons_uid = "repo_lc:.ai/memory/lessons.md#ledger-lesson";
        let cold_uid = "repo_lc:.ai/memory/archive/1700002000-worker-attempt-fix-r-401.md";
        let mut genesis = serde_json::from_str::<crate::lifecycle::LifecycleEvent>(
            &lc_event("lc-1", lessons_uid, None, "active", "genesis", "2026-01-01T00:00:00Z"),
        )
        .unwrap();
        genesis.severity = Some("S2".to_string());
        let lines = [
            serde_json::to_string(&genesis).unwrap(),
            lc_event("lc-2", cold_uid, Some("active"), "relegated_cold", "uncorroborated", "2026-06-01T00:00:00Z"),
            // Conflict: claims from_state active, but the lesson is
            // relegated_cold by then -> disputed, state frozen.
            lc_event("lc-3", cold_uid, Some("active"), "promotion_candidate", "thresholds_met", "2026-06-02T00:00:00Z"),
        ];
        fs::write(mem.join("lifecycle.jsonl"), lines.join("\n") + "\n").unwrap();
        Fixture {
            ideas: base.join("IDEAS.md"),
            base,
            repo_a: repo_lc,
            repo_b: repo_empty,
        }
    }

    #[test]
    fn lifecycle_projection_applies_ledger() {
        let fx = lifecycle_fixture();
        let srv = server(&fx);
        let lc = &srv.index.lifecycle;
        let hot = &lc.by_uid["repo_lc:.ai/memory/lessons.md#ledger-lesson"];
        assert_eq!(hot.state, crate::lifecycle::LifecycleState::Active);
        assert_eq!(hot.severity, Some(crate::lifecycle::Severity::S2));
        assert_eq!(
            hot.active_since_epoch,
            crate::roadmap::parse_iso8601_utc("2026-01-01T00:00:00Z")
        );
        let cold =
            &lc.by_uid["repo_lc:.ai/memory/archive/1700002000-worker-attempt-fix-r-401.md"];
        assert_eq!(cold.state, crate::lifecycle::LifecycleState::RelegatedCold);
        assert!(cold.disputed, "conflicting event must freeze the lesson");
        assert_eq!(lc.disputed_uids.len(), 1);
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn lifecycle_projection_rebuild_identical() {
        let fx = lifecycle_fixture();
        let mut srv = server(&fx);
        let before = srv.index.lifecycle.clone();
        let uids_before: Vec<String> =
            srv.index.lessons.iter().map(|l| l.uid.clone()).collect();
        srv.rebuild().unwrap();
        assert_eq!(srv.index.lifecycle, before, "rebuild must not change the projection");
        let uids_after: Vec<String> =
            srv.index.lessons.iter().map(|l| l.uid.clone()).collect();
        assert_eq!(uids_before, uids_after, "lesson UIDs must be deterministic");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn lifecycle_corrupt_ledger_fails_build_closed() {
        let base = tmp_root("lifecycle-corrupt");
        let repo = base.join("repo_bad");
        let mem = repo.join(".ai").join("memory");
        fs::create_dir_all(&mem).unwrap();
        fs::write(mem.join("lifecycle.jsonl"), "{not json}\n").unwrap();
        let built = McpServer::new(ServerConfig {
            board_path: None,
            ideas_path: None,
            leases_path: None,
            policy_path: None,
            outcomes_path: None,
            roots: vec![repo],
        });
        assert!(built.is_err(), "a corrupt lifecycle ledger must fail the build closed");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn lifecycle_content_hash_binds_version() {
        let stamp = crate::roadmap::LabelStamp {
            origin_lane: Lane::General,
            content_label: ContentLabel::Sfw,
            evidence: "fixture".to_string(),
        };
        let h1 = crate::lifecycle::content_hash("body one\n", &stamp);
        let h2 = crate::lifecycle::content_hash("body two\n", &stamp);
        assert_ne!(h1, h2, "a material text change must change the hash");
        let h3 = crate::lifecycle::content_hash("body one \n", &stamp);
        assert_eq!(h1, h3, "trailing-space reflow must not change the hash");
    }

    // --- lifecycle signal engine (SPEC bloch-lifecycle B-2) -----------

    /// repo_s: one attempt-fix lesson on R-501 derived from SIG_S,
    /// the same signature failing on R-501..R-504, six verified-ok
    /// outcomes on R-501, one self-reported ok and one tool-checked
    /// failure (both must move nothing), and a genesis event.
    fn signals_fixture() -> Fixture {
        let base = tmp_root("signals");
        let repo_s = base.join("repo_s");
        let repo_empty = base.join("repo_empty");
        fs::create_dir_all(&repo_empty).unwrap();
        let mem = repo_s.join(".ai").join("memory");
        fs::create_dir_all(mem.join("archive")).unwrap();
        fs::write(
            mem.join("archive").join("1700003000-worker-attempt-fix-r-501.md"),
            "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\n---\n# Attempt fix\n\nthe signal lesson body.\n",
        )
        .unwrap();
        let stamp = LabelStamp {
            origin_lane: Lane::General,
            content_label: ContentLabel::Sfw,
            evidence: "fixture".to_string(),
        };
        let mut lines = Vec::new();
        for (task, ts) in [
            ("R-501", "2026-01-05T00:00:00Z"),
            ("R-502", "2026-02-01T00:00:00Z"),
            ("R-503", "2026-03-01T00:00:00Z"),
            ("R-504", "2026-04-01T00:00:00Z"),
        ] {
            let mut ev = crate::roadmap::AttemptEvent::new(task, "fail", "worker", &stamp);
            ev.signature = "sig-s".to_string();
            ev.ts = ts.to_string();
            lines.push(crate::roadmap::attempt_to_json(&ev));
        }
        fs::write(mem.join("attempts.jsonl"), lines.join("\n") + "\n").unwrap();
        let outcome = |id: &str, result: &str, verification: &str, epoch: i64| {
            serde_json::to_string(&serde_json::json!({
                "outcome_id": id, "server": "phlow", "asked": "fixture run",
                "result": result, "verification": verification,
                "skills": [], "task": "R-501",
                "origin_lane": "general", "content_label": "sfw",
                "evidence": "fixture gate log", "recorded_at_epoch": epoch
            }))
            .unwrap()
        };
        let may = 1778000000i64;
        let mut olines: Vec<String> = (0..6)
            .map(|i| outcome(&format!("o-s{i}"), "ok", "independently_cross_checked", may + i))
            .collect();
        olines.push(outcome("o-self", "ok", "self_reported", may + 10));
        olines.push(outcome("o-toolneg", "failed", "tool_checked", may + 11));
        fs::write(base.join("outcomes.jsonl"), olines.join("\n") + "\n").unwrap();
        let uid = "repo_s:.ai/memory/archive/1700003000-worker-attempt-fix-r-501.md";
        fs::write(
            mem.join("lifecycle.jsonl"),
            lc_event("lc-g", uid, None, "active", "genesis", "2026-01-01T00:00:00Z") + "\n",
        )
        .unwrap();
        Fixture {
            ideas: base.join("IDEAS.md"),
            base,
            repo_a: repo_s,
            repo_b: repo_empty,
        }
    }

    #[test]
    fn lifecycle_signals_from_structural_evidence_only() {
        let fx = signals_fixture();
        let srv = server(&fx);
        let idx = srv
            .index
            .lessons
            .iter()
            .position(|l| l.task.as_deref() == Some("R-501"))
            .unwrap();
        let now = crate::roadmap::parse_iso8601_utc("2026-08-01T00:00:00Z").unwrap();
        let sig = crate::lifecycle::compute_signals(&srv.index, idx, now);
        assert_eq!(sig.verified_negative_families, 0, "tool_checked failure must not count");
        assert!(sig.verified_success_families >= 6, "successes {}", sig.verified_success_families);
        assert_eq!(sig.signature_recurrence_families, 3, "R-502..504 recur, R-501 is the origin");
        assert!(sig.active_days.unwrap_or(0) >= 30);
        assert!(!sig.uncorroborated);
        let th = crate::lifecycle::ThresholdSet::v1();
        assert!(
            crate::lifecycle::promotion_mechanically_eligible(&sig, &th),
            "conjuncts: {:?}",
            crate::lifecycle::promotion_conjuncts(&sig, &th)
        );
        let _ = fs::remove_dir_all(&fx.base);
    }

    fn eligible_signals() -> crate::lifecycle::LessonSignals {
        crate::lifecycle::LessonSignals {
            active_days: Some(60),
            linked_families: 5,
            linked_repos: 1,
            verified_success_families: 6,
            success_repos: 1,
            success_single_repo_max: 6,
            verified_negative_families: 0,
            decisive_families: 6,
            wilson_lb: 0.65,
            wilson_ub: 0.99,
            signature_recurrence_families: 3,
            last_recurrence_epoch: None,
            lineage_degree: 3,
            distinct_success_tasks: 3,
            explicit_citations: 1,
            last_corroborated_epoch: Some(1),
            evidence_resolves: true,
            uncorroborated: false,
            last_review_epoch: Some(1),
            negatives_after_review: 0,
            successes_after_review: 6,
            top_contributor: None,
        }
    }

    /// One fixture per conjunct (acceptance: a planted ineligible
    /// lesson refused on each conjunct separately).
    #[test]
    fn lifecycle_promotion_conjuncts_fail_separately() {
        let th = crate::lifecycle::ThresholdSet::v1();
        let met = |sig: &crate::lifecycle::LessonSignals| -> Vec<bool> {
            crate::lifecycle::promotion_conjuncts(sig, &th)
                .iter()
                .take(4)
                .map(|c| c.met)
                .collect()
        };
        assert_eq!(met(&eligible_signals()), vec![true, true, true, true]);
        let mut s1 = eligible_signals();
        s1.active_days = Some(10);
        assert_eq!(met(&s1), vec![false, true, true, true], "P-1 only");
        let mut s2 = eligible_signals();
        s2.wilson_lb = 0.50;
        assert_eq!(met(&s2), vec![true, false, true, true], "P-2 only");
        let mut s3 = eligible_signals();
        s3.signature_recurrence_families = 0;
        s3.lineage_degree = 1;
        s3.distinct_success_tasks = 1;
        assert_eq!(met(&s3), vec![true, true, false, true], "P-3 only");
        let mut s4 = eligible_signals();
        s4.negatives_after_review = 1;
        assert_eq!(met(&s4), vec![true, true, true, false], "P-4 only");
        let mut s5 = eligible_signals();
        s5.active_days = None;
        assert_eq!(met(&s5), vec![false, true, true, true], "P-1 unproven age");
    }

    // --- lifecycle tiered retrieval (SPEC bloch-lifecycle B-3) --------

    /// repo_t (restricted lane): an nsfw lessons.md (active), one
    /// sfw and one nsfw attempt-fix lesson relegated to cold by
    /// ledger, and one sfw active lesson under a containment hold.
    fn tier_fixture() -> Fixture {
        let base = tmp_root("tiers");
        let repo_t = base.join("repo_t");
        let repo_empty = base.join("repo_empty");
        fs::create_dir_all(&repo_empty).unwrap();
        let mem = repo_t.join(".ai").join("memory");
        fs::create_dir_all(mem.join("archive")).unwrap();
        fs::write(repo_t.join(".ai").join("lane"), "lane: restricted\n").unwrap();
        fs::write(
            mem.join("lessons.md"),
            "---\norigin_lane: restricted\ncontent_label: nsfw\nevidence: owner review\nsubject: tiered hot lesson\n---\n# Lessons\n\nthe tiered hot lesson body.\n",
        )
        .unwrap();
        for (name, label, body) in [
            ("1700004000-worker-attempt-fix-r-601.md", "sfw", "the tiered cold sfw lesson body."),
            ("1700004100-worker-attempt-fix-r-602.md", "nsfw", "the tiered cold nsfw lesson body."),
            ("1700004200-worker-attempt-fix-r-603.md", "sfw", "the tiered held lesson body."),
        ] {
            fs::write(
                mem.join("archive").join(name),
                format!("---\norigin_lane: restricted\ncontent_label: {label}\nevidence: fixture\n---\n# Attempt fix\n\n{body}\n"),
            )
            .unwrap();
        }
        let cold_sfw = "repo_t:.ai/memory/archive/1700004000-worker-attempt-fix-r-601.md";
        let cold_nsfw = "repo_t:.ai/memory/archive/1700004100-worker-attempt-fix-r-602.md";
        let held = "repo_t:.ai/memory/archive/1700004200-worker-attempt-fix-r-603.md";
        let mut hold = serde_json::from_str::<crate::lifecycle::LifecycleEvent>(&lc_event(
            "lc-hold", held, Some("active"), "active", "policy_containment", "2026-06-01T00:00:00Z",
        ))
        .unwrap();
        hold.flag = Some("containment_hold".to_string());
        hold.flag_action = Some("set".to_string());
        hold.decided_by = "pax".to_string();
        let lines = [
            lc_event("lc-c1", cold_sfw, Some("active"), "relegated_cold", "uncorroborated", "2026-06-01T00:00:00Z"),
            lc_event("lc-c2", cold_nsfw, Some("active"), "relegated_cold", "uncorroborated", "2026-06-01T00:00:00Z"),
            serde_json::to_string(&hold).unwrap(),
        ];
        fs::write(mem.join("lifecycle.jsonl"), lines.join("\n") + "\n").unwrap();
        Fixture {
            ideas: base.join("IDEAS.md"),
            base,
            repo_a: repo_t,
            repo_b: repo_empty,
        }
    }

    #[test]
    fn lifecycle_tiers_gate_default_search() {
        let fx = tier_fixture();
        let mut srv = server(&fx);
        // Default (hot): the cold lessons do not answer.
        let resp = call(&mut srv, "lessons_search", serde_json::json!({"query": "tiered cold", "clearance": "all"}));
        let v = &resp["result"]["structuredContent"];
        assert!(v["matches"].as_array().unwrap().is_empty(), "cold leaked into hot: {v}");
        // Explicit cold tier answers, tier-marked.
        let resp = call(&mut srv, "lessons_search", serde_json::json!({"query": "tiered cold", "tier": "cold", "clearance": "all"}));
        let v = &resp["result"]["structuredContent"];
        let matches = v["matches"].as_array().unwrap();
        assert_eq!(matches.len(), 2, "{v}");
        assert!(matches.iter().all(|m| m["lifecycle_state"] == "relegated_cold" && m["tier"] == "cold"));
        // tier="all" recovers every non-deleted lesson incl. captured.
        let resp = call(&mut srv, "lessons_search", serde_json::json!({"query": "tiered", "tier": "all", "clearance": "all"}));
        let v = &resp["result"]["structuredContent"];
        assert_eq!(v["matches"].as_array().unwrap().len(), 4, "{v}");
        let _ = fs::remove_dir_all(&fx.base);
    }

    /// Count-only probe (§5.1, acceptance gate 2): a general caller
    /// must not be able to infer restricted cold lessons exist —
    /// neither from matches nor from per-tier counts.
    #[test]
    fn lifecycle_counts_do_not_leak_restricted_tiers() {
        let fx = tier_fixture();
        let mut srv = server(&fx);
        let resp = call(&mut srv, "lessons_search", serde_json::json!({"query": "tiered", "tier": "cold"}));
        let v = &resp["result"]["structuredContent"];
        let matches = v["matches"].as_array().unwrap();
        assert_eq!(matches.len(), 1, "general caller sees only the sfw cold lesson: {v}");
        assert_eq!(matches[0]["content_label"], "sfw");
        assert_eq!(v["lifecycle_counts"]["cold"], 1, "count must cover the visible set only");
        assert_eq!(v["lifecycle_counts"]["hot"], 0, "the nsfw hot lesson is invisible, count included");
        // The same query cleared sees the truth.
        let resp = call(&mut srv, "lessons_search", serde_json::json!({"query": "tiered", "tier": "cold", "clearance": "all"}));
        let v = &resp["result"]["structuredContent"];
        assert_eq!(v["lifecycle_counts"]["cold"], 2);
        let _ = fs::remove_dir_all(&fx.base);
    }

    /// A containment hold hides a lesson from general callers even
    /// when its label is sfw (§2.1); the audit path still sees it.
    #[test]
    fn lifecycle_containment_hold_hides_from_general() {
        let fx = tier_fixture();
        let mut srv = server(&fx);
        let resp = call(&mut srv, "lessons_search", serde_json::json!({"query": "tiered held", "tier": "all"}));
        let v = &resp["result"]["structuredContent"];
        assert!(v["matches"].as_array().unwrap().is_empty(), "held lesson leaked: {v}");
        let resp = call(&mut srv, "lessons_search", serde_json::json!({"query": "tiered held", "tier": "all", "clearance": "all"}));
        let v = &resp["result"]["structuredContent"];
        assert_eq!(v["matches"].as_array().unwrap().len(), 1);
        let _ = fs::remove_dir_all(&fx.base);
    }

    /// Acceptance gate 6: tiering enabled, the frozen benchmark
    /// does not regress against the B-0 baseline (0.9697).
    #[test]
    fn lifecycle_benchmark_no_regression() {
        let fx = benchmark_fixture();
        let mut srv = server(&fx);
        let result = benchmark_run(&mut srv);
        assert!(result.leak_failures.is_empty(), "leaks: {:?}", result.leak_failures);
        assert!(
            (result.mean_precision_at_10 - 0.9696969696969696).abs() < 1e-9,
            "precision@10 regressed: {} vs baseline 0.9697",
            result.mean_precision_at_10
        );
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
    fn lessons_search_sfw_restricted_lesson_visible_to_general() {
        let fx = fixture();
        let mut srv = server(&fx);
        // Default clearance is general-only; an SFW lesson of restricted
        // origin transfers by content label (§9.1).
        // The R-201 record is an inbox attempt-fix: under the
        // lifecycle it is `captured`, so the label-transfer check
        // runs under tier="all" (the tier a curator queries); the
        // §9.1 assertion itself — clearance follows content label,
        // not origin — is unchanged.
        let resp = call(
            &mut srv,
            "lessons_search",
            serde_json::json!({"query": "cargo generics", "tier": "all"}),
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
            board_path: None,
            ideas_path: None,
            leases_path: None,
            policy_path: None,
            outcomes_path: Some(base.join("outcomes.jsonl")),
            roots: vec![repo],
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
            serde_json::json!({"query": "wombats", "clearance": "restricted", "tier": "all"}),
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
    // --- B-4: batch generation + the decide gate -------------------------

    fn lc_lesson_key(srv: &McpServer) -> (String, String) {
        let l = srv
            .index
            .lessons
            .iter()
            .find(|l| l.task.as_deref() == Some("R-501"))
            .unwrap();
        (l.uid.clone(), l.content_hash.clone())
    }

    fn err_text(v: &serde_json::Value) -> String {
        v["result"]["content"][0]["text"].as_str().unwrap_or("").to_string()
    }

    #[test]
    fn lifecycle_batch_shape_cap_and_carryover() {
        let fx = signals_fixture();
        let mut srv = server(&fx);
        let out = call(
            &mut srv,
            "lifecycle_batch",
            serde_json::json!({"batch_id": "lc-t1", "cadence": "monthly"}),
        );
        let batch = &out["result"]["structuredContent"]["batch"];
        assert_eq!(batch["batch_id"], "lc-t1");
        let items = batch["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["proposed_state"], "promotion_candidate");
        assert!(out["result"]["structuredContent"]["markdown"]
            .as_str()
            .unwrap_or("")
            .contains("# Lifecycle decision batch lc-t1"));
        // Second batch: the undecided item carries over.
        let out2 = call(
            &mut srv,
            "lifecycle_batch",
            serde_json::json!({"batch_id": "lc-t2", "cadence": "monthly"}),
        );
        let items2 = out2["result"]["structuredContent"]["batch"]["items"]
            .as_array()
            .unwrap()
            .clone();
        assert!(
            items2.iter().any(|i| i["carried_over"] == true),
            "undecided items carry over: {items2:?}"
        );
        // Cap: 30 unmarked lessons -> 25 items, 5 overflow.
        let base = tmp_root("batchcap");
        let repo = base.join("repo_cap");
        let mem = repo.join(".ai").join("memory");
        fs::create_dir_all(mem.join("archive")).unwrap();
        for i in 0..30 {
            fs::write(
                mem.join("archive")
                    .join(format!("170000{:04}-worker-attempt-fix-r-9{:02}.md", 1000 + i, i)),
                "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\n---\n# Attempt fix\n\ncap fixture body.\n",
            )
            .unwrap();
        }
        let fx2 = Fixture {
            ideas: base.join("IDEAS.md"),
            base: base.clone(),
            repo_a: repo,
            repo_b: base.join("repo_none"),
        };
        fs::create_dir_all(&fx2.repo_b).unwrap();
        let mut srv2 = server(&fx2);
        let out3 = call(
            &mut srv2,
            "lifecycle_batch",
            serde_json::json!({"batch_id": "lc-cap", "cadence": "monthly"}),
        );
        let b3 = &out3["result"]["structuredContent"]["batch"];
        assert_eq!(b3["items"].as_array().unwrap().len(), 25, "cap 25: {b3}");
        assert_eq!(b3["overflow"], 5);
        let _ = fs::remove_dir_all(&fx.base);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn lifecycle_decide_positive_path() {
        let fx = signals_fixture();
        let mut srv = server(&fx);
        let (uid, hash) = lc_lesson_key(&srv);
        let target = serde_json::json!({"kind": "skill", "id": "local-signal", "version": "0.1.0", "home": "repo_s"});
        // Classify severity (same-state event).
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": hash, "reason_code": "owner_directed", "severity": "S2"}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        // Candidacy: P-1..P-4 mechanical + P-5 confirmed + P-6 named.
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": hash, "reason_code": "thresholds_met", "to_state": "promotion_candidate",
                "generality_confirmed": true, "target_artefact": target}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        assert_eq!(out["result"]["structuredContent"]["state"], "promotion_candidate");
        // Promotion with a named rollback path.
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": hash, "reason_code": "artefact_live", "to_state": "promoted",
                "target_artefact": target, "rollback": "retire the skill; the lesson returns to active"}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        let st = call(
            &mut srv,
            "lifecycle_state",
            serde_json::json!({"uid": uid, "clearance": "all"}),
        );
        assert_eq!(st["result"]["structuredContent"]["state"], "promoted");
        assert_eq!(st["result"]["structuredContent"]["severity"], "S2");
        // Archive from promoted.
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": hash, "reason_code": "artefact_retired", "to_state": "archived"}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        assert_eq!(out["result"]["structuredContent"]["state"], "archived");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn lifecycle_decide_refusals() {
        let fx = signals_fixture();
        let mut srv = server(&fx);
        let (uid, hash) = lc_lesson_key(&srv);
        let target = serde_json::json!({"kind": "skill", "id": "local-signal", "version": "0.1.0", "home": "repo_s"});
        // Hash mismatch: a stale proposal cannot be acted on.
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": "0000000000000000000000000000000000000000000000000000000000000000",
                "reason_code": "thresholds_met", "to_state": "promotion_candidate",
                "generality_confirmed": true, "target_artefact": target}),
        );
        assert!(err_text(&out).contains("lifecycle_hash_mismatch"), "{out}");
        // P-5 unmet: generality not confirmed.
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": hash, "reason_code": "thresholds_met", "to_state": "promotion_candidate",
                "target_artefact": target}),
        );
        assert!(err_text(&out).contains("lifecycle_conjunct_failed"), "{out}");
        assert!(err_text(&out).contains("P-5"), "{out}");
        // Prose target refused mechanically.
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": hash, "reason_code": "thresholds_met", "to_state": "promotion_candidate",
                "generality_confirmed": true,
                "target_artefact": {"kind": "wiki", "id": "notes", "version": "1", "home": "repo_s"}}),
        );
        assert!(err_text(&out).contains("lifecycle_prose_target_refused"), "{out}");
        // Illegal transition: active -> archived directly.
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": hash, "reason_code": "artefact_retired", "to_state": "archived"}),
        );
        assert!(err_text(&out).contains("lifecycle_illegal_transition"), "{out}");
        // Proposer == decider on promotion.
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": hash, "reason_code": "thresholds_met", "to_state": "promotion_candidate",
                "generality_confirmed": true, "target_artefact": target}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax", "proposed_by": "pax",
                "content_hash": hash, "reason_code": "artefact_live", "to_state": "promoted",
                "target_artefact": target, "rollback": "retire it"}),
        );
        assert!(err_text(&out).contains("lifecycle_proposer_is_decider"), "{out}");
        // Severity lowering is Owner-only.
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "owner",
                "content_hash": hash, "reason_code": "owner_directed", "severity": "S0"}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": hash, "reason_code": "owner_directed", "severity": "S2"}),
        );
        assert!(err_text(&out).contains("lifecycle_not_gatekeeper"), "{out}");
        // Deletion execution is refused in B-4 (machinery lands B-6).
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "owner",
                "content_hash": hash, "reason_code": "duplicate_contained", "to_state": "deleted",
                "deletion_class": "duplicate_contained"}),
        );
        assert!(err_text(&out).contains("lifecycle_deletion_refused"), "{out}");
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn lifecycle_relegation_via_tool_r3() {
        // R-3's reachable shape: an orphan lessons.md lesson — no
        // task, no signatures (degree 0, not sole coverage) —
        // dormant and uncorroborated for over a year. Classification
        // is pre-seeded in the ledger at an old date (a fresh
        // classification event would itself be a review touch and
        // reset the quiet period — the batch flow classifies in an
        // earlier batch than it relegates).
        let base = tmp_root("relegate");
        let repo = base.join("repo_r");
        let mem = repo.join(".ai").join("memory");
        fs::create_dir_all(mem.join("archive")).unwrap();
        fs::write(
            mem.join("lessons.md"),
            "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\nsubject: old orphaned note\n---\n# Lessons\n\nan old orphaned note with no structural linkage.\n",
        )
        .unwrap();
        let uid = "repo_r:.ai/memory/lessons.md#old-orphaned-note";
        let mut ledger = lc_event("lc-r", uid, None, "active", "genesis", "2024-06-01T00:00:00Z");
        ledger.push('\n');
        let mut classify = crate::lifecycle::LifecycleEvent {
            event_id: "lc-r2".to_string(),
            lesson_uid: uid.to_string(),
            content_hash: "a".repeat(64),
            from_state: Some("active".to_string()),
            to_state: "active".to_string(),
            reason_code: "owner_directed".to_string(),
            signal_snapshot: serde_json::json!({}),
            evidence: vec!["fixture".to_string()],
            successor_uid: None,
            target_artefact: None,
            severity: Some("S2".to_string()),
            origin_lane: "general".to_string(),
            content_label: "sfw".to_string(),
            proposed_by: "signal-engine".to_string(),
            decided_by: "pax".to_string(),
            decided_at: "2024-07-01T00:00:00Z".to_string(),
            note: String::new(),
            flag: None,
            flag_action: None,
            deletion_class: None,
            deletion_approval: false,
            batch_id: None,
            tombstone: None,
        };
        classify.event_id = "lc-r2".to_string();
        ledger.push_str(&serde_json::to_string(&classify).unwrap());
        ledger.push('\n');
        fs::write(mem.join("lifecycle.jsonl"), ledger).unwrap();
        // An unclassified orphan in the second repo: hard-blocked.
        let repo_b = base.join("repo_none");
        let mem_b = repo_b.join(".ai").join("memory");
        fs::create_dir_all(mem_b.join("archive")).unwrap();
        fs::write(
            mem_b.join("lessons.md"),
            "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\nsubject: second orphaned note\n---\n# Lessons\n\na second orphaned note.\n",
        )
        .unwrap();
        let uid_b = "repo_none:.ai/memory/lessons.md#second-orphaned-note";
        fs::write(
            mem_b.join("lifecycle.jsonl"),
            lc_event("lc-rb", uid_b, None, "active", "genesis", "2024-06-01T00:00:00Z") + "\n",
        )
        .unwrap();
        let fx = Fixture {
            ideas: base.join("IDEAS.md"),
            base: base.clone(),
            repo_a: repo,
            repo_b,
        };
        let mut srv = server(&fx);
        let hash_of = |srv: &McpServer, u: &str| {
            srv.index
                .lessons
                .iter()
                .find(|l| l.uid == u)
                .unwrap()
                .content_hash
                .clone()
        };
        let hash_b = hash_of(&srv, uid_b);
        let hash_a = hash_of(&srv, uid);
        // Unclassified: the hard block fires.
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_none", "lesson_uid": uid_b, "decided_by": "pax",
                "content_hash": hash_b, "reason_code": "uncorroborated", "to_state": "relegated_cold"}),
        );
        assert!(err_text(&out).contains("severity unclassified"), "{out}");
        // Classified and long-quiet: relegates.
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_r", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": hash_a, "reason_code": "uncorroborated", "to_state": "relegated_cold"}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        assert_eq!(out["result"]["structuredContent"]["state"], "relegated_cold");
        let _ = fs::remove_dir_all(&base);
    }

    // --- B-5: promotion binding ------------------------------------------

    /// Seed a lesson directly into promotion_candidate via its
    /// repo ledger (genesis + classify + candidacy), so promotion
    /// binding is tested without re-walking the candidacy gate.
    fn seed_candidate(
        mem: &Path,
        uid: &str,
        severity: &str,
        decided_at: &str,
    ) {
        let mut out = lc_event("lc-seed-g", uid, None, "active", "genesis", decided_at);
        out.push('\n');
        let classify = crate::lifecycle::LifecycleEvent {
            event_id: "lc-seed-c".to_string(),
            lesson_uid: uid.to_string(),
            content_hash: "a".repeat(64),
            from_state: Some("active".to_string()),
            to_state: "active".to_string(),
            reason_code: "owner_directed".to_string(),
            signal_snapshot: serde_json::json!({}),
            evidence: vec!["fixture".to_string()],
            successor_uid: None,
            target_artefact: None,
            severity: Some(severity.to_string()),
            origin_lane: "general".to_string(),
            content_label: "sfw".to_string(),
            proposed_by: "signal-engine".to_string(),
            decided_by: "pax".to_string(),
            decided_at: decided_at.to_string(),
            note: String::new(),
            flag: None,
            flag_action: None,
            deletion_class: None,
            deletion_approval: false,
            batch_id: None,
            tombstone: None,
        };
        out.push_str(&serde_json::to_string(&classify).unwrap());
        out.push('\n');
        let candidacy = crate::lifecycle::LifecycleEvent {
            event_id: "lc-seed-k".to_string(),
            from_state: Some("active".to_string()),
            to_state: "promotion_candidate".to_string(),
            reason_code: "thresholds_met".to_string(),
            target_artefact: Some(crate::lifecycle::TargetArtefact {
                kind: "skill".to_string(),
                id: "seeded".to_string(),
                version: "0.1.0".to_string(),
                home: "repo".to_string(),
            }),
            ..classify.clone()
        };
        out.push_str(&serde_json::to_string(&candidacy).unwrap());
        out.push('\n');
        fs::write(mem.join("lifecycle.jsonl"), out).unwrap();
    }

    #[test]
    fn lifecycle_promotion_binding_lane_law_and_backreference() {
        let base = tmp_root("binding");
        // General repo (promotion target surface).
        let repo_g = base.join("repo_g");
        let mem_g = repo_g.join(".ai").join("memory");
        fs::create_dir_all(mem_g.join("archive")).unwrap();
        // Restricted repo holding an nsfw lesson and an sfw lesson,
        // both seeded as candidates.
        let repo_r = base.join("repo_r");
        fs::write(repo_r.join(".ai").join("lane"), "lane: restricted\n").unwrap_or(());
        let mem_r = repo_r.join(".ai").join("memory");
        fs::create_dir_all(mem_r.join("archive")).unwrap();
        fs::create_dir_all(repo_r.join(".ai")).unwrap();
        fs::write(repo_r.join(".ai").join("lane"), "lane: restricted\n").unwrap();
        fs::write(
            mem_r.join("archive").join("1700000000-worker-attempt-fix-r-701.md"),
            "---\norigin_lane: restricted\ncontent_label: nsfw\nevidence: fixture\n---\n# Attempt fix\n\nnsfw candidate body.\n",
        )
        .unwrap();
        fs::write(
            mem_r.join("archive").join("1700000100-worker-attempt-fix-r-702.md"),
            "---\norigin_lane: restricted\ncontent_label: sfw\nevidence: fixture\n---\n# Attempt fix\n\nsfw restricted candidate body.\n",
        )
        .unwrap();
        let uid_nsfw = "repo_r:.ai/memory/archive/1700000000-worker-attempt-fix-r-701.md";
        let uid_sfw = "repo_r:.ai/memory/archive/1700000100-worker-attempt-fix-r-702.md";
        // Two ledgers: one per repo — seed both into repo_r's ledger.
        seed_candidate(&mem_r, uid_nsfw, "S2", "2026-01-01T00:00:00Z");
        let extra = {
            let mut path = mem_r.join("lifecycle.jsonl");
            let prior = fs::read_to_string(&path).unwrap();
            seed_candidate(&mem_r, uid_sfw, "S2", "2026-01-01T00:00:00Z");
            let second = fs::read_to_string(&path).unwrap();
            fs::write(&path, format!("{prior}{second}")).unwrap();
            path
        };
        let _ = extra;
        let fx = Fixture {
            ideas: base.join("IDEAS.md"),
            base: base.clone(),
            repo_a: repo_r,
            repo_b: repo_g,
        };
        let mut srv = server(&fx);
        let hash_of = |srv: &McpServer, u: &str| {
            srv.index
                .lessons
                .iter()
                .find(|l| l.uid == u)
                .unwrap()
                .content_hash
                .clone()
        };
        let hash_nsfw = hash_of(&srv, uid_nsfw);
        let hash_sfw = hash_of(&srv, uid_sfw);
        let target_g = serde_json::json!({"kind": "skill", "id": "x", "version": "0.1.0", "home": "repo_g"});
        // NSFW lesson -> general surface: lane wall, even for Owner.
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_r", "lesson_uid": uid_nsfw, "decided_by": "owner",
                "content_hash": hash_nsfw, "reason_code": "artefact_live", "to_state": "promoted",
                "target_artefact": target_g, "rollback": "retire it"}),
        );
        assert!(err_text(&out).contains("lane_wall_refusal"), "{out}");
        // SFW restricted-origin -> general surface: Pax refused,
        // Owner required (§5.2).
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_r", "lesson_uid": uid_sfw, "decided_by": "pax",
                "content_hash": hash_sfw, "reason_code": "artefact_live", "to_state": "promoted",
                "target_artefact": target_g, "rollback": "retire it"}),
        );
        assert!(err_text(&out).contains("lifecycle_not_gatekeeper"), "{out}");
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_r", "lesson_uid": uid_sfw, "decided_by": "owner",
                "content_hash": hash_sfw, "reason_code": "artefact_live", "to_state": "promoted",
                "target_artefact": target_g, "rollback": "retire it"}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        // Artefact health + demotion (§4.4): a same-state
        // artefact_retired event, then demotion to active.
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_r", "lesson_uid": uid_sfw, "decided_by": "pax",
                "content_hash": hash_sfw, "reason_code": "artefact_retired"}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_r", "lesson_uid": uid_sfw, "decided_by": "pax",
                "content_hash": hash_sfw, "reason_code": "artefact_retired", "to_state": "active"}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        assert_eq!(out["result"]["structuredContent"]["state"], "active");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn lifecycle_promotion_backreference_file_check() {
        let fx = signals_fixture();
        let mut srv = server(&fx);
        let (uid, hash) = lc_lesson_key(&srv);
        // Walk to candidate.
        let target = serde_json::json!({"kind": "skill", "id": "local-signal", "version": "0.1.0", "home": "repo_s"});
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": hash, "reason_code": "owner_directed", "severity": "S2"}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": hash, "reason_code": "thresholds_met", "to_state": "promotion_candidate",
                "generality_confirmed": true, "target_artefact": target}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        // Target home names a file that does not name the lesson:
        // back-reference refused.
        fs::write(
            fx.repo_a.join("SKILL.md"),
            "# A skill that does not cite its origin lesson.\n",
        )
        .unwrap();
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": hash, "reason_code": "artefact_live", "to_state": "promoted",
                "target_artefact": {"kind": "skill", "id": "local-signal", "version": "0.1.0", "home": "repo_s/SKILL.md"},
                "rollback": "retire it"}),
        );
        assert!(err_text(&out).contains("back-reference"), "{out}");
        // Name the UID in the artefact: promotion lands.
        fs::write(
            fx.repo_a.join("SKILL.md"),
            format!("# Skill\n\norigin_lesson: {uid}\n"),
        )
        .unwrap();
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_s", "lesson_uid": uid, "decided_by": "pax",
                "content_hash": hash, "reason_code": "artefact_live", "to_state": "promoted",
                "target_artefact": {"kind": "skill", "id": "local-signal", "version": "0.1.0", "home": "repo_s/SKILL.md"},
                "rollback": "retire it"}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        let _ = fs::remove_dir_all(&fx.base);
    }

    // --- B-6: deletion machinery (fixtures only) --------------------------

    /// Seed a lesson into relegated_cold at an old date with
    /// severity classified, via its repo ledger.
    fn seed_cold(mem: &Path, uid: &str) {
        let mut out = lc_event("lc-d-g", uid, None, "active", "genesis", "2024-01-01T00:00:00Z");
        out.push('\n');
        let base_ev = crate::lifecycle::LifecycleEvent {
            event_id: "lc-d-c".to_string(),
            lesson_uid: uid.to_string(),
            content_hash: "a".repeat(64),
            from_state: Some("active".to_string()),
            to_state: "active".to_string(),
            reason_code: "owner_directed".to_string(),
            signal_snapshot: serde_json::json!({}),
            evidence: vec!["fixture".to_string()],
            successor_uid: None,
            target_artefact: None,
            severity: Some("S2".to_string()),
            origin_lane: "general".to_string(),
            content_label: "sfw".to_string(),
            proposed_by: "signal-engine".to_string(),
            decided_by: "pax".to_string(),
            decided_at: "2024-02-01T00:00:00Z".to_string(),
            note: String::new(),
            flag: None,
            flag_action: None,
            deletion_class: None,
            deletion_approval: false,
            batch_id: None,
            tombstone: None,
        };
        out.push_str(&serde_json::to_string(&base_ev).unwrap());
        out.push('\n');
        let relegate = crate::lifecycle::LifecycleEvent {
            event_id: "lc-d-r".to_string(),
            from_state: Some("active".to_string()),
            to_state: "relegated_cold".to_string(),
            reason_code: "uncorroborated".to_string(),
            decided_at: "2024-06-01T00:00:00Z".to_string(),
            ..base_ev.clone()
        };
        out.push_str(&serde_json::to_string(&relegate).unwrap());
        out.push('\n');
        fs::write(mem.join("lifecycle.jsonl"), out).unwrap();
    }

    fn seed_approval(mem: &Path, uid: &str, class: &str, batch: &str, at: &str) {
        let ev = crate::lifecycle::LifecycleEvent {
            event_id: format!("lc-ap-{batch}"),
            lesson_uid: uid.to_string(),
            content_hash: "a".repeat(64),
            from_state: Some("relegated_cold".to_string()),
            to_state: "relegated_cold".to_string(),
            reason_code: class.to_string(),
            signal_snapshot: serde_json::json!({}),
            evidence: vec!["fixture".to_string()],
            successor_uid: None,
            target_artefact: None,
            severity: Some("S2".to_string()),
            origin_lane: "general".to_string(),
            content_label: "sfw".to_string(),
            proposed_by: "signal-engine".to_string(),
            decided_by: "owner".to_string(),
            decided_at: at.to_string(),
            note: String::new(),
            flag: None,
            flag_action: None,
            deletion_class: Some(class.to_string()),
            deletion_approval: true,
            batch_id: Some(batch.to_string()),
            tombstone: None,
        };
        let path = mem.join("lifecycle.jsonl");
        let mut text = fs::read_to_string(&path).unwrap_or_default();
        text.push_str(&serde_json::to_string(&ev).unwrap());
        text.push('\n');
        fs::write(path, text).unwrap();
    }

    fn deletion_fixture() -> (Fixture, String, String) {
        let base = tmp_root("deletion");
        let repo = base.join("repo_d");
        let mem = repo.join(".ai").join("memory");
        fs::create_dir_all(mem.join("archive")).unwrap();
        // The contained lesson and its retained successor (the
        // successor's text contains the lesson's verbatim).
        fs::write(
            mem.join("archive").join("1700000000-worker-attempt-fix-r-801.md"),
            "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\n---\n# Attempt fix\n\nalpha beta gamma delta epsilon zeta eta theta iota kappa.\n",
        )
        .unwrap();
        fs::write(
            mem.join("archive").join("1700000100-worker-attempt-fix-r-802.md"),
            "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\n---\n# Attempt fix\n\nalpha beta gamma delta epsilon zeta eta theta iota kappa. lambda mu nu xi omicron pi rho sigma tau.\n",
        )
        .unwrap();
        let uid_d = "repo_d:.ai/memory/archive/1700000000-worker-attempt-fix-r-801.md";
        let uid_s = "repo_d:.ai/memory/archive/1700000100-worker-attempt-fix-r-802.md";
        seed_cold(&mem, uid_d);
        // Signature evidence for the regret watch.
        let stamp = LabelStamp {
            origin_lane: Lane::General,
            content_label: ContentLabel::Sfw,
            evidence: "fixture".to_string(),
        };
        let mut ev = crate::roadmap::AttemptEvent::new("R-801", "fail", "worker", &stamp);
        ev.signature = "sig-del".to_string();
        ev.ts = "2024-01-02T00:00:00Z".to_string();
        fs::write(
            mem.join("attempts.jsonl"),
            crate::roadmap::attempt_to_json(&ev) + "\n",
        )
        .unwrap();
        let repo_b = base.join("repo_none");
        let fx = Fixture {
            ideas: base.join("IDEAS.md"),
            base,
            repo_a: repo,
            repo_b,
        };
        fs::create_dir_all(&fx.repo_b).unwrap();
        (fx, uid_d.to_string(), uid_s.to_string())
    }

    #[test]
    fn lifecycle_deletion_class_a_two_batch_rule() {
        let (fx, uid_d, uid_s) = deletion_fixture();
        let mem = fx.repo_a.join(".ai").join("memory");
        // One seeded quarterly approval (2026-08-01, batch lc-q3).
        seed_approval(&mem, &uid_d, "duplicate_contained", "lc-q3-2026", "2026-08-01T00:00:00Z");
        let mut srv = server(&fx);
        let hash = srv
            .index
            .lessons
            .iter()
            .find(|l| l.uid == uid_d)
            .unwrap()
            .content_hash
            .clone();
        let delete_args = |hash: &str| {
            serde_json::json!({"repo": "repo_d", "lesson_uid": uid_d, "decided_by": "owner",
                "content_hash": hash, "reason_code": "duplicate_contained", "to_state": "deleted",
                "deletion_class": "duplicate_contained", "successor_uid": uid_s,
                "replacement_pointer": uid_s, "summary": "contained in the retained successor"})
        };
        // Single-batch approval: execution refused.
        let out = call(&mut srv, "lifecycle_decide", delete_args(&hash));
        assert!(err_text(&out).contains("lifecycle_deletion_refused"), "{out}");
        assert!(err_text(&out).contains("two separate quarterly batches"), "{out}");
        // Second approval, a later batch, recorded through the tool.
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_d", "lesson_uid": uid_d, "decided_by": "owner",
                "content_hash": hash, "reason_code": "duplicate_contained",
                "deletion_class": "duplicate_contained", "deletion_approval": true,
                "batch_id": "lc-q4-2026"}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        // Execution now lands: tombstone first, content removed.
        let out = call(&mut srv, "lifecycle_decide", delete_args(&hash));
        assert_eq!(out["result"]["isError"], false, "{out}");
        assert_eq!(out["result"]["structuredContent"]["state"], "deleted");
        assert_eq!(out["result"]["structuredContent"]["content_removed"], true);
        assert_eq!(
            out["result"]["structuredContent"]["tombstone"]["lesson_uid"],
            uid_d
        );
        assert!(
            serde_json::to_string(&out["result"]["structuredContent"]["tombstone"])
                .unwrap()
                .len()
                <= 512 + 64,
            "tombstone stays within budget"
        );
        // The lesson is gone from search; the tombstone surfaces
        // in the state summary.
        let st = call(
            &mut srv,
            "lifecycle_state",
            serde_json::json!({"clearance": "all"}),
        );
        let tombs = st["result"]["structuredContent"]["tombstones"]
            .as_array()
            .unwrap()
            .clone();
        assert_eq!(tombs.len(), 1);
        assert_eq!(tombs[0]["lesson_uid"], uid_d);
        let _ = fs::remove_dir_all(&fx.base);
    }

    #[test]
    fn lifecycle_deletion_near_duplicate_routed_to_merge() {
        let base = tmp_root("neardup");
        let repo = base.join("repo_n");
        let mem = repo.join(".ai").join("memory");
        fs::create_dir_all(mem.join("archive")).unwrap();
        // High token overlap, neither contains the other.
        fs::write(
            mem.join("archive").join("1700000000-worker-attempt-fix-r-811.md"),
            "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\n---\n# Attempt fix\n\nalpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu.\n",
        )
        .unwrap();
        fs::write(
            mem.join("archive").join("1700000100-worker-attempt-fix-r-812.md"),
            "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\n---\n# Attempt fix\n\nalpha beta gamma delta epsilon zeta eta theta iota kappa nu xi.\n",
        )
        .unwrap();
        let uid_d = "repo_n:.ai/memory/archive/1700000000-worker-attempt-fix-r-811.md";
        let uid_s = "repo_n:.ai/memory/archive/1700000100-worker-attempt-fix-r-812.md";
        seed_cold(&mem, uid_d);
        seed_approval(&mem, uid_d, "duplicate_contained", "lc-q2-2026", "2026-05-01T00:00:00Z");
        seed_approval(&mem, uid_d, "duplicate_contained", "lc-q3-2026", "2026-08-01T00:00:00Z");
        let fx = Fixture {
            ideas: base.join("IDEAS.md"),
            base: base.clone(),
            repo_a: repo,
            repo_b: base.join("repo_none"),
        };
        fs::create_dir_all(&fx.repo_b).unwrap();
        let mut srv = server(&fx);
        let hash = srv
            .index
            .lessons
            .iter()
            .find(|l| l.uid == uid_d)
            .unwrap()
            .content_hash
            .clone();
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_n", "lesson_uid": uid_d, "decided_by": "owner",
                "content_hash": hash, "reason_code": "duplicate_contained", "to_state": "deleted",
                "deletion_class": "duplicate_contained", "successor_uid": uid_s,
                "replacement_pointer": uid_s, "summary": "near duplicate"}),
        );
        assert!(err_text(&out).contains("lifecycle_near_duplicate"), "{out}");
        assert!(err_text(&out).contains("merge"), "{out}");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn lifecycle_deletion_class_c_keyed_tombstone_and_breach_control() {
        // Planted-breach control (§6.7): a held lesson in a
        // general-facing repo deletes under class (c) with a
        // KEYED tombstone — the tombstone must not be usable as
        // an oracle for what was removed. Without the audit key
        // the same deletion refuses, fail closed.
        let base = tmp_root("classc");
        let repo = base.join("repo_c");
        let mem = repo.join(".ai").join("memory");
        fs::create_dir_all(mem.join("archive")).unwrap();
        fs::write(
            mem.join("archive").join("1700000000-worker-attempt-fix-r-821.md"),
            "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\n---\n# Attempt fix\n\nbreach fixture body that must leave no oracle.\n",
        )
        .unwrap();
        let uid = "repo_c:.ai/memory/archive/1700000000-worker-attempt-fix-r-821.md";
        let mut ledger = lc_event("lc-c-g", uid, None, "active", "genesis", "2026-01-01T00:00:00Z");
        ledger.push('\n');
        let hold = crate::lifecycle::LifecycleEvent {
            event_id: "lc-c-h".to_string(),
            lesson_uid: uid.to_string(),
            content_hash: "a".repeat(64),
            from_state: Some("active".to_string()),
            to_state: "active".to_string(),
            reason_code: "policy_containment".to_string(),
            signal_snapshot: serde_json::json!({}),
            evidence: vec!["fixture".to_string()],
            successor_uid: None,
            target_artefact: None,
            severity: Some("S1".to_string()),
            origin_lane: "general".to_string(),
            content_label: "sfw".to_string(),
            proposed_by: "signal-engine".to_string(),
            decided_by: "owner".to_string(),
            decided_at: "2026-02-01T00:00:00Z".to_string(),
            note: String::new(),
            flag: Some("containment_hold".to_string()),
            flag_action: Some("set".to_string()),
            deletion_class: None,
            deletion_approval: false,
            batch_id: None,
            tombstone: None,
        };
        ledger.push_str(&serde_json::to_string(&hold).unwrap());
        ledger.push('\n');
        fs::write(mem.join("lifecycle.jsonl"), ledger).unwrap();
        let fx = Fixture {
            ideas: base.join("IDEAS.md"),
            base: base.clone(),
            repo_a: repo,
            repo_b: base.join("repo_none"),
        };
        fs::create_dir_all(&fx.repo_b).unwrap();
        // Server WITHOUT the audit key: fail closed.
        let mut srv = server(&fx);
        let hash = srv
            .index
            .lessons
            .iter()
            .find(|l| l.uid == uid)
            .unwrap()
            .content_hash
            .clone();
        let args = serde_json::json!({"repo": "repo_c", "lesson_uid": uid, "decided_by": "owner",
            "content_hash": hash, "reason_code": "policy_containment", "to_state": "deleted",
            "deletion_class": "policy_containment",
            "replacement_pointer": "policy record fixture", "summary": "policy containment removal"});
        let out = call(&mut srv, "lifecycle_decide", args.clone());
        assert!(err_text(&out).contains("audit key"), "{out}");
        // Server WITH the audit key: keyed tombstone lands.
        let policy_path = fx.base.join("appa-key.toml");
        fs::write(
            &policy_path,
            format!("{}\nlifecycle_audit_key {}\n", policy_text(), "ab".repeat(32)),
        )
        .unwrap();
        let mut srv2 = McpServer::new(ServerConfig {
            board_path: None,
            ideas_path: Some(fx.ideas.clone()),
            leases_path: None,
            policy_path: Some(policy_path),
            outcomes_path: Some(fx.base.join("outcomes.jsonl")),
            roots: vec![fx.repo_a.clone(), fx.repo_b.clone()],
        })
        .unwrap();
        let out = call(&mut srv2, "lifecycle_decide", args);
        assert_eq!(out["result"]["isError"], false, "{out}");
        let tb = &out["result"]["structuredContent"]["tombstone"];
        assert_eq!(tb["keyed"], true);
        assert_ne!(tb["lesson_uid"], uid, "keyed tombstone must not carry the raw UID");
        assert_ne!(tb["content_hash"], hash);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn lifecycle_deletion_regret_pause_and_review() {
        let (fx, uid_d, uid_s) = deletion_fixture();
        let mem = fx.repo_a.join(".ai").join("memory");
        seed_approval(&mem, &uid_d, "duplicate_contained", "lc-q3-2026", "2026-08-01T00:00:00Z");
        seed_approval(&mem, &uid_d, "duplicate_contained", "lc-q4-2026", "2026-11-01T00:00:00Z");
        let mut srv = server(&fx);
        let hash = srv
            .index
            .lessons
            .iter()
            .find(|l| l.uid == uid_d)
            .unwrap()
            .content_hash
            .clone();
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_d", "lesson_uid": uid_d, "decided_by": "owner",
                "content_hash": hash, "reason_code": "duplicate_contained", "to_state": "deleted",
                "deletion_class": "duplicate_contained", "successor_uid": uid_s,
                "replacement_pointer": uid_s, "summary": "contained in the retained successor"}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        // The watched signature recurs after deletion.
        let stamp = LabelStamp {
            origin_lane: Lane::General,
            content_label: ContentLabel::Sfw,
            evidence: "fixture".to_string(),
        };
        let mut ev = crate::roadmap::AttemptEvent::new("R-803", "fail", "worker", &stamp);
        ev.signature = "sig-del".to_string();
        ev.ts = "2026-12-01T00:00:00Z".to_string();
        let attempts_path = mem.join("attempts.jsonl");
        let mut text = fs::read_to_string(&attempts_path).unwrap();
        text.push_str(&(crate::roadmap::attempt_to_json(&ev) + "\n"));
        fs::write(&attempts_path, text).unwrap();
        let mut srv2 = server(&fx);
        let st = call(
            &mut srv2,
            "lifecycle_state",
            serde_json::json!({"clearance": "all"}),
        );
        let alerts = st["result"]["structuredContent"]["regret_alerts"]
            .as_array()
            .unwrap()
            .clone();
        assert_eq!(alerts.len(), 1, "{st}");
        assert_eq!(alerts[0]["reviewed"], false);
        assert_eq!(alerts[0]["signature"], "sig-del");
        // Owner review marks it reviewed.
        let out = call(
            &mut srv2,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_d", "lesson_uid": uid_d, "decided_by": "owner",
                "content_hash": "review", "reason_code": "signature_recurrence",
                "note": "recurrence reviewed: the successor still covers the case"}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        let st = call(
            &mut srv2,
            "lifecycle_state",
            serde_json::json!({"clearance": "all"}),
        );
        let alerts = st["result"]["structuredContent"]["regret_alerts"]
            .as_array()
            .unwrap()
            .clone();
        assert_eq!(alerts[0]["reviewed"], true, "{st}");
        let _ = fs::remove_dir_all(&fx.base);
    }

    // --- B-7: metrics + governor ------------------------------------------

    #[test]
    fn lifecycle_metrics_from_ledger_history() {
        let base = tmp_root("metrics");
        let repo = base.join("repo_m");
        let mem = repo.join(".ai").join("memory");
        fs::create_dir_all(mem.join("archive")).unwrap();
        fs::write(
            mem.join("archive").join("1700000000-worker-attempt-fix-r-901.md"),
            "---\norigin_lane: general\ncontent_label: sfw\nevidence: fixture\n---\n# Attempt fix\n\nmetrics fixture body.\n",
        )
        .unwrap();
        let uid = "repo_m:.ai/memory/archive/1700000000-worker-attempt-fix-r-901.md";
        let ev = |id: &str, from: Option<&str>, to: &str, reason: &str, at: &str| {
            let e = crate::lifecycle::LifecycleEvent {
                event_id: id.to_string(),
                lesson_uid: uid.to_string(),
                content_hash: "a".repeat(64),
                from_state: from.map(|f| f.to_string()),
                to_state: to.to_string(),
                reason_code: reason.to_string(),
                signal_snapshot: serde_json::json!({}),
                evidence: vec!["fixture".to_string()],
                successor_uid: None,
                target_artefact: None,
                severity: Some("S2".to_string()),
                origin_lane: "general".to_string(),
                content_label: "sfw".to_string(),
                proposed_by: "signal-engine".to_string(),
                decided_by: "pax".to_string(),
                decided_at: at.to_string(),
                note: String::new(),
                flag: None,
                flag_action: None,
                deletion_class: None,
                deletion_approval: false,
                batch_id: None,
                tombstone: None,
            };
            serde_json::to_string(&e).unwrap()
        };
        let ledger = [
            ev("m1", None, "active", "genesis", "2024-01-01T00:00:00Z"),
            ev("m2", Some("active"), "promotion_candidate", "thresholds_met", "2024-02-01T00:00:00Z"),
            ev("m3", Some("promotion_candidate"), "promoted", "artefact_live", "2024-03-01T00:00:00Z"),
            ev("m4", Some("promoted"), "active", "artefact_retired", "2024-05-01T00:00:00Z"),
            ev("m5", Some("active"), "relegated_cold", "uncorroborated", "2024-06-01T00:00:00Z"),
            ev("m6", Some("relegated_cold"), "active", "resurrect", "2025-06-01T00:00:00Z"),
        ]
        .join("\n")
            + "\n";
        fs::write(mem.join("lifecycle.jsonl"), ledger).unwrap();
        let fx = Fixture {
            ideas: base.join("IDEAS.md"),
            base: base.clone(),
            repo_a: repo,
            repo_b: base.join("repo_none"),
        };
        fs::create_dir_all(&fx.repo_b).unwrap();
        let srv = server(&fx);
        let m = crate::lifecycle::lifecycle_metrics(&srv.index, now_epoch());
        assert_eq!(m.promotions, 1);
        assert_eq!(m.promotion_rollbacks, 1);
        assert_eq!(m.promotion_rollback_rate, 1.0);
        assert_eq!(m.resurrections, 1);
        assert_eq!(m.resurrection_mean_dwell_days, 365.0);
        assert_eq!(m.deletions, 0);
        assert_eq!(m.hot_count, 1);
        assert_eq!(m.benchmark_precision_at_10_baseline, 0.9697);
        // The state tool surfaces the same metrics.
        let mut srv = srv;
        let st = call(
            &mut srv,
            "lifecycle_state",
            serde_json::json!({"clearance": "all"}),
        );
        assert_eq!(st["result"]["structuredContent"]["metrics"]["promotions"], 1);
        assert_eq!(st["result"]["structuredContent"]["metrics"]["resurrections"], 1);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn lifecycle_batch_governor_warnings_on_regret() {
        let (fx, uid_d, uid_s) = deletion_fixture();
        let mem = fx.repo_a.join(".ai").join("memory");
        seed_approval(&mem, &uid_d, "duplicate_contained", "lc-q3-2026", "2026-08-01T00:00:00Z");
        seed_approval(&mem, &uid_d, "duplicate_contained", "lc-q4-2026", "2026-11-01T00:00:00Z");
        let mut srv = server(&fx);
        let hash = srv
            .index
            .lessons
            .iter()
            .find(|l| l.uid == uid_d)
            .unwrap()
            .content_hash
            .clone();
        let out = call(
            &mut srv,
            "lifecycle_decide",
            serde_json::json!({"repo": "repo_d", "lesson_uid": uid_d, "decided_by": "owner",
                "content_hash": hash, "reason_code": "duplicate_contained", "to_state": "deleted",
                "deletion_class": "duplicate_contained", "successor_uid": uid_s,
                "replacement_pointer": uid_s, "summary": "contained in the retained successor"}),
        );
        assert_eq!(out["result"]["isError"], false, "{out}");
        let stamp = LabelStamp {
            origin_lane: Lane::General,
            content_label: ContentLabel::Sfw,
            evidence: "fixture".to_string(),
        };
        let mut ev = crate::roadmap::AttemptEvent::new("R-803", "fail", "worker", &stamp);
        ev.signature = "sig-del".to_string();
        ev.ts = "2026-12-01T00:00:00Z".to_string();
        let attempts_path = mem.join("attempts.jsonl");
        let mut text = fs::read_to_string(&attempts_path).unwrap();
        text.push_str(&(crate::roadmap::attempt_to_json(&ev) + "\n"));
        fs::write(&attempts_path, text).unwrap();
        let mut srv2 = server(&fx);
        let out = call(
            &mut srv2,
            "lifecycle_batch",
            serde_json::json!({"batch_id": "lc-gov", "cadence": "quarterly"}),
        );
        let warnings = out["result"]["structuredContent"]["batch"]["warnings"]
            .as_array()
            .unwrap()
            .clone();
        assert!(
            warnings
                .iter()
                .any(|w| w.as_str().unwrap_or("").contains("deletion-regret")),
            "governor must surface the regret pause: {warnings:?}"
        );
        let st = call(
            &mut srv2,
            "lifecycle_state",
            serde_json::json!({"clearance": "all"}),
        );
        assert_eq!(
            st["result"]["structuredContent"]["metrics"]["deletion_regret_rate"],
            1.0
        );
        let _ = fs::remove_dir_all(&fx.base);
    }

}

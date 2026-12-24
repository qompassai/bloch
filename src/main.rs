//! bloch: ranked, budgeted codebase maps for coding agents.
use bloch::{
    bloch_init, detect_skills, diff_maps, get_file_recency_boost, get_file_why, get_memory_context,
    get_roadmap_section, get_session_state, get_test_status, git_ahead_behind, git_wip_detail,
    map_repo, memory_inbox, memory_promote, memory_read, read_memory_cache, render_roadmap_status,
    render_sphere, roadmap_diff_section, roadmap_status, skill_boost, task_done, task_export_opst,
    task_fail, task_lessons, task_start, todo_add, todo_done, todo_drop, todo_list, todo_sync,
    write_memory_cache, write_memory_summary, write_roadmap_cache, CachedMap, ContentLabel,
    Definition, MapConfig, RefKey, RefKind, RepoKind,
};
use clap::Parser;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "bloch")]
#[command(version)]
#[command(about = "Ranked, budgeted codebase maps for coding agents")]
struct Args {
    /// Root directory of the repo to map
    root: Option<PathBuf>,
    /// Character budget for the output
    #[arg(long, default_value_t = 12000)]
    budget: usize,
    /// Output file (- for stdout)
    #[arg(long, default_value = "-")]
    out: String,
    /// Render Bloch sphere visualization of top definitions
    #[arg(long)]
    sphere: bool,
    /// Max points on the sphere (default 15)
    #[arg(long, default_value_t = 15)]
    sphere_points: usize,
    /// Write summary to .ai/memory/bloch-summary.md and cache to bloch-last.json
    #[arg(long)]
    update_memory: bool,
    /// Show diff against cached .ai/memory/bloch-last.json instead of full map
    #[arg(long)]
    diff: bool,
    /// Manually specify active skills (repeatable). Auto-detected from .ai/skills/ otherwise.
    /// Boosts definitions in languages matching the skill (e.g. tiger-style-rust boosts Rust).
    #[arg(long)]
    skill: Vec<String>,
    /// Disable skill-aware ranking boost
    #[arg(long)]
    no_skill_boost: bool,
    /// Use SCIP index (.scip/index.scip) for precise definitions/references if available.
    /// Falls back to tree-sitter when no index exists or it is stale.
    #[arg(long)]
    scip: bool,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(clap::Subcommand)]
enum Command {
    /// Print the identity and manifests embedded in this binary
    Manifest,
    /// Agent persistent memory operations (read/write .ai/memory/ files)
    Memory {
        /// Root of the repository (defaults to current directory)
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[command(subcommand)]
        op: MemoryOp,
    },
    /// Todo list operations (.ai/todo.md)
    Todo {
        /// Root of the repository (defaults to current directory)
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[command(subcommand)]
        op: TodoOp,
    },
    /// Git repository helpers for agents
    Git {
        /// Root of the repository (defaults to current directory)
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[command(subcommand)]
        op: GitOp,
    },
    /// Initialise bloch in a repo (.ai/memory + a v0.1 -> v1.0 roadmap)
    Init {
        /// Root of the repository (defaults to current directory)
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// Force the repo kind (mcp|game|app|education|tutorial);
        /// detected with evidence when omitted
        #[arg(long)]
        kind: Option<String>,
    },
    /// Roadmap task lifecycle: the gated green path (.ai/roadmap.md)
    Task {
        /// Root of the repository (defaults to current directory)
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[command(subcommand)]
        op: TaskOp,
    },
    /// Serve the fleet MCP server over stdio (files stay canonical)
    Serve {
        /// Registered repo roots (repeatable; defaults to current dir)
        #[arg(long = "root")]
        roots: Vec<PathBuf>,
        /// appa.toml-style policy file (lanes, clearances, leases)
        #[arg(long)]
        policy: Option<PathBuf>,
        /// Extra file with `lease ...` lines (the attention board export)
        #[arg(long)]
        leases: Option<PathBuf>,
        /// Idea register file (IDEAS.md)
        #[arg(long)]
        ideas: Option<PathBuf>,
        /// Progress board file (TRACKER.md) for rollup ordering
        #[arg(long)]
        board: Option<PathBuf>,
        /// Outcome store file (BL-1): append-only JSONL outcome records
        #[arg(long)]
        outcomes: Option<PathBuf>,
        /// Edit-record store file (NEW-1, storey 1): governed
        /// model-facing fact records (editrecord_* tools)
        #[arg(long)]
        edit_records: Option<PathBuf>,
        /// Seat registry store file (Phase C): governed seat
        /// registrations (seat_* tools)
        #[arg(long)]
        seats: Option<PathBuf>,
        /// XDG config file to read serve defaults from (default:
        /// $XDG_CONFIG_HOME/bloch/bloch.toml, else
        /// ~/.config/bloch/bloch.toml). CLI flags override the
        /// file; a missing file is not an error.
        #[arg(long)]
        config: Option<PathBuf>,
        /// Fact store file (SQLite backend build, 2026-12-15):
        /// the append-only fact log behind artefact_resolve /
        /// fact_query / work_dedup. Resolution: this flag, else
        /// $BLOCH_FACTS_DB, else the serve config's `facts` key,
        /// else bloch's XDG data-home default. Bloch is the
        /// store's only writer.
        #[arg(long)]
        facts: Option<PathBuf>,
        /// Tool surface profile: `core` (the compiled default --
        /// memory + tracker tools, inside the 2,500-token budget)
        /// or `full` (all 29 tools). The serve config file's
        /// `profile` key names the default when the flag is absent;
        /// the flag wins.
        #[arg(long)]
        profile: Option<String>,
    },
    /// Edit-record store operations (NEW-1, storey 1): governed,
    /// model-facing fact records — the CLI face of the editrecord_*
    /// MCP tools, over the same store file
    Editrecord {
        /// Store file (one JSON document; created on first write)
        #[arg(long)]
        store: PathBuf,
        /// Repo root whose lane stamps new records (defaults to the
        /// store file's directory)
        #[arg(long)]
        root: Option<PathBuf>,
        #[command(subcommand)]
        op: EditrecordOp,
    },
    /// Seat registry operations (Phase C): governed registrations of
    /// estate working seats — the CLI face of the seat_* MCP tools,
    /// over the same store file
    Seat {
        /// Store file (one JSON document; created on first write)
        #[arg(long)]
        store: PathBuf,
        #[command(subcommand)]
        op: SeatOp,
    },
    /// Lane-close ingest (memory-index x bloch build, B4): ingest
    /// a lane's close-out bundle (logs + record smalls + binary
    /// pointers) into a designated lane-records repo as labelled
    /// claims + indexed entries, append-only and idempotent
    LaneIngest {
        /// Designated lane-records repo (created when missing)
        #[arg(long)]
        lane_records: PathBuf,
        /// Bundle manifest (JSON: lane + items)
        #[arg(long)]
        manifest: PathBuf,
    },
    /// Fact store operations (SQLite backend build, 2026-12-15):
    /// the append-only fact log — ingest (artefacts, seats,
    /// claims, tasks, SCIP generations, family censuses) and the
    /// read faces (resolve / dedup / query / diff / status) of
    /// the artefact_resolve / fact_query / work_dedup MCP tools,
    /// over the same store file. Bloch is the store's only
    /// writer; every other agent goes through bloch's tools.
    Facts {
        /// Store file (SQLite; created on first open). Resolution:
        /// this flag, else $BLOCH_FACTS_DB, else bloch's XDG
        /// data home default: bloch.sqlite
        #[arg(long)]
        db: Option<PathBuf>,
        #[command(subcommand)]
        op: FactOp,
    },
    /// Truth layer operations (agent-memory harvest, step 2):
    /// Markdown files in a git-backed tree as truth, SQLite as a
    /// rebuildable index — the CLI face of the truth library API.
    /// Mutations checkpoint to the truth tree's git repo.
    Truth {
        /// Truth home (resolution: this flag, else
        /// $BLOCH_TRUTH_HOME, else bloch's XDG data home
        /// default: truth/)
        #[arg(long)]
        home: Option<PathBuf>,
        #[command(subcommand)]
        op: TruthOp,
    },
    /// Claim-once mailbox operations (agent-memory harvest,
    /// step 2), over the same truth home as `truth`
    Mailbox {
        /// Truth home (same resolution as `truth --home`)
        #[arg(long)]
        home: Option<PathBuf>,
        #[command(subcommand)]
        op: MailboxOp,
    },
}

#[derive(clap::Subcommand)]
enum FactOp {
    /// Ingest a JSON array of artefact registrations (the
    /// curated manifest route: tracker rows, CLI tools of
    /// record, records, seats-by-name, phlow workflows)
    IngestArtefacts {
        /// JSON file: an array of artefact inputs
        #[arg(long)]
        file: PathBuf,
    },
    /// Ingest the seat registry store file (seats.json) whole
    IngestSeats {
        /// Seat store file (one JSON document)
        #[arg(long)]
        file: PathBuf,
    },
    /// Ingest one claims.jsonl file as memory facts (+ the
    /// lane-evidence pointers as tracking facts)
    IngestClaims {
        /// Repo the claims belong to
        #[arg(long)]
        repo: String,
        /// The claims.jsonl file
        #[arg(long)]
        file: PathBuf,
        /// Origin lane of the repo (general | restricted)
        #[arg(long, default_value = "general")]
        lane: String,
    },
    /// Index a lane-records repo's record files into full-text
    /// search (the documents of record stay the files)
    IngestRecords {
        /// Lane-records repo root
        #[arg(long)]
        root: PathBuf,
    },
    /// Ingest one SCIP index generation from the content-
    /// addressed store (manifest + extracted definition facts;
    /// the protobuf payload is never stored)
    IngestScip {
        /// Index store root (<owner>/<repo>/<tree-hash>/...)
        #[arg(long)]
        store: PathBuf,
        /// Store owner segment
        #[arg(long)]
        owner: String,
        /// Repo segment
        #[arg(long)]
        repo: String,
        /// Generation (tree-hash) segment
        #[arg(long)]
        tree_hash: String,
    },
    /// Ingest a JSON array of task inputs (staged extracts:
    /// scheduled work, tracked commitments, supplements)
    IngestTasks {
        /// JSON file: an array of task inputs
        #[arg(long)]
        file: PathBuf,
    },
    /// Ingest the hatch lane-status registry (one JSON per lane)
    IngestHatchTasks {
        /// Registry directory
        #[arg(long)]
        dir: PathBuf,
    },
    /// Ingest a phlow lane-status store (one JSON per lane; a
    /// missing directory is an empty read)
    IngestPhlowTasks {
        /// Store directory
        #[arg(long)]
        dir: PathBuf,
    },
    /// Census the skills family: hatch authoring extract joined
    /// with the primo skills home
    CensusSkills {
        /// Staged hatch extract (JSON array)
        #[arg(long)]
        extract: PathBuf,
        /// Primo skills home directory
        #[arg(long)]
        primo_home: PathBuf,
    },
    /// Census the fleet tools family: /opt members with gunsmith
    /// specs, binary hashes, config presence, shadow binaries
    CensusTools {
        /// /opt root
        #[arg(long)]
        opt: PathBuf,
        /// Claude client config (~/.claude.json)
        #[arg(long)]
        claude_config: PathBuf,
        /// Codex client config (~/.codex/config.toml)
        #[arg(long)]
        codex_config: PathBuf,
    },
    /// Census the wannier catalogue of record as extension facts
    CensusWannier {
        /// Catalogue directory
        #[arg(long)]
        catalogue: PathBuf,
    },
    /// Census the boudoir catalogue of record as extension facts
    CensusBoudoir {
        /// catalogue.json file
        #[arg(long)]
        catalogue: PathBuf,
    },
    /// Resolve one artefact by name (one query)
    Resolve {
        /// Artefact name
        name: String,
        /// Restricted clearance (sees nsfw-labelled artefacts)
        #[arg(long)]
        all: bool,
    },
    /// The dedup verb: has this work been done / is it in flight
    Dedup {
        /// Proposed work: a name, title, or subject
        subject: String,
        /// Restricted clearance (sees nsfw-labelled facts)
        #[arg(long)]
        all: bool,
    },
    /// Query the fact log
    Query {
        /// Schema filter (tracking | memory)
        #[arg(long)]
        schema: Option<String>,
        /// Entity filter (exact)
        #[arg(long)]
        entity: Option<String>,
        /// Attribute filter (exact)
        #[arg(long)]
        attribute: Option<String>,
        /// Generation filter (exact)
        #[arg(long)]
        generation: Option<String>,
        /// Return history too (default: current facts only)
        #[arg(long)]
        history: bool,
        /// Restricted clearance
        #[arg(long)]
        all: bool,
        /// Result cap (1..=200)
        #[arg(long, default_value_t = 100)]
        limit: usize,
    },
    /// Longitudinal diff: generation vs generation over one
    /// entity, as one set-difference query
    Diff {
        /// Entity (e.g. repo:<owner>/<repo>)
        #[arg(long)]
        entity: String,
        /// From generation
        #[arg(long)]
        from: String,
        /// To generation
        #[arg(long)]
        to: String,
    },
    /// Store status: fact counts by schema + index size
    Status,
}

/// The default fact-store path: bloch's XDG data home
/// ($XDG_DATA_HOME/bloch/bloch.sqlite, else
/// ~/.local/share/bloch/bloch.sqlite). This delegates to the
/// library's one implementation, so the binary invents no
/// second default.
fn default_facts_db() -> PathBuf {
    bloch::facts::default_db_path()
        .unwrap_or_else(|| PathBuf::from("./.local/share/bloch/bloch.sqlite"))
}

/// The $BLOCH_FACTS_DB override, when set and non-empty.
fn facts_db_from_env() -> Option<PathBuf> {
    std::env::var_os("BLOCH_FACTS_DB")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// The one fact-store resolution rule, shared by the `facts`
/// CLI and `serve`: an explicit path wins, then
/// $BLOCH_FACTS_DB, then the serve config file's `facts` key
/// (the CLI passes no file candidate), then the XDG data-home
/// default.
fn resolve_facts_db_with(
    explicit: Option<&std::path::Path>,
    env: Option<PathBuf>,
    file: Option<&std::path::Path>,
) -> PathBuf {
    if let Some(path) = explicit {
        return path.to_path_buf();
    }
    if let Some(path) = env {
        return path;
    }
    if let Some(path) = file {
        return path.to_path_buf();
    }
    default_facts_db()
}

fn resolve_facts_db(explicit: Option<&std::path::Path>, file: Option<&std::path::Path>) -> PathBuf {
    resolve_facts_db_with(explicit, facts_db_from_env(), file)
}

#[derive(clap::Subcommand)]
enum TruthOp {
    /// Create an entry's first version (refuses an existing id)
    Put {
        /// Entry id (slug rules)
        #[arg(long)]
        id: String,
        /// Origin string recorded in the frontmatter
        #[arg(long)]
        author: String,
        /// Content label (sfw | nsfw)
        #[arg(long)]
        label: String,
        /// Body text, stored byte-exact
        #[arg(long)]
        body: String,
        /// Creation time, unix seconds (default: now)
        #[arg(long)]
        created_unix: Option<i64>,
    },
    /// Append a new version to an existing entry (the old version
    /// stays retrievable byte-identical)
    Supersede {
        /// Entry id
        #[arg(long)]
        id: String,
        /// Origin string recorded in the frontmatter
        #[arg(long)]
        author: String,
        /// New body text, stored byte-exact
        #[arg(long)]
        body: String,
        /// Creation time, unix seconds (default: now)
        #[arg(long)]
        created_unix: Option<i64>,
    },
    /// Read an entry: the current version, or one named version
    Get {
        /// Entry id
        #[arg(long)]
        id: String,
        /// Version to read (default: current)
        #[arg(long)]
        version: Option<u32>,
    },
    /// Read an entry's full version chain, ascending
    Chain {
        /// Entry id
        #[arg(long)]
        id: String,
    },
    /// List the current head of every entry
    List,
    /// Delete the index and rebuild it from the files alone
    Reindex,
    /// Print the index's canonical content manifest (SHA-256)
    Manifest,
    /// Refresh MANIFEST.sha256 and commit the truth files
    Checkpoint {
        /// Commit message
        #[arg(long, default_value = "bloch truth checkpoint")]
        message: String,
    },
    /// Write a self-contained export (files + rebuilt index +
    /// manifest + README) to a fresh directory
    Export {
        /// Destination directory (created; must be empty)
        #[arg(long)]
        dest: PathBuf,
    },
}

#[derive(clap::Subcommand)]
enum MailboxOp {
    /// Post an item to the pending mailbox
    Post {
        /// Item id (slug rules)
        #[arg(long)]
        id: String,
        /// Sender string recorded in the frontmatter
        #[arg(long)]
        from: String,
        /// Addressee string recorded in the frontmatter
        #[arg(long)]
        to: String,
        /// Body text, stored byte-exact
        #[arg(long)]
        body: String,
        /// Creation time, unix seconds (default: now)
        #[arg(long)]
        created_unix: Option<i64>,
    },
    /// Claim one pending item (exactly one claimant wins)
    Claim {
        /// Item id
        #[arg(long)]
        id: String,
        /// Claimant string stamped into the claimed file
        #[arg(long)]
        claimant: String,
        /// Claim time, unix seconds (default: now)
        #[arg(long)]
        claimed_unix: Option<i64>,
    },
    /// List items (pending by default)
    List {
        /// List the claimed side instead
        #[arg(long)]
        claimed: bool,
    },
}

fn resolve_truth_home(explicit: Option<&std::path::Path>) -> Result<PathBuf, String> {
    if let Some(path) = explicit {
        return Ok(path.to_path_buf());
    }
    if let Some(env) = std::env::var_os("BLOCH_TRUTH_HOME") {
        if !env.is_empty() {
            return Ok(PathBuf::from(env));
        }
    }
    bloch::truth::TruthStore::default_home().ok_or_else(|| {
        "no truth home resolvable (no --home, no $BLOCH_TRUTH_HOME, no $HOME)".to_string()
    })
}

fn truth_head_json(head: &bloch::truth::EntryHead) -> serde_json::Value {
    serde_json::json!({
        "id": head.id,
        "version": head.version,
        "supersedes": head.supersedes,
        "author": head.author,
        "content_label": head.content_label.as_str(),
        "created_unix": head.created_unix,
        "content_sha256": head.content_sha256,
    })
}

fn truth_entry_json(entry: &bloch::truth::Entry) -> serde_json::Value {
    let mut value = truth_head_json(&entry.head);
    value["body"] = serde_json::Value::String(entry.body.clone());
    value
}

fn truth_item_json(item: &bloch::truth::MailItem) -> serde_json::Value {
    serde_json::json!({
        "id": item.id,
        "from": item.from,
        "to": item.to,
        "created_unix": item.created_unix,
        "content_sha256": item.content_sha256,
        "body": item.body,
        "claimed_by": item.claimed_by,
        "claimed_unix": item.claimed_unix,
    })
}

/// Run one `truth` operation. Mutations checkpoint after landing;
/// a checkpoint failure is the command's error (the write itself
/// is already durable in the files). All output is JSON on stdout.
fn run_truth(
    home: &std::path::Path,
    op: &TruthOp,
) -> std::result::Result<serde_json::Value, String> {
    use bloch::truth::*;
    let store = TruthStore::open(home)?;
    let now = bloch::roadmap::now_epoch();
    match op {
        TruthOp::Put {
            id,
            author,
            label,
            body,
            created_unix,
        } => {
            let content_label = bloch::ContentLabel::parse(label)
                .ok_or_else(|| format!("unknown content label '{label}'"))?;
            let head = store.put(&EntryInput {
                id: id.clone(),
                author: author.clone(),
                content_label,
                body: body.clone(),
                created_unix: created_unix.unwrap_or(now),
            })?;
            store.checkpoint(&format!("truth put {id}"))?;
            Ok(truth_head_json(&head))
        }
        TruthOp::Supersede {
            id,
            author,
            body,
            created_unix,
        } => {
            let head = store.supersede(id, author, body, created_unix.unwrap_or(now))?;
            store.checkpoint(&format!("truth supersede {id} v{}", head.version))?;
            Ok(truth_head_json(&head))
        }
        TruthOp::Get { id, version } => {
            let entry = match version {
                Some(v) => store.get_version(id, *v)?,
                None => store.get(id)?,
            };
            Ok(truth_entry_json(&entry))
        }
        TruthOp::Chain { id } => {
            let versions: Vec<serde_json::Value> =
                store.chain(id)?.iter().map(truth_entry_json).collect();
            Ok(serde_json::json!({ "versions": versions }))
        }
        TruthOp::List => {
            let entries: Vec<serde_json::Value> =
                store.list_entries()?.iter().map(truth_head_json).collect();
            Ok(serde_json::json!({ "entries": entries }))
        }
        TruthOp::Reindex => {
            let n = store.reindex()?;
            Ok(serde_json::json!({ "indexed_versions": n }))
        }
        TruthOp::Manifest => Ok(serde_json::json!({ "index_manifest": store.index_manifest()? })),
        TruthOp::Checkpoint { message } => {
            store.checkpoint(message)?;
            Ok(serde_json::json!({ "checkpoint": "ok" }))
        }
        TruthOp::Export { dest } => {
            let receipt = store.export(dest)?;
            Ok(serde_json::json!({
                "files": receipt.files,
                "manifest_sha256": receipt.manifest_sha256,
            }))
        }
    }
}

/// Run one `mailbox` operation, over the same truth home as
/// `truth`. Mutations checkpoint after landing.
fn run_mailbox(
    home: &std::path::Path,
    op: &MailboxOp,
) -> std::result::Result<serde_json::Value, String> {
    use bloch::truth::*;
    let store = TruthStore::open(home)?;
    let now = bloch::roadmap::now_epoch();
    match op {
        MailboxOp::Post {
            id,
            from,
            to,
            body,
            created_unix,
        } => {
            store.mail_post(&MailItemInput {
                id: id.clone(),
                from: from.clone(),
                to: to.clone(),
                body: body.clone(),
                created_unix: created_unix.unwrap_or(now),
            })?;
            store.checkpoint(&format!("mailbox post {id}"))?;
            Ok(serde_json::json!({ "posted": id }))
        }
        MailboxOp::Claim {
            id,
            claimant,
            claimed_unix,
        } => {
            let item = store.mail_claim(id, claimant, claimed_unix.unwrap_or(now))?;
            store.checkpoint(&format!("mailbox claim {id}"))?;
            Ok(truth_item_json(&item))
        }
        MailboxOp::List { claimed } => {
            let items: Vec<serde_json::Value> = store
                .mail_list(*claimed)?
                .iter()
                .map(truth_item_json)
                .collect();
            Ok(serde_json::json!({ "items": items }))
        }
    }
}

/// Run one `facts` operation. Ingests run inside ONE
/// transaction (a refused ingest writes nothing); reads are
/// single queries. All output is JSON on stdout.
fn run_facts(db: &PathBuf, op: &FactOp) -> std::result::Result<serde_json::Value, String> {
    use bloch::facts::*;
    let store = FactStore::open(db)?;
    let now = bloch::roadmap::now_epoch();
    let counts_json = |c: &IngestCounts| {
        serde_json::json!({
            "inserted": c.inserted,
            "duplicates": c.duplicates,
            "links_added": c.links_added,
        })
    };
    match op {
        FactOp::IngestArtefacts { file } => {
            let text = std::fs::read_to_string(file)
                .map_err(|e| format!("read {}: {e}", file.display()))?;
            let inputs: Vec<ArtefactInput> = serde_json::from_str(&text)
                .map_err(|e| format!("parse {}: {e}", file.display()))?;
            let n = inputs.len();
            let counts = store.transact(|s| s.ingest_artefacts(&inputs, now))?;
            Ok(serde_json::json!({ "artefacts": n, "counts": counts_json(&counts) }))
        }
        FactOp::IngestSeats { file } => {
            let text = std::fs::read_to_string(file)
                .map_err(|e| format!("read {}: {e}", file.display()))?;
            let value: serde_json::Value = serde_json::from_str(&text)
                .map_err(|e| format!("parse {}: {e}", file.display()))?;
            let seats_value = value.get("seats").cloned().unwrap_or(value);
            let seats: Vec<bloch::seat::SeatRecord> = serde_json::from_value(seats_value)
                .map_err(|e| format!("parse seats in {}: {e}", file.display()))?;
            let n = seats.len();
            let source = format!("seat registry {}", file.display());
            let counts = store.transact(|s| s.ingest_seats(&seats, &source, now))?;
            Ok(serde_json::json!({ "seats": n, "counts": counts_json(&counts) }))
        }
        FactOp::IngestClaims { repo, file, lane } => {
            let lane = bloch::roadmap::Lane::parse(lane)
                .ok_or_else(|| format!("unknown lane '{lane}' (general|restricted)"))?;
            let text = std::fs::read_to_string(file)
                .map_err(|e| format!("read {}: {e}", file.display()))?;
            let rel = file
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "claims.jsonl".to_string());
            let mut refusals = 0usize;
            let counts = store.transact(|s| {
                let (c, r) = s.ingest_claims_text(repo, &rel, &text, lane, now)?;
                refusals = r;
                Ok(c)
            })?;
            Ok(serde_json::json!({ "counts": counts_json(&counts), "claim_refusals": refusals }))
        }
        FactOp::IngestRecords { root } => {
            let (indexed, skipped) = store.ingest_lane_record_files(root)?;
            Ok(serde_json::json!({ "records_indexed": indexed, "records_skipped": skipped }))
        }
        FactOp::IngestScip {
            store: store_root,
            owner,
            repo,
            tree_hash,
        } => {
            let counts = store
                .transact(|s| s.ingest_scip_generation(store_root, owner, repo, tree_hash, now))?;
            Ok(serde_json::json!({ "generation": tree_hash, "counts": counts_json(&counts) }))
        }
        FactOp::IngestTasks { file } => {
            let text = std::fs::read_to_string(file)
                .map_err(|e| format!("read {}: {e}", file.display()))?;
            let inputs: Vec<TaskInput> = serde_json::from_str(&text)
                .map_err(|e| format!("parse {}: {e}", file.display()))?;
            let n = inputs.len();
            let counts = store.transact(|s| s.ingest_tasks(&inputs, now))?;
            Ok(serde_json::json!({ "tasks": n, "counts": counts_json(&counts) }))
        }
        FactOp::IngestHatchTasks { dir } => {
            let inputs = task_inputs_from_hatch_registry(dir)?;
            let n = inputs.len();
            let counts = store.transact(|s| s.ingest_tasks(&inputs, now))?;
            Ok(serde_json::json!({ "tasks": n, "counts": counts_json(&counts) }))
        }
        FactOp::IngestPhlowTasks { dir } => {
            let inputs = task_inputs_from_phlow_store(dir)?;
            let n = inputs.len();
            let counts = store.transact(|s| s.ingest_tasks(&inputs, now))?;
            Ok(serde_json::json!({ "tasks": n, "counts": counts_json(&counts) }))
        }
        FactOp::CensusSkills {
            extract,
            primo_home,
        } => {
            let text = std::fs::read_to_string(extract)
                .map_err(|e| format!("read {}: {e}", extract.display()))?;
            let skills: Vec<SkillExtract> = serde_json::from_str(&text)
                .map_err(|e| format!("parse {}: {e}", extract.display()))?;
            let provenance = format!(
                "skill census: hatch extract {} + primo home {}",
                extract.display(),
                primo_home.display()
            );
            let inputs = census_skills(&skills, primo_home, &provenance)?;
            let n = inputs.len();
            let counts = store.transact(|s| s.ingest_artefacts(&inputs, now))?;
            Ok(serde_json::json!({ "skills": n, "counts": counts_json(&counts) }))
        }
        FactOp::CensusTools {
            opt,
            claude_config,
            codex_config,
        } => {
            let provenance = format!(
                "fleet tool census: {} specs + {} + {}",
                opt.display(),
                claude_config.display(),
                codex_config.display()
            );
            let inputs = census_fleet_tools(opt, claude_config, codex_config, &provenance)?;
            let n = inputs.len();
            let counts = store.transact(|s| s.ingest_artefacts(&inputs, now))?;
            Ok(serde_json::json!({ "tools": n, "counts": counts_json(&counts) }))
        }
        FactOp::CensusWannier { catalogue } => {
            let provenance = format!("wannier catalogue of record {}", catalogue.display());
            let inputs = census_wannier(catalogue, &provenance)?;
            let n = inputs.len();
            let counts = store.transact(|s| s.ingest_artefacts(&inputs, now))?;
            Ok(serde_json::json!({ "cells": n, "counts": counts_json(&counts) }))
        }
        FactOp::CensusBoudoir { catalogue } => {
            let provenance = format!("boudoir catalogue of record {}", catalogue.display());
            let inputs = census_boudoir(catalogue, &provenance)?;
            let n = inputs.len();
            let counts = store.transact(|s| s.ingest_artefacts(&inputs, now))?;
            Ok(serde_json::json!({ "entries": n, "counts": counts_json(&counts) }))
        }
        FactOp::Resolve { name, all } => {
            let answer = store.resolve(name, *all)?;
            serde_json::to_value(&answer).map_err(|e| format!("serialise: {e}"))
        }
        FactOp::Dedup { subject, all } => {
            let answer = store.dedup(subject, *all)?;
            serde_json::to_value(&answer).map_err(|e| format!("serialise: {e}"))
        }
        FactOp::Query {
            schema,
            entity,
            attribute,
            generation,
            history,
            all,
            limit,
        } => {
            let filter = FactFilter {
                schema: schema.clone(),
                entity: entity.clone(),
                attribute: attribute.clone(),
                generation: generation.clone(),
            };
            let facts = store.query_facts(&filter, !history, *all, (*limit).clamp(1, 200))?;
            Ok(serde_json::json!({ "count": facts.len(), "facts": serde_json::to_value(&facts).map_err(|e| format!("serialise: {e}"))? }))
        }
        FactOp::Diff { entity, from, to } => {
            let diff = store.diff_generations(entity, from, to)?;
            serde_json::to_value(&diff).map_err(|e| format!("serialise: {e}"))
        }
        FactOp::Status => {
            let status = store.status()?;
            serde_json::to_value(&status).map_err(|e| format!("serialise: {e}"))
        }
    }
}

#[derive(clap::Subcommand)]
enum EditrecordOp {
    /// Add a record (id must be new; the label is decided from
    /// --label + --label-evidence, and a decided nsfw label refuses)
    Add {
        /// Record id (slug)
        id: String,
        /// Verbatim trigger string (repeatable, 1-16)
        #[arg(long = "subject", required = true)]
        subjects: Vec<String>,
        /// The fact payload surfaced on a match
        #[arg(long)]
        answer: String,
        /// Provenance: where this fact came from
        #[arg(long)]
        source: String,
        /// Claimed content label: sfw|nsfw (needs --label-evidence)
        #[arg(long)]
        label: Option<String>,
        /// Evidence for the claimed label
        #[arg(long, default_value = "")]
        label_evidence: String,
    },
    /// Replace an existing record (absent id is an error)
    Replace {
        /// Record id (slug)
        id: String,
        /// Verbatim trigger string (repeatable, 1-16)
        #[arg(long = "subject", required = true)]
        subjects: Vec<String>,
        /// The corrected fact payload
        #[arg(long)]
        answer: String,
        /// Provenance: where this fact came from
        #[arg(long)]
        source: String,
        /// Claimed content label: sfw|nsfw (needs --label-evidence)
        #[arg(long)]
        label: Option<String>,
        /// Evidence for the claimed label
        #[arg(long, default_value = "")]
        label_evidence: String,
    },
    /// Remove a record by id (absent id is an error)
    Remove {
        /// Record id
        id: String,
    },
    /// List every record, sorted by id (JSON)
    List,
    /// Match text against the store: verbatim subjects in the
    /// trailing policy window (JSON)
    Match {
        /// Text to match (the recent context window)
        text: String,
    },
}

#[derive(clap::Subcommand)]
enum SeatOp {
    /// Register a seat, or update the registration for the same path
    /// (the path must exist; git facts are probed from the seat)
    Register {
        /// Seat directory
        #[arg(long)]
        path: PathBuf,
        /// Free-text purpose of the seat
        #[arg(long)]
        purpose: String,
        /// Tracker entry: the lane/task identifier owning the seat
        #[arg(long)]
        tracker: String,
        /// Base commit the seat diverged from (default: head now)
        #[arg(long)]
        base: Option<String>,
        /// Claimed content label: sfw|nsfw (needs --label-evidence)
        #[arg(long)]
        label: Option<String>,
        /// Evidence for the claimed label
        #[arg(long, default_value = "")]
        label_evidence: String,
    },
    /// Close a registered seat (records final head + divergence)
    Close {
        /// Seat directory as registered
        #[arg(long)]
        path: PathBuf,
    },
    /// Census of registered seats visible to the clearance, with
    /// live divergence; --sweep-root roots are also scanned for
    /// seat-shaped directories that are NOT registered
    Census {
        /// Caller clearance: general|all (default general)
        #[arg(long, default_value = "general")]
        clearance: String,
        /// Include closed seats (default live only)
        #[arg(long)]
        include_closed: bool,
        /// Sweep the default seat roots (~/.work/seats and
        /// ~/.local/share/pax) for unregistered seats
        #[arg(long)]
        sweep: bool,
        /// Root to sweep for unregistered seats (repeatable)
        #[arg(long = "sweep-root")]
        sweep_roots: Vec<PathBuf>,
    },
    /// Files both seats touched relative to their bases (JSON)
    Overlap {
        /// First seat directory as registered
        #[arg(long)]
        a: PathBuf,
        /// Second seat directory as registered
        #[arg(long)]
        b: PathBuf,
        /// Caller clearance: general|all (default general)
        #[arg(long, default_value = "general")]
        clearance: String,
    },
}

#[derive(clap::Subcommand)]
enum TaskOp {
    /// Start an attempt on a roadmap task (times it, logs it)
    Start {
        /// Task ID (R-<phase><seq>)
        id: String,
        /// Agent/model name recorded on the attempt
        #[arg(long, default_value = "agent")]
        agent: String,
        /// Self-rated confidence 0-100
        #[arg(long)]
        confidence: Option<u32>,
        /// Claimed content label: sfw|nsfw (needs --label-evidence)
        #[arg(long)]
        label: Option<String>,
        /// Evidence for the claimed content label
        #[arg(long, default_value = "")]
        label_evidence: String,
    },
    /// Complete a task: runs every verify: command; green only if all pass
    Done {
        /// Task ID (R-<phase><seq>)
        id: String,
        /// Self-rated confidence 0-100
        #[arg(long)]
        confidence: Option<u32>,
        /// What was done (recorded; becomes the fix note after failures)
        #[arg(long, default_value = "")]
        note: String,
        /// Claimed content label: sfw|nsfw (needs --label-evidence)
        #[arg(long)]
        label: Option<String>,
        /// Evidence for the claimed content label
        #[arg(long, default_value = "")]
        label_evidence: String,
    },
    /// Record a voluntary failure against a task
    Fail {
        /// Task ID (R-<phase><seq>)
        id: String,
        /// What went wrong
        #[arg(long)]
        error: String,
        /// Self-rated confidence 0-100
        #[arg(long)]
        confidence: Option<u32>,
        /// Extra note
        #[arg(long, default_value = "")]
        note: String,
        /// Claimed content label: sfw|nsfw (needs --label-evidence)
        #[arg(long)]
        label: Option<String>,
        /// Evidence for the claimed content label
        #[arg(long, default_value = "")]
        label_evidence: String,
    },
    /// Roadmap progress: % green, phase, next open, live attempts
    Status,
    /// Distilled lessons (lessons.md, else unpromoted attempt-fix entries)
    Lessons {
        /// Emit in the export shape for skills/MCP consumers
        #[arg(long)]
        export: bool,
    },
    /// Export attempts as OPST trajectory material (read-only)
    Export {
        /// Export format (only `opst` is defined)
        #[arg(long, default_value = "opst")]
        format: String,
    },
}

#[derive(clap::Subcommand)]
enum TodoOp {
    /// Add a todo item
    Add {
        /// Item text
        text: String,
    },
    /// List all todo items
    List,
    /// Mark a todo item done
    Done {
        /// Item ID
        id: usize,
    },
    /// Remove a todo item
    Drop {
        /// Item ID
        id: usize,
    },
    /// Scan repo for TODO/FIXME markers and reconcile with todo list
    Sync {
        /// Show what would change without writing
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(clap::Subcommand)]
enum GitOp {
    /// Agent-friendly git status (branch, ahead/behind, dirty files)
    Status,
    /// Detailed WIP: per-file diff stats for uncommitted changes
    Wip,
}

#[derive(clap::Subcommand)]
enum MemoryOp {
    /// Read a memory file (e.g. `bloch memory get handoff.md`)
    Get {
        /// Memory file name (relative to .ai/memory/)
        file: String,
    },
    /// Write a memory file, overwriting existing content
    Set {
        /// Memory file name (relative to .ai/memory/)
        file: String,
        /// Content to write
        content: String,
    },
    /// Append content to a memory file
    Append {
        /// Memory file name (relative to .ai/memory/)
        file: String,
        /// Content to append
        content: String,
    },
    /// List all memory files with sizes
    List,
    /// Query this repo's claims (claims.jsonl): current truth by
    /// default, supersession annotated (memory-index × bloch B1)
    Claims {
        /// Subject filter (exact)
        #[arg(long)]
        subject: Option<String>,
        /// Predicate filter (exact)
        #[arg(long)]
        predicate: Option<String>,
        /// Include superseded claims (default: current truth only)
        #[arg(long)]
        all: bool,
    },
    /// Memory status for this repo: chunk-index census, claims
    /// census, canonical dump hash (memory-index × bloch B2)
    Status,
    /// Print the canonical chunk-index dump hash for this repo
    /// (the determinism contract); --full prints the dump itself
    Dump {
        /// Print the full canonical dump instead of its hash
        #[arg(long)]
        full: bool,
    },
    /// Read INDEX.md and current.md (session-start helper, bounded)
    Read,
    /// Write a timestamped inbox entry
    Inbox {
        /// Topic slug for the file name
        topic: String,
        /// Content to write
        content: String,
        /// Agent name for the file name (default: agent)
        #[arg(long, default_value = "agent")]
        agent: String,
    },
    /// Promote an inbox entry to a curated memory file (refuses candidates lacking origin_lane/content_label frontmatter, D-1030)
    Promote {
        /// Inbox file name (e.g. 1234567890-agent-topic.md)
        file: String,
        /// Target: decisions.md, patterns.md, or current.md
        #[arg(long)]
        to: String,
    },
}

fn embedded_manifest() -> serde_json::Result<serde_json::Value> {
    let server_json: serde_json::Value =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/server.json")))?;
    let agent_card: serde_json::Value =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/agent-card.json")))?;
    Ok(serde_json::json!({
        "name": env!("CARGO_BIN_NAME"),
        "version": env!("CARGO_PKG_VERSION"),
        "git_hash": env!("BLOCH_EMBEDDED_GIT_HASH"),
        "server_json": server_json,
        "agent_card": agent_card,
    }))
}

/// Build the one-root server the memory status/dump faces
/// read from (B2). Uses the resolved default chunk store, so
/// the CLI and the serve path share one ledger.
fn memory_status_server(root: &std::path::Path) -> bloch::server::McpServer {
    let config = bloch::server::ServerConfig {
        profile: bloch::server::Profile::Full,
        board_path: None,
        ideas_path: None,
        index_dir: bloch::index::default_store_dir(),
        leases_path: None,
        policy_path: None,
        outcomes_path: None,
        edit_records_path: None,
        seats_path: None,
        facts_path: None,
        roots: vec![root.to_path_buf()],
        signet: None,
    };
    match bloch::server::McpServer::new(config) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("bloch: error: {e}");
            std::process::exit(1);
        }
    }
}

/// The `serve` XDG config file's recognised keys. Unknown keys
/// are refused (a typo must not silently drop a setting).
#[derive(Debug, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ServeFileConfig {
    #[serde(default)]
    roots: Vec<PathBuf>,
    policy: Option<PathBuf>,
    leases: Option<PathBuf>,
    ideas: Option<PathBuf>,
    board: Option<PathBuf>,
    outcomes: Option<PathBuf>,
    edit_records: Option<PathBuf>,
    seats: Option<PathBuf>,
    facts: Option<PathBuf>,
    profile: Option<String>,
}

/// Where the serve config file lives: an explicit `--config`
/// path wins, else `$XDG_CONFIG_HOME/bloch/bloch.toml`, else
/// `~/.config/bloch/bloch.toml`.
fn serve_config_path(explicit: Option<&std::path::Path>) -> Option<PathBuf> {
    if let Some(path) = explicit {
        return Some(path.to_path_buf());
    }
    let base = match std::env::var("XDG_CONFIG_HOME") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(std::env::var("HOME").ok()?).join(".config"),
    };
    Some(base.join("bloch").join("bloch.toml"))
}

/// Load the serve config file when one exists. A missing file
/// is not an error; a malformed file is.
fn load_serve_file_config(
    explicit: Option<&std::path::Path>,
) -> Result<ServeFileConfig, String> {
    let Some(path) = serve_config_path(explicit) else {
        return Ok(ServeFileConfig::default());
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(ServeFileConfig::default());
        }
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    toml::from_str(&text).map_err(|e| format!("cannot parse {}: {e}", path.display()))
}

fn main() {
    let args = Args::parse();
    if matches!(args.command, Some(Command::Manifest)) {
        let manifest = embedded_manifest();
        match manifest {
            Ok(value) => println!("{value}"),
            Err(err) => {
                eprintln!("bloch: invalid embedded manifest: {err}");
                std::process::exit(1);
            }
        }
        return;
    }

    let detect_root = args.root.clone().unwrap_or(PathBuf::from("."));
    let active_skills: Vec<String> = if args.no_skill_boost {
        Vec::new()
    } else if args.skill.is_empty() {
        detect_skills(&detect_root)
    } else {
        args.skill.clone()
    };
    if !active_skills.is_empty() {
        eprintln!("bloch: active skills: {}", active_skills.join(", "));
    }

    if let Some(Command::Memory { root, op }) = &args.command {
        let root = root.canonicalize().unwrap_or(root.clone());
        let mem_dir = root.join(".ai").join("memory");
        match op {
            MemoryOp::Get { file } => {
                let path = mem_dir.join(file);
                match std::fs::read_to_string(&path) {
                    Ok(content) => print!("{}", content),
                    Err(e) => {
                        eprintln!("bloch: cannot read {}: {}", path.display(), e);
                        std::process::exit(1);
                    }
                }
            }
            MemoryOp::Set { file, content } => {
                if let Err(e) = std::fs::create_dir_all(&mem_dir) {
                    eprintln!("bloch: cannot create {}: {}", mem_dir.display(), e);
                    std::process::exit(1);
                }
                let path = mem_dir.join(file);
                match std::fs::write(&path, content) {
                    Ok(()) => eprintln!("bloch: wrote {}", path.display()),
                    Err(e) => {
                        eprintln!("bloch: cannot write {}: {}", path.display(), e);
                        std::process::exit(1);
                    }
                }
            }
            MemoryOp::Append { file, content } => {
                if let Err(e) = std::fs::create_dir_all(&mem_dir) {
                    eprintln!("bloch: cannot create {}: {}", mem_dir.display(), e);
                    std::process::exit(1);
                }
                let path = mem_dir.join(file);
                let existing = std::fs::read_to_string(&path).unwrap_or_default();
                let new_content = if existing.is_empty() {
                    content.clone()
                } else {
                    format!("{}\n{}", existing.trim_end(), content)
                };
                match std::fs::write(&path, new_content) {
                    Ok(()) => eprintln!("bloch: appended to {}", path.display()),
                    Err(e) => {
                        eprintln!("bloch: cannot write {}: {}", path.display(), e);
                        std::process::exit(1);
                    }
                }
            }
            MemoryOp::List => match std::fs::read_dir(&mem_dir) {
                Ok(entries) => {
                    let mut files: Vec<(String, u64)> = entries
                        .filter_map(|e| e.ok())
                        .filter_map(|e| {
                            let name = e.file_name().to_str()?.to_string();
                            let size = e.metadata().ok()?.len();
                            Some((name, size))
                        })
                        .collect();
                    files.sort();
                    if files.is_empty() {
                        println!("(no memory files in {})", mem_dir.display());
                    } else {
                        for (name, size) in files {
                            println!("{:>8}  {}", size, name);
                        }
                    }
                }
                Err(_) => {
                    println!("(no memory directory at {})", mem_dir.display());
                }
            },
            MemoryOp::Read => {
                print!("{}", memory_read(&root));
            }
            MemoryOp::Claims {
                subject,
                predicate,
                all,
            } => {
                let repo = root
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "repo".to_string());
                match bloch::claims::claims_file_for(&root) {
                    None => println!("(no claims.jsonl under this repo's agent memory home)"),
                    Some(path) => {
                        let rel = path
                            .strip_prefix(&root)
                            .map(|r| r.to_string_lossy().replace('\\', "/"))
                            .unwrap_or_default();
                        let text = match std::fs::read_to_string(&path) {
                            Ok(t) => t,
                            Err(e) => {
                                eprintln!("bloch: cannot read {}: {}", path.display(), e);
                                std::process::exit(1);
                            }
                        };
                        let lane = bloch::roadmap::repo_lane(&root);
                        match bloch::claims::parse_claims_file(&repo, &rel, &text, lane) {
                            Ok((mut claims, refusals)) => {
                                if let Err(e) = bloch::claims::resolve_supersession(&mut claims) {
                                    eprintln!("bloch: claims ingest failed: {e}");
                                    std::process::exit(1);
                                }
                                for r in &refusals {
                                    eprintln!(
                                        "bloch: claim refused at {}:{}: {}",
                                        r.file, r.line, r.reason
                                    );
                                }
                                let mut shown = 0usize;
                                for c in &claims {
                                    if let Some(s) = subject {
                                        if &c.subject != s {
                                            continue;
                                        }
                                    }
                                    if let Some(p) = predicate {
                                        if &c.predicate != p {
                                            continue;
                                        }
                                    }
                                    if !all && !c.superseded_by.is_empty() {
                                        continue;
                                    }
                                    shown += 1;
                                    println!(
                                        "{} [{}] {}/{}: {}",
                                        c.id, c.kind, c.subject, c.predicate, c.value
                                    );
                                    println!(
                                        "  source: {} · recorded {} · label {} ({})",
                                        c.source,
                                        c.recorded_at.as_deref().unwrap_or("unknown"),
                                        c.label.content_label.as_str(),
                                        c.label.origin_lane.as_str()
                                    );
                                    if let Some(sup) = &c.supersedes {
                                        println!("  supersedes {sup}");
                                    }
                                    if !c.superseded_by.is_empty() {
                                        println!("  SUPERSEDED BY {}", c.superseded_by.join(", "));
                                    }
                                }
                                if shown == 0 {
                                    println!("(no claims match)");
                                }
                            }
                            Err(e) => {
                                eprintln!("bloch: claims ingest failed: {e}");
                                std::process::exit(1);
                            }
                        }
                    }
                }
            }
            MemoryOp::Status => {
                let srv = memory_status_server(&root);
                println!("entries: {}", srv.index.entries.len());
                println!("files indexed: {}", srv.chunks.file_count());
                println!("chunks: {}", srv.chunks.chunks.len());
                println!("rebuilt files: {}", srv.chunks.rebuilt_files);
                println!("reused files: {}", srv.chunks.reused_files);
                println!(
                    "claims: {} ({} current, {} refusals)",
                    srv.index.claims.len(),
                    srv.index
                        .claims
                        .iter()
                        .filter(|c| c.superseded_by.is_empty())
                        .count(),
                    srv.index.claim_refusals.len()
                );
                println!("dump sha256: {}", srv.chunks.dump_hash());
                match &srv.chunks.store_path {
                    Some(path) => println!("store: {}", path.display()),
                    None => println!("store: (in-memory)"),
                }
            }
            MemoryOp::Dump { full } => {
                let srv = memory_status_server(&root);
                if *full {
                    print!("{}", srv.chunks.canonical_dump());
                } else {
                    println!("{}", srv.chunks.dump_hash());
                }
            }
            MemoryOp::Inbox {
                topic,
                content,
                agent,
            } => match memory_inbox(&root, agent, topic, content) {
                Ok(fname) => eprintln!("bloch: inbox entry written: {}", fname),
                Err(e) => {
                    eprintln!("bloch: error: {}", e);
                    std::process::exit(1);
                }
            },
            MemoryOp::Promote { file, to } => match memory_promote(&root, file, to) {
                Ok(msg) => eprintln!("bloch: {}", msg),
                Err(e) => {
                    eprintln!("bloch: error: {}", e);
                    std::process::exit(1);
                }
            },
        }
        return;
    }

    if let Some(Command::Todo { root, op }) = &args.command {
        let root = root.canonicalize().unwrap_or(root.clone());
        match op {
            TodoOp::Add { text } => match todo_add(&root, text) {
                Ok(id) => eprintln!("bloch: todo #{} added", id),
                Err(e) => {
                    eprintln!("bloch: error: {}", e);
                    std::process::exit(1);
                }
            },
            TodoOp::List => {
                let items = todo_list(&root);
                if items.is_empty() {
                    println!("(no todos)");
                } else {
                    for it in items {
                        println!(
                            "#{} [{}] {}",
                            it.id,
                            if it.done { "x" } else { " " },
                            it.text
                        );
                    }
                }
            }
            TodoOp::Done { id } => match todo_done(&root, *id) {
                Ok(()) => eprintln!("bloch: todo #{} done", id),
                Err(e) => {
                    eprintln!("bloch: error: {}", e);
                    std::process::exit(1);
                }
            },
            TodoOp::Drop { id } => match todo_drop(&root, *id) {
                Ok(()) => eprintln!("bloch: todo #{} dropped", id),
                Err(e) => {
                    eprintln!("bloch: error: {}", e);
                    std::process::exit(1);
                }
            },
            TodoOp::Sync { dry_run } => {
                if *dry_run {
                    let markers = bloch::todo_scan(&root);
                    println!("markers found: {}", markers.len());
                    for m in markers.iter().take(20) {
                        println!("  {}:{} {}: {}", m.file, m.line, m.kind, m.text);
                    }
                    if markers.len() > 20 {
                        println!("  ... and {} more", markers.len() - 20);
                    }
                } else {
                    match todo_sync(&root) {
                        Ok((added, completed)) => {
                            eprintln!("bloch: sync: {} added, {} completed", added, completed)
                        }
                        Err(e) => {
                            eprintln!("bloch: error: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
            }
        }
        return;
    }

    if let Some(Command::Init { root, kind }) = &args.command {
        let root = root.canonicalize().unwrap_or(root.clone());
        let kind_override = match kind {
            Some(k) => match RepoKind::parse(k) {
                Some(RepoKind::Mcp) => Some(RepoKind::Mcp),
                Some(RepoKind::Game) => Some(RepoKind::Game),
                Some(RepoKind::App) => Some(RepoKind::App),
                Some(RepoKind::Education) => Some(RepoKind::Education),
                Some(RepoKind::Tutorial) => Some(RepoKind::Tutorial),
                _ => {
                    eprintln!(
                        "bloch: error: --kind must be one of mcp, game, app, education, tutorial"
                    );
                    std::process::exit(2);
                }
            },
            None => None,
        };
        match bloch_init(&root, kind_override) {
            Ok(outcome) => {
                println!("kind detection (acted on: {}):", outcome.kind.as_str());
                for ev in &outcome.detection.evidence {
                    println!("  {}", ev);
                }
                eprintln!("bloch: {}", outcome.message);
            }
            Err(e) => {
                eprintln!("bloch: error: {}", e);
                std::process::exit(1);
            }
        }
        return;
    }

    if let Some(Command::Task { root, op }) = &args.command {
        let root = root.canonicalize().unwrap_or(root.clone());
        let parse_label = |label: &Option<String>| -> Option<ContentLabel> {
            match label {
                None => None,
                Some(s) => match ContentLabel::parse(s) {
                    Some(l) => Some(l),
                    None => {
                        eprintln!("bloch: error: --label must be sfw or nsfw");
                        std::process::exit(2);
                    }
                },
            }
        };
        match op {
            TaskOp::Start {
                id,
                agent,
                confidence,
                label,
                label_evidence,
            } => match task_start(
                &root,
                id,
                agent,
                *confidence,
                parse_label(label),
                label_evidence,
            ) {
                Ok(msg) => eprintln!("bloch: {}", msg),
                Err(e) => {
                    eprintln!("bloch: error: {}", e);
                    std::process::exit(1);
                }
            },
            TaskOp::Done {
                id,
                confidence,
                note,
                label,
                label_evidence,
            } => match task_done(
                &root,
                id,
                *confidence,
                note,
                parse_label(label),
                label_evidence,
            ) {
                Ok(outcome) if outcome.passed => {
                    eprintln!("bloch: {} is green ({})", id, outcome.evidence)
                }
                Ok(outcome) => {
                    eprintln!("bloch: {} NOT green: {}", id, outcome.evidence);
                    for (cmd, code, tail, timed_out) in &outcome.failing {
                        eprintln!(
                            "  failed: {} (exit {:?}{})",
                            cmd,
                            code,
                            if *timed_out { ", timed out" } else { "" }
                        );
                        if !tail.trim().is_empty() {
                            eprintln!("  output tail:\n{}", tail.trim_end());
                        }
                    }
                    std::process::exit(1);
                }
                Err(e) => {
                    eprintln!("bloch: error: {}", e);
                    std::process::exit(1);
                }
            },
            TaskOp::Fail {
                id,
                error,
                confidence,
                note,
                label,
                label_evidence,
            } => match task_fail(
                &root,
                id,
                error,
                *confidence,
                note,
                parse_label(label),
                label_evidence,
            ) {
                Ok(msg) => eprintln!("bloch: {}", msg),
                Err(e) => {
                    eprintln!("bloch: error: {}", e);
                    std::process::exit(1);
                }
            },
            TaskOp::Status => match roadmap_status(&root) {
                Ok(st) => print!("{}", render_roadmap_status(&st)),
                Err(e) => {
                    eprintln!("bloch: error: {}", e);
                    std::process::exit(1);
                }
            },
            TaskOp::Lessons { export } => {
                let out = task_lessons(&root, *export);
                print!("{}", out);
                if !out.ends_with('\n') {
                    println!();
                }
            }
            TaskOp::Export { format } => {
                if format != "opst" {
                    eprintln!("bloch: error: unsupported_format: only --format opst is defined");
                    std::process::exit(2);
                }
                match task_export_opst(&root) {
                    Ok(out) => print!("{}", out),
                    Err(e) => {
                        eprintln!("bloch: error: {}", e);
                        std::process::exit(1);
                    }
                }
            }
        }
        return;
    }

    if let Some(Command::Editrecord { store, root, op }) = &args.command {
        use bloch::editrecord::{EditRecordInput, EditRecordStore};
        let root = root.clone().unwrap_or_else(|| {
            store
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("."))
        });
        let root = root.canonicalize().unwrap_or(root);
        let origin = bloch::roadmap::repo_lane(&root);
        let store = EditRecordStore::open(store, origin);
        let parse_label = |label: &Option<String>| -> Option<ContentLabel> {
            match label {
                None => None,
                Some(s) => match ContentLabel::parse(s) {
                    Some(l) => Some(l),
                    None => {
                        eprintln!("bloch: error: --label must be sfw or nsfw");
                        std::process::exit(2);
                    }
                },
            }
        };
        let make_input = |id: &String,
                          subjects: &Vec<String>,
                          answer: &String,
                          source: &String,
                          label: &Option<String>,
                          label_evidence: &String|
         -> EditRecordInput {
            EditRecordInput {
                id: id.clone(),
                subjects: subjects.clone(),
                answer: answer.clone(),
                source: source.clone(),
                claimed_label: parse_label(label),
                label_evidence: label_evidence.clone(),
            }
        };
        let print_json = |value: serde_json::Value| {
            println!(
                "{}",
                serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".to_string())
            );
        };
        let result: Result<serde_json::Value, String> = match op {
            EditrecordOp::Add {
                id,
                subjects,
                answer,
                source,
                label,
                label_evidence,
            } => store
                .add(
                    &make_input(id, subjects, answer, source, label, label_evidence),
                    bloch::roadmap::now_epoch(),
                )
                .and_then(|r| {
                    serde_json::to_value(&r).map_err(|e| format!("serialise record: {e}"))
                }),
            EditrecordOp::Replace {
                id,
                subjects,
                answer,
                source,
                label,
                label_evidence,
            } => store
                .replace(
                    &make_input(id, subjects, answer, source, label, label_evidence),
                    bloch::roadmap::now_epoch(),
                )
                .and_then(|r| {
                    serde_json::to_value(&r).map_err(|e| format!("serialise record: {e}"))
                }),
            EditrecordOp::Remove { id } => store.remove(id).and_then(|r| {
                serde_json::to_value(&r).map_err(|e| format!("serialise record: {e}"))
            }),
            EditrecordOp::List => store.list().and_then(|records| {
                serde_json::to_value(&records)
                    .map(|v| serde_json::json!({"count": records.len(), "records": v}))
                    .map_err(|e| format!("serialise records: {e}"))
            }),
            EditrecordOp::Match { text } => store.match_text(text).and_then(|hits| {
                serde_json::to_value(&hits)
                    .map(|v| {
                        serde_json::json!({
                            "count": hits.len(),
                            "window_chars": store.policy().match_window_chars,
                            "matches": v
                        })
                    })
                    .map_err(|e| format!("serialise matches: {e}"))
            }),
        };
        match result {
            Ok(value) => print_json(value),
            Err(e) => {
                eprintln!("bloch: error: {}", e);
                std::process::exit(1);
            }
        }
        return;
    }

    if let Some(Command::Seat { store, op }) = &args.command {
        use bloch::seat::{SeatInput, SeatStore};
        let store = SeatStore::open(store);
        let parse_label = |label: &Option<String>| -> Option<ContentLabel> {
            match label {
                None => None,
                Some(s) => match ContentLabel::parse(s) {
                    Some(l) => Some(l),
                    None => {
                        eprintln!("bloch: error: --label must be sfw or nsfw");
                        std::process::exit(2);
                    }
                },
            }
        };
        let clearance_all = |clearance: &String| -> bool {
            match clearance.as_str() {
                "general" => false,
                "all" | "restricted" | "ntranch" => true,
                other => {
                    eprintln!("bloch: error: --clearance must be general or all, not '{other}'");
                    std::process::exit(2);
                }
            }
        };
        let print_json = |value: serde_json::Value| {
            println!(
                "{}",
                serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".to_string())
            );
        };
        let result: Result<serde_json::Value, String> = match op {
            SeatOp::Register {
                path,
                purpose,
                tracker,
                base,
                label,
                label_evidence,
            } => store
                .register(
                    &SeatInput {
                        path: path.to_string_lossy().to_string(),
                        purpose: purpose.clone(),
                        tracker: tracker.clone(),
                        base_commit: base.clone(),
                        claimed_label: parse_label(label),
                        label_evidence: label_evidence.clone(),
                    },
                    bloch::roadmap::now_epoch(),
                )
                .and_then(|r| serde_json::to_value(&r).map_err(|e| format!("serialise seat: {e}"))),
            SeatOp::Close { path } => store
                .close(&path.to_string_lossy(), bloch::roadmap::now_epoch())
                .and_then(|r| serde_json::to_value(&r).map_err(|e| format!("serialise seat: {e}"))),
            SeatOp::Census {
                clearance,
                include_closed,
                sweep,
                sweep_roots,
            } => {
                let roots: Vec<PathBuf> = if !sweep_roots.is_empty() {
                    sweep_roots.clone()
                } else if *sweep {
                    match std::env::var_os("HOME") {
                        Some(home) => bloch::seat::default_sweep_roots(&PathBuf::from(home)),
                        None => Vec::new(),
                    }
                } else {
                    Vec::new()
                };
                store
                    .census(clearance_all(clearance), *include_closed, &roots)
                    .and_then(|c| {
                        serde_json::to_value(&c)
                            .map(|v| {
                                serde_json::json!({
                                    "count": c.seats.len(),
                                    "seats": v["seats"],
                                    "unregistered": v["unregistered"]
                                })
                            })
                            .map_err(|e| format!("serialise census: {e}"))
                    })
            }
            SeatOp::Overlap { a, b, clearance } => store
                .overlap(
                    &a.to_string_lossy(),
                    &b.to_string_lossy(),
                    clearance_all(clearance),
                )
                .and_then(|o| {
                    serde_json::to_value(&o).map_err(|e| format!("serialise overlap: {e}"))
                }),
        };
        match result {
            Ok(value) => print_json(value),
            Err(e) => {
                eprintln!("bloch: error: {}", e);
                std::process::exit(1);
            }
        }
        return;
    }

    if let Some(Command::LaneIngest {
        lane_records,
        manifest,
    }) = &args.command
    {
        match bloch::lane_ingest::ingest_bundle(lane_records, manifest, bloch::roadmap::now_epoch())
        {
            Ok(report) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".to_string())
                );
            }
            Err(e) => {
                eprintln!("bloch: error: {}", e);
                std::process::exit(1);
            }
        }
        return;
    }

    if let Some(Command::Facts { db, op }) = &args.command {
        let db = resolve_facts_db(db.as_deref(), None);
        match run_facts(&db, op) {
            Ok(value) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".to_string())
                );
            }
            Err(e) => {
                eprintln!("bloch: error: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    if let Some(Command::Truth { home, op }) = &args.command {
        match resolve_truth_home(home.as_deref()).and_then(|h| run_truth(&h, op)) {
            Ok(value) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".to_string())
                );
            }
            Err(e) => {
                eprintln!("bloch: error: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    if let Some(Command::Mailbox { home, op }) = &args.command {
        match resolve_truth_home(home.as_deref()).and_then(|h| run_mailbox(&h, op)) {
            Ok(value) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".to_string())
                );
            }
            Err(e) => {
                eprintln!("bloch: error: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    if let Some(Command::Serve {
        roots,
        policy,
        leases,
        ideas,
        board,
        outcomes,
        edit_records,
        seats,
        config,
        facts,
        profile,
    }) = &args.command
    {
        // XDG config file (Owner ruling 2026-12-15): serve
        // defaults come from $XDG_CONFIG_HOME/bloch/bloch.toml
        // (else ~/.config/bloch/bloch.toml) when the CLI does not
        // name them. Precedence: CLI flag > config file >
        // compiled-in default; the fact store additionally
        // honours $BLOCH_FACTS_DB between its flag and the file.
        // Signet stays environment-only by
        // design; its tap code is secret-class and never enters
        // the config file.
        let file = match load_serve_file_config(config.as_deref()) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("bloch: error: {e}");
                std::process::exit(1);
            }
        };
        let roots = if !roots.is_empty() {
            roots.clone()
        } else if !file.roots.is_empty() {
            file.roots.clone()
        } else {
            vec![PathBuf::from(".")]
        };
        let policy = policy.clone().or_else(|| file.policy.clone());
        let leases = leases.clone().or_else(|| file.leases.clone());
        let ideas = ideas.clone().or_else(|| file.ideas.clone());
        let board = board.clone().or_else(|| file.board.clone());
        let outcomes = outcomes.clone().or_else(|| file.outcomes.clone());
        let edit_records = edit_records.clone().or_else(|| file.edit_records.clone());
        let seats = seats.clone().or_else(|| file.seats.clone());
        let facts = resolve_facts_db(facts.as_deref(), file.facts.as_deref());
        // Profile resolution: flag > config file > compiled
        // default (core). An unknown spelling is a startup error,
        // never a silent fallback to either surface.
        let profile_raw: Option<String> = profile.clone().or_else(|| file.profile.clone());
        let profile = match profile_raw.as_deref() {
            Some(raw) => match bloch::server::Profile::parse(raw) {
                Some(parsed) => parsed,
                None => {
                    eprintln!(
                        "bloch: error: unknown profile '{raw}' (expected 'core' or 'full')"
                    );
                    std::process::exit(1);
                }
            },
            None => bloch::server::Profile::Core,
        };
        // Signet identity arm (bloch x signet integration,
        // 2026-12-02): configured by environment only
        // (BLOCH_SIGNET_CA_PUBLIC_HEX / BLOCH_SIGNETD_SOCKET /
        // BLOCH_SIGNET_OWNER_TAP_CODE). A configured-but-broken
        // arm is a startup error, never a silent legacy fallback.
        let signet = match bloch::signet::SignetConfig::from_env() {
            Ok(cfg) => cfg,
            Err(e) => {
                eprintln!("bloch: error: {e}");
                std::process::exit(1);
            }
        };
        let config = bloch::server::ServerConfig {
            profile,
            board_path: board.clone(),
            ideas_path: ideas.clone(),
            leases_path: leases.clone(),
            policy_path: policy.clone(),
            outcomes_path: outcomes.clone(),
            edit_records_path: edit_records.clone(),
            seats_path: seats.clone(),
            facts_path: Some(facts),
            index_dir: bloch::index::default_store_dir(),
            roots,
            signet,
        };
        if let Err(e) = bloch::server::serve_stdio(config) {
            eprintln!("bloch: error: {}", e);
            std::process::exit(1);
        }
        return;
    }

    if let Some(Command::Git { root, op }) = &args.command {
        let root = root.canonicalize().unwrap_or(root.clone());
        match op {
            GitOp::Status => {
                let (ahead, behind) = git_ahead_behind(&root);
                let branch = bloch::run_git(&root, &["branch", "--show-current"]);
                if !branch.is_empty() {
                    println!("branch: {}", branch);
                }
                if ahead > 0 || behind > 0 {
                    println!("ahead {}, behind {}", ahead, behind);
                }
                print!("{}", get_session_state(&root));
            }
            GitOp::Wip => {
                print!("{}", git_wip_detail(&root));
            }
        }
        return;
    }

    let root_arg = args.root.clone().unwrap_or_else(|| {
        eprintln!("bloch: error: <ROOT> is required when not using a subcommand");
        std::process::exit(2);
    });
    let root = root_arg.canonicalize().unwrap_or(root_arg.clone());

    let config = MapConfig {
        use_scip: args.scip,
    };
    let repo_map = match map_repo(&root, &config) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("bloch: error: {}", e);
            std::process::exit(1);
        }
    };
    if repo_map.used_scip {
        eprintln!("bloch: using SCIP index ({} files)", repo_map.files.len());
    }
    let per_file = repo_map.files;
    let files: Vec<PathBuf> = per_file.keys().map(|rel| root.join(rel)).collect();

    let mut name_df: HashMap<String, usize> = HashMap::new();
    for data in per_file.values() {
        if data.lang == "rust" {
            for d in &data.defs {
                *name_df.entry(d.name.clone()).or_insert(0) += 1;
            }
        }
    }

    let refs_outside = |home_rel: &str, kind: RefKind, key: &RefKey| -> usize {
        per_file
            .iter()
            .filter(|(rel, _)| *rel != home_rel)
            .map(|(_, data)| data.refs.get(kind, key))
            .sum()
    };

    let mut ranked: Vec<(f64, bool, String, Definition)> = Vec::new();
    for (rel, data) in &per_file {
        if data.lang != "rust" {
            continue;
        }
        for d in &data.defs {
            let df = *name_df.get(&d.name).unwrap_or(&1) as f64;
            let score = match (d.kind.as_str(), &d.impl_target) {
                ("fn", Some(t)) => {
                    let q = refs_outside(
                        rel,
                        RefKind::Call,
                        &RefKey::Call(d.name.clone(), Some(t.clone())),
                    ) + refs_outside(
                        rel,
                        RefKind::Call,
                        &RefKey::Call(d.name.clone(), Some("self".to_string())),
                    ) + refs_outside(
                        rel,
                        RefKind::Call,
                        &RefKey::Call(d.name.clone(), Some("Self".to_string())),
                    );
                    let bare = refs_outside(rel, RefKind::Call, &RefKey::Call(d.name.clone(), None))
                        as f64;
                    (q as f64 + bare) / df
                }
                ("fn", None) => {
                    let last_seg = data.modpath.last().cloned();
                    let q = last_seg
                        .map(|s| {
                            refs_outside(rel, RefKind::Call, &RefKey::Call(d.name.clone(), Some(s)))
                                as f64
                        })
                        .unwrap_or(0.0);
                    let bare = refs_outside(rel, RefKind::Call, &RefKey::Call(d.name.clone(), None))
                        as f64;
                    (q + bare) / df
                }
                ("struct" | "enum" | "trait", _) => {
                    refs_outside(rel, RefKind::Type, &RefKey::Single(d.name.clone())) as f64 / df
                }
                ("type", _) => {
                    let w = if d.impl_target.is_some() { 0.1 } else { 1.0 };
                    w * refs_outside(rel, RefKind::Type, &RefKey::Single(d.name.clone())) as f64
                        / df
                }
                ("mod", _) => {
                    refs_outside(rel, RefKind::Path, &RefKey::Single(d.name.clone())) as f64 / df
                }
                _ => refs_outside(rel, RefKind::Ident, &RefKey::Single(d.name.clone())) as f64 / df,
            };

            let boost = get_file_recency_boost(&root, rel, 2.0);

            let sboost = skill_boost(&data.lang, &active_skills);
            ranked.push((score * boost * sboost, d.is_pub, rel.clone(), d.clone()));
        }
    }

    ranked.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(b.1.cmp(&a.1))
    });

    let total_score: f64 = ranked.iter().map(|(s, _, _, _)| s.max(0.0)).sum();
    let ranked_probs: Vec<(f64, f64, bool, String, Definition)> = ranked
        .iter()
        .map(|(score, is_pub, rel, d)| {
            let prob = if total_score > 0.0 {
                score.max(0.0) / total_score
            } else {
                0.0
            };
            (*score, prob, *is_pub, rel.clone(), d.clone())
        })
        .collect();

    let mut lang_counts: HashMap<&str, usize> = HashMap::new();
    for data in per_file.values() {
        *lang_counts.entry(data.lang.as_str()).or_insert(0) += 1;
    }
    let mut lang_vec: Vec<(&str, usize)> = lang_counts.into_iter().collect();
    lang_vec.sort_by_key(|(l, _)| *l);
    let lang_summary: Vec<String> = lang_vec
        .iter()
        .map(|(l, c)| format!("{}:{}", l, c))
        .collect();

    let n_defs: usize = per_file.values().map(|d| d.defs.len()).sum();
    let n_rust_defs: usize = per_file
        .values()
        .filter(|d| d.lang == "rust")
        .map(|d| d.defs.len())
        .sum();

    let mut lines: Vec<String> = Vec::new();

    let session = get_session_state(&root);
    let memory = get_memory_context(&root, 3000);
    let test_status = get_test_status(&root, 800);
    let roadmap_section = get_roadmap_section(&root, 1200);

    if !session.is_empty()
        || !memory.is_empty()
        || !test_status.is_empty()
        || !roadmap_section.is_empty()
    {
        lines.push(format!("# {}", "=".repeat(60)));
        lines.push("# HANDOFF: where the last session left off".to_string());
        lines.push(format!("# {}", "=".repeat(60)));
        if !session.is_empty() {
            lines.push(String::new());
            lines.extend(session.lines().map(|l| l.to_string()));
        }
        if !memory.is_empty() {
            lines.push(String::new());
            lines.extend(memory.lines().map(|l| l.to_string()));
        }
        if !test_status.is_empty() {
            lines.push(String::new());
            lines.extend(test_status.lines().map(|l| l.to_string()));
        }
        if !roadmap_section.is_empty() {
            lines.push(String::new());
            lines.extend(roadmap_section.lines().map(|l| l.to_string()));
        }
        lines.push(String::new());
        lines.push(format!("# {}", "=".repeat(60)));
        lines.push("# CODE MAP".to_string());
        lines.push(format!("# {}", "=".repeat(60)));
        lines.push(String::new());
    }

    lines.push(format!("# bloch: {}", root.display()));
    lines.push(format!(
        "# {} files, {} definitions ({} rust), budget {} chars",
        files.len(),
        n_defs,
        n_rust_defs,
        args.budget
    ));
    lines.push(format!("# languages: {}", lang_summary.join(", ")));
    lines.push(String::new());

    let mut used: usize = lines.iter().map(|l| l.len() + 1).sum();
    let mut emitted: HashSet<String> = HashSet::new();
    let mut why_cache: HashMap<String, String> = HashMap::new();

    for (score, prob, is_pub, rel, d) in &ranked_probs {
        if *score <= 0.0 && !emitted.is_empty() {
            break;
        }
        let pub_s = if *is_pub { "pub " } else { "" };
        let impl_s = d
            .impl_target
            .as_ref()
            .map(|t| format!(" [impl {}]", t))
            .unwrap_or_default();
        let why = why_cache
            .entry(rel.clone())
            .or_insert_with(|| get_file_why(&root, rel, 160))
            .clone();
        let why_s = if why.is_empty() {
            String::new()
        } else {
            format!("  # why: {}", why)
        };
        let line = format!(
            "{}: {}{} {}{} :: {}  (p={:.3}, score={:.1}){}",
            rel, pub_s, d.kind, d.name, impl_s, d.sig, prob, score, why_s
        );
        if used + line.len() + 1 > args.budget && !emitted.is_empty() {
            break;
        }
        lines.push(line.clone());
        used += line.len() + 1;
        emitted.insert(rel.clone());
    }

    lines.push(String::new());
    lines.push("# non-rust structure:".to_string());
    let mut sorted_rels: Vec<&String> = per_file.keys().collect();
    sorted_rels.sort();
    'outer: for rel in sorted_rels {
        let data = &per_file[rel];
        if data.lang == "rust" || data.defs.is_empty() {
            continue;
        }
        for d in data.defs.iter().take(5) {
            let line = format!("{}: [{}] {} {} :: {}", rel, d.lang, d.kind, d.name, d.sig);
            if used + line.len() + 1 > args.budget {
                break 'outer;
            }
            lines.push(line.clone());
            used += line.len() + 1;
        }
    }

    lines.push(String::new());
    lines.push(format!("# table of contents: {} files", files.len()));
    let mut sorted_rels: Vec<&String> = per_file.keys().collect();
    sorted_rels.sort();
    for rel in sorted_rels {
        let data = &per_file[rel];
        lines.push(format!(
            "#   {} [{}] ({} defs)",
            rel,
            data.lang,
            data.defs.len()
        ));
    }

    if args.diff {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| format!("{}", d.as_secs()))
            .unwrap_or_default();
        let git_head = bloch::run_git(&root, &["rev-parse", "HEAD"]);
        let mut files_map = HashMap::new();
        for (rel, data) in &per_file {
            let names: Vec<String> = data.defs.iter().map(|d| d.name.clone()).collect();
            files_map.insert(rel.clone(), names);
        }
        let top_defs: Vec<(String, String, String, f64)> = ranked_probs
            .iter()
            .take(20)
            .map(|(_, prob, _, rel, d)| (rel.clone(), d.name.clone(), d.kind.clone(), *prob))
            .collect();
        let mut languages = HashMap::new();
        for data in per_file.values() {
            *languages.entry(data.lang.clone()).or_insert(0) += 1;
        }
        let current = CachedMap {
            timestamp: timestamp.clone(),
            git_head: git_head.clone(),
            files: files_map,
            top_defs,
            languages,
        };
        match read_memory_cache(&root) {
            Ok(Some(old)) => {
                let mut diff = diff_maps(&old, &current);
                let roadmap_movement = roadmap_diff_section(&root);
                if !roadmap_movement.is_empty() {
                    diff.push_str(&roadmap_movement);
                }
                if args.out == "-" {
                    print!("{}", diff);
                } else {
                    fs::write(&args.out, &diff).expect("write output");
                }
            }
            Ok(None) => {
                eprintln!("bloch: no cached map found at .ai/memory/bloch-last.json");
                eprintln!("bloch: run with --update-memory first to create one");
                std::process::exit(1);
            }
            Err(e) => {
                eprintln!("bloch: error reading cache: {}", e);
                eprintln!("bloch: cache may be corrupt; delete .ai/memory/bloch-last.json and re-run with --update-memory");
                std::process::exit(1);
            }
        }
        return;
    }

    if args.sphere {
        let mut recency_map = HashMap::new();
        let mut visibility_map = HashMap::new();
        for (_score, _prob, _pub, rel, d) in &ranked_probs {
            let key = format!("{}::{}", rel, d.name);
            let boost = get_file_recency_boost(&root, rel, 2.0);
            let rec_norm = ((boost - 1.0) / 1.0).clamp(0.0, 1.0);
            recency_map.insert(key.clone(), rec_norm);

            visibility_map.insert(key, if d.is_pub { 1.0 } else { 0.0 });
        }
        let sphere = render_sphere(
            &ranked_probs,
            &recency_map,
            &visibility_map,
            args.sphere_points,
        );
        lines.push(String::new());
        lines.extend(sphere.lines().map(|l| l.to_string()));
    }

    let out = lines.join("\n") + "\n";
    if args.out == "-" {
        print!("{}", out);
    } else {
        fs::write(&args.out, &out).expect("write output");
    }

    if args.update_memory {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| format!("{}", d.as_secs()))
            .unwrap_or_default();
        let git_head = bloch::run_git(&root, &["rev-parse", "HEAD"]);
        let mut files_map = HashMap::new();
        for (rel, data) in &per_file {
            let names: Vec<String> = data.defs.iter().map(|d| d.name.clone()).collect();
            files_map.insert(rel.clone(), names);
        }
        let top_defs: Vec<(String, String, String, f64)> = ranked_probs
            .iter()
            .take(20)
            .map(|(_, prob, _, rel, d)| (rel.clone(), d.name.clone(), d.kind.clone(), *prob))
            .collect();
        let mut languages = HashMap::new();
        for data in per_file.values() {
            *languages.entry(data.lang.clone()).or_insert(0) += 1;
        }
        let cached = CachedMap {
            timestamp,
            git_head,
            files: files_map,
            top_defs,
            languages,
        };
        match write_memory_summary(&root, &cached) {
            Ok(p) => eprintln!("bloch: wrote {}", p.display()),
            Err(e) => eprintln!("bloch: failed to write summary: {}", e),
        }
        match write_memory_cache(&root, &cached) {
            Ok(p) => eprintln!("bloch: wrote {}", p.display()),
            Err(e) => eprintln!("bloch: failed to write cache: {}", e),
        }
        match write_roadmap_cache(&root) {
            Ok(Some(p)) => eprintln!("bloch: wrote {}", p.display()),
            Ok(None) => {}
            Err(e) => eprintln!("bloch: failed to write roadmap cache: {}", e),
        }
    }
    eprintln!(
        "bloch: {} files, {} defs, {} rust files in budget, {} chars",
        files.len(),
        n_defs,
        emitted.len(),
        out.len()
    );
}

#[cfg(test)]
mod manifest_tests {
    use super::embedded_manifest;

    #[test]
    fn embedded_documents_match_package_version_and_binary_name() {
        let manifest = embedded_manifest().expect("parse embedded JSON documents");
        assert_eq!(
            manifest["server_json"]["version"],
            env!("CARGO_PKG_VERSION")
        );
        // Agent cards use a display name. crates.io uses the package name blochs.
        assert!(manifest["agent_card"]["name"]
            .as_str()
            .expect("agent card display name")
            .eq_ignore_ascii_case(env!("CARGO_CRATE_NAME")));
    }
}

#[cfg(test)]
mod xdg_config_tests {
    use super::*;

    #[test]
    fn serve_file_config_parses_and_refuses_unknown_keys() {
        let cfg: ServeFileConfig = toml::from_str(
            "roots = [\"/a\", \"/b\"]\nboard = \"/x/TRACKER.md\"\nseats = \"/x/seats.json\"\nfacts = \"/x/facts.sqlite\"\nprofile = \"full\"\n",
        )
        .expect("parse");
        assert_eq!(cfg.roots.len(), 2);
        assert_eq!(
            cfg.board.as_deref(),
            Some(std::path::Path::new("/x/TRACKER.md"))
        );
        assert_eq!(
            cfg.facts.as_deref(),
            Some(std::path::Path::new("/x/facts.sqlite"))
        );
        assert_eq!(cfg.profile.as_deref(), Some("full"));
        assert!(toml::from_str::<ServeFileConfig>("bogus = 1\n").is_err());
        // The signet tap code has no file key by design.
        assert!(toml::from_str::<ServeFileConfig>("signet_owner_tap_code = \"x\"\n").is_err());
    }

    #[test]
    fn fact_store_resolution_is_flag_env_file_default() {
        let flag = std::path::Path::new("/flag.sqlite");
        let env = PathBuf::from("/env.sqlite");
        let file = std::path::Path::new("/file.sqlite");
        assert_eq!(
            resolve_facts_db_with(Some(flag), Some(env.clone()), Some(file)),
            flag
        );
        assert_eq!(
            resolve_facts_db_with(None, Some(env), Some(file)),
            PathBuf::from("/env.sqlite")
        );
        assert_eq!(resolve_facts_db_with(None, None, Some(file)), file);
        assert_eq!(resolve_facts_db_with(None, None, None), default_facts_db());
    }
}

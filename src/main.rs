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
    /// The promotion journal: verify, fold, anchor staleness (design: docs/journal.md)
    Journal {
        /// Root of the repository (defaults to current directory)
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[command(subcommand)]
        op: JournalOp,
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
enum JournalOp {
    /// Verify the journal: entry hashes, the seal chain, fold digests
    Verify,
    /// Fold old live entries under a new checkpoint entry (nothing is deleted)
    Fold {
        /// Newest live promotion entries to keep unfolded
        #[arg(long, default_value_t = bloch::journal::DEFAULT_FOLD_KEEP)]
        keep: usize,
    },
    /// Anchor staleness between two SCIP indexes, or two commits with an indexer
    Staleness {
        /// Base index file (index-file mode; provenance is caller-asserted)
        #[arg(long)]
        base_index: Option<PathBuf>,
        /// Head index file (index-file mode)
        #[arg(long)]
        head_index: Option<PathBuf>,
        /// Base commit (commit mode: the index is generated in a worktree)
        #[arg(long)]
        base_commit: Option<String>,
        /// Head commit (commit mode)
        #[arg(long)]
        head_commit: Option<String>,
        /// Indexer command run inside each commit's worktree (commit mode)
        #[arg(long)]
        indexer: Option<String>,
    },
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
                Ok(msg) => {
                    eprintln!("bloch: {}", msg);
                    // Journal append (design: docs/journal.md
                    // §2): the CLI face journals its promotions
                    // too, in marked form (via: cli, no
                    // attestation arm), so the repo's record
                    // stays complete. The candidate bytes are
                    // read back from the archive the promote
                    // just moved them to.
                    let archived = mem_dir.join("archive").join(file);
                    let journaled = std::fs::read_to_string(&archived).and_then(|body| {
                        let stamp = bloch::parse_label_frontmatter(
                            &body,
                            bloch::repo_lane(&root),
                        );
                        let bound = bloch::verify_proposal_hash(&body)
                            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
                        let anchors = bloch::journal::parse_anchors(&body);
                        let check = bloch::journal::check_anchors(&root, &anchors);
                        let now = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_secs() as i64)
                            .unwrap_or(0);
                        let head = bloch::run_git(&root, &["rev-parse", "HEAD"]);
                        bloch::journal::append_promotion(
                            &root,
                            &bloch::journal::PromotionRecord {
                                at_epoch: now,
                                target: to.clone(),
                                sha256: bound.clone(),
                                proposed_sha256: bound,
                                promoter: "cli".to_string(),
                                origin_lane: stamp.origin_lane.as_str().to_string(),
                                content_label: stamp.content_label.as_str().to_string(),
                                via: "cli".to_string(),
                                attestation_fields: vec![(
                                    "attestation".to_string(),
                                    "none".to_string(),
                                )],
                                promote_commit: {
                                    let h = head.trim();
                                    if h.is_empty() {
                                        "none".to_string()
                                    } else {
                                        h.to_string()
                                    }
                                },
                                anchors: anchors.clone(),
                                anchor_check: check.state.clone(),
                                anchors_verified: check.verified,
                                anchors_unresolved: check.unresolved.clone(),
                                env: bloch::journal::repo_env(&root),
                                supersedes: None,
                                body,
                            },
                        )
                        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
                    });
                    match journaled {
                        Ok(name) => eprintln!("bloch: journal entry {}", name),
                        Err(e) => {
                            eprintln!(
                                "bloch: journal_append_failed: the promotion landed, but its journal entry could not be written: {}",
                                e
                            );
                            std::process::exit(1);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("bloch: error: {}", e);
                    std::process::exit(1);
                }
            },
        }
        return;
    }

    if let Some(Command::Journal { root, op }) = &args.command {
        let root = root.canonicalize().unwrap_or(root.clone());
        match op {
            JournalOp::Verify => match bloch::journal::verify_journal(&root) {
                Ok(r) => println!(
                    "journal ok: {} live, {} folded, {} checkpoints, digest {}",
                    r.live, r.folded, r.checkpoints, r.digest
                ),
                Err(e) => {
                    eprintln!("bloch: {}", e);
                    std::process::exit(1);
                }
            },
            JournalOp::Fold { keep } => {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                match bloch::journal::fold_journal(&root, *keep, now) {
                    Ok((ckpt, moved)) => {
                        println!("folded {} entries under checkpoint {}", moved, ckpt)
                    }
                    Err(e) => {
                        eprintln!("bloch: {}", e);
                        std::process::exit(1);
                    }
                }
            }
            JournalOp::Staleness {
                base_index,
                head_index,
                base_commit,
                head_commit,
                indexer,
            } => {
                let mut base_defs: Option<std::collections::HashMap<String, bloch::ScipDefinition>> =
                    None;
                let mut head_defs: Option<std::collections::HashMap<String, bloch::ScipDefinition>> =
                    None;
                if let (Some(b), Some(h)) = (base_index, head_index) {
                    // Index-file mode: provenance is the
                    // caller's assertion; both files' hashes
                    // are stamped into the output so a mix-up
                    // stays visible (design §8).
                    for (label, p) in [("base", b), ("head", h)] {
                        match std::fs::read(p) {
                            Ok(bytes) => println!(
                                "{} index {} sha256 {}",
                                label,
                                p.display(),
                                bloch::content_sha256(&bytes)
                            ),
                            Err(e) => {
                                eprintln!("bloch: cannot read {} index {}: {}", label, p.display(), e);
                                std::process::exit(1);
                            }
                        }
                    }
                    base_defs = bloch::scip_definitions_at(b);
                    head_defs = bloch::scip_definitions_at(h);
                    if base_defs.is_none() || head_defs.is_none() {
                        eprintln!(
                            "bloch: journal_staleness_index_unreadable: an index file did not parse or names no symbols"
                        );
                        std::process::exit(1);
                    }
                } else if let (Some(bc), Some(hc)) = (base_commit, head_commit) {
                    match bloch::journal::index_for_commit(&root, bc, indexer.as_deref()) {
                        Ok(d) => base_defs = d,
                        Err(e) => {
                            eprintln!("bloch: {}", e);
                            std::process::exit(1);
                        }
                    }
                    match bloch::journal::index_for_commit(&root, hc, indexer.as_deref()) {
                        Ok(d) => head_defs = d,
                        Err(e) => {
                            eprintln!("bloch: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
                let entries = bloch::journal::anchored_entries(&root);
                if entries.is_empty() {
                    println!("(no anchored journal entries)");
                }
                for (file, anchors) in &entries {
                    println!("{}", file);
                    for (anchor, verdict) in bloch::journal::staleness_verdicts(
                        base_defs.as_ref(),
                        head_defs.as_ref(),
                        anchors,
                    ) {
                        println!("  {} {}", verdict.render(), anchor);
                    }
                }
            }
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

    if let Some(Command::Serve {
        roots,
        policy,
        leases,
        ideas,
        board,
        outcomes,
        edit_records,
    }) = &args.command
    {
        let roots = if roots.is_empty() {
            vec![PathBuf::from(".")]
        } else {
            roots.clone()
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
            board_path: board.clone(),
            ideas_path: ideas.clone(),
            leases_path: leases.clone(),
            policy_path: policy.clone(),
            outcomes_path: outcomes.clone(),
            edit_records_path: edit_records.clone(),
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
            journal: None,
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
            journal: bloch::journal::journal_cache(&root),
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

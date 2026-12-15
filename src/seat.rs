//! Seat registry (SCIP Freshness + Seat Registry Programme, Phase C;
//! Owner ruling 2026-12-15): governed records of the estate's working
//! seats — the directories where estate work happens.
//!
//! A SEAT is a working directory: a git worktree (mirror-linked or
//! standalone) or a lane seat dir (e.g. `~/.work/seats/<name>`,
//! `~/.local/share/pax/<lane>`). A registration records the seat path,
//! its repo identity (remote URL) when git-backed, branch, base commit
//! (the commit the seat diverged from), purpose, tracker entry, a birth
//! label stamp under bloch law (`origin_lane` + `content_label` +
//! `evidence`, decided by [`crate::roadmap::decide_content_label`] from
//! the seat repo's own lane), the registration time, and a lifecycle
//! state (`live` / `closed`).
//!
//! WHY A NEW STORE, not the edit-record store: the seat shape was
//! assessed against [`crate::editrecord`] first, and it does not fit,
//! for two code-level reasons. (1) Field shape: an edit record is
//! `subjects` / `answer` / `source` — verbatim trigger strings and a
//! fact payload for model-context injection; a seat's fields (path,
//! branch, base commit, lifecycle, close-out divergence) have no home
//! in that shape without smuggling structured data through the answer
//! string. (2) The label gate: the edit-record store REFUSES any
//! record whose decided label is nsfw at write and refuses to load a
//! store containing one (`nsfw_label_refused` / corrupt-at-load),
//! because its payloads are injected into model context. A seat
//! registry must hold BOTH lanes' seats — an nsfw-lane seat is a
//! legitimate registry entry — with visibility governed at READ time
//! by caller clearance, the precedent the outcome ledger already sets
//! (`outcome_list` is lane-gated, not write-refused). So this module
//! is the smallest new store that follows the edit-record store's
//! conventions exactly: one JSON document, format-versioned, bounded,
//! validated fail-closed on load, rewritten atomically on every
//! mutation (a refused mutation leaves the store byte-identical).
//!
//! Visibility (bloch law, SPEC §9.1): a seat's visibility follows its
//! content label, never its origin lane. [`SeatStore::census`] and
//! [`SeatStore::overlap`] take the caller's clearance: general-only
//! callers see sfw-labelled seats only; an nsfw-labelled seat is
//! absent — including its purpose — from a general census, and an
//! overlap naming one is refused as not found, so existence does not
//! leak either. Unregistered seat-shaped directories found by the
//! census sweep carry no registration and therefore no purpose; the
//! sweep reports path + git facts only, under any clearance.
//!
//! Symbol-level overlap (W1, fidelity-tooling tranche 2026-12-15;
//! the Phase C follow-on of record): when the content-addressed SCIP
//! index store (`~/.local/share/scip-index-store/<owner>/<repo>/
//! <git-tree-hash>/`, Phase B) holds an entry for one of a seat's
//! generations — its HEAD tree first, its base tree as fallback —
//! the overlap also intersects the symbols each seat touches: the
//! symbols defined or occurring in the seat's touched files per that
//! generation's index documents. The generation actually used is
//! reported per seat; when either seat cannot resolve, the result
//! stays at the file level and says so explicitly
//! (`symbol_level: "unavailable"` plus a per-seat reason) — the
//! downgrade is never silent. See [`SeatOverlap`].

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::roadmap::{decide_content_label, repo_lane, ContentLabel, Lane};
use crate::McpRefusal;

/// Store format version written and required on read.
pub const SEAT_STORE_FORMAT_VERSION: u32 = 1;
/// Maximum seats held in one store.
pub const SEATS_MAX: usize = 10_000;
/// Maximum bytes of one store file read back.
pub const SEAT_STORE_FILE_MAX_BYTES: u64 = 8 * 1024 * 1024;
/// Maximum characters in a seat path string.
pub const PATH_MAX_CHARS: usize = 4_096;
/// Maximum characters in a purpose string.
pub const PURPOSE_MAX_CHARS: usize = 2_000;
/// Maximum characters in a tracker entry string.
pub const TRACKER_MAX_CHARS: usize = 256;
/// Maximum characters in label evidence.
pub const SEAT_EVIDENCE_MAX_CHARS: usize = 512;
/// Maximum files listed in one seat's touched set.
pub const TOUCHED_FILES_MAX: usize = 100_000;
/// Maximum bytes of one SCIP index file read from the index store.
pub const SCIP_INDEX_FILE_MAX_BYTES: u64 = 512 * 1024 * 1024;
/// Maximum distinct symbols collected for one seat.
pub const SEAT_SYMBOLS_MAX: usize = 1_000_000;
/// Maximum shared symbols reported in one overlap result.
pub const SHARED_SYMBOLS_MAX: usize = 100_000;

/// Lifecycle state of a seat, as stored (stable lowercase names).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatState {
    /// Registered and (as far as the registry knows) in use.
    Live,
    /// Closed out; final head + divergence are recorded.
    Closed,
}

impl SeatState {
    /// Stable lowercase name.
    pub fn as_str(&self) -> &'static str {
        match self {
            SeatState::Live => "live",
            SeatState::Closed => "closed",
        }
    }

    /// Parse a stored state name.
    pub fn parse(s: &str) -> Option<SeatState> {
        match s.trim().to_ascii_lowercase().as_str() {
            "live" => Some(SeatState::Live),
            "closed" => Some(SeatState::Closed),
            _ => None,
        }
    }
}

/// One seat registration, as stored. Lane and label are stored under
/// their stable lowercase names and parsed back through the roadmap
/// types on load (fail-closed: an unparseable stamp is a corrupt
/// store, never a defaulted label).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeatRecord {
    /// Canonical seat directory path (the registration key).
    pub path: String,
    /// Git top-level of the seat, when git-backed.
    pub repo_root: Option<String>,
    /// Repo identity: the `origin` remote URL, when git-backed with a
    /// remote (else the first remote's URL, else none).
    pub repo_remote: Option<String>,
    /// Branch checked out at registration (or last re-registration).
    pub branch: Option<String>,
    /// The commit the seat diverged from: caller-supplied at
    /// registration, else the head at registration time.
    pub base_commit: Option<String>,
    /// Free-text purpose of the seat.
    pub purpose: String,
    /// Tracker entry: the lane / task identifier that owns the seat.
    pub tracker: String,
    /// Birth lane: the seat repo's own lane at registration.
    pub origin_lane: String,
    /// Birth content label, decided at registration under bloch law.
    pub content_label: String,
    /// Evidence cited for the birth label.
    pub evidence: String,
    /// Lifecycle state: `live` or `closed`.
    pub state: String,
    /// Registration time, Unix epoch seconds (preserved across
    /// re-registration updates).
    pub registered_epoch: i64,
    /// Last update time, Unix epoch seconds.
    pub updated_epoch: i64,
    /// Close time, Unix epoch seconds, once closed.
    pub closed_epoch: Option<i64>,
    /// Head commit recorded at close.
    pub final_head: Option<String>,
    /// Commits ahead of base recorded at close.
    pub final_ahead: Option<u64>,
    /// Commits behind base recorded at close.
    pub final_behind: Option<u64>,
}

impl SeatRecord {
    /// The record's birth lane, parsed from its stored stamp.
    pub fn lane(&self) -> Option<Lane> {
        Lane::parse(&self.origin_lane)
    }

    /// The record's birth content label, parsed from its stamp.
    pub fn label(&self) -> Option<ContentLabel> {
        ContentLabel::parse(&self.content_label)
    }

    /// The record's lifecycle state, parsed from its stored name.
    pub fn seat_state(&self) -> Option<SeatState> {
        SeatState::parse(&self.state)
    }
}

/// Caller-supplied fields for register. The label is a *claim*: the
/// store decides the effective label from the claim plus evidence
/// under [`decide_content_label`], with the seat repo's lane as the
/// origin.
#[derive(Debug, Clone, PartialEq)]
pub struct SeatInput {
    /// Seat directory (must exist).
    pub path: String,
    /// Free-text purpose (required, never empty).
    pub purpose: String,
    /// Tracker entry (required, never empty).
    pub tracker: String,
    /// Base commit override; absent = the seat's head at registration
    /// (or the stored base, on re-registration of a live seat).
    pub base_commit: Option<String>,
    /// Claimed content label, if any.
    pub claimed_label: Option<ContentLabel>,
    /// Evidence for the claimed label.
    pub label_evidence: String,
}

/// Live git facts about one seat, computed at census / close time.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SeatLiveFacts {
    /// Head commit right now (none when not git-backed or the repo
    /// has no commits).
    pub head: Option<String>,
    /// Branch checked out right now.
    pub branch: Option<String>,
    /// Commits in head that are not in base (none when the base does
    /// not resolve in this repo).
    pub ahead: Option<u64>,
    /// Commits in base that are not in head.
    pub behind: Option<u64>,
    /// Files touched relative to base: committed (base..head),
    /// working-tree (vs head), and untracked, unioned and sorted.
    pub touched_files: Vec<String>,
    /// Total bytes of uncommitted content: modified-vs-head plus
    /// untracked files, by file length.
    pub uncommitted_bytes: u64,
    /// Number of files carrying uncommitted content.
    pub uncommitted_files: usize,
}

/// One census row: the stored registration plus its live facts.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SeatCensusEntry {
    /// The stored registration.
    pub seat: SeatRecord,
    /// Live git facts (all-empty when the seat path is gone or not
    /// git-backed).
    pub live: SeatLiveFacts,
}

/// A seat-shaped directory found by the sweep that is NOT registered.
/// Carries path + git facts only — an unregistered seat has no
/// registration, so there is no purpose to leak.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UnregisteredSeat {
    /// The directory, as found under a swept root.
    pub path: String,
    /// Branch checked out there, when git-backed.
    pub branch: Option<String>,
    /// Head commit there, when git-backed.
    pub head: Option<String>,
}

/// The census result: registered seats visible to the caller, plus
/// (when sweeping) the unregistered seat-shaped directories.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SeatCensus {
    /// Registered seats visible under the caller's clearance.
    pub seats: Vec<SeatCensusEntry>,
    /// Unregistered seat-shaped directories (sweep only; empty when
    /// no sweep was run).
    pub unregistered: Vec<UnregisteredSeat>,
}

/// One symbol both seats touch, with each seat's role in it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SharedSymbol {
    /// The SCIP symbol string (the index's own identity for the
    /// symbol; `local …` symbols never appear — they are
    /// document-scoped and cannot be shared across files).
    pub symbol: String,
    /// Seat A's role: `defined` (defined in a file A touched) or
    /// `referenced` (occurs there without a definition).
    pub a_role: String,
    /// Seat B's role, same vocabulary as `a_role`.
    pub b_role: String,
}

/// The overlap result for two live seats of one repo.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SeatOverlap {
    /// First seat path (as registered).
    pub a: String,
    /// Second seat path (as registered).
    pub b: String,
    /// Files BOTH seats touched relative to their bases, sorted.
    /// Always computed — the file level is the floor.
    pub shared_files: Vec<String>,
    /// Granularity actually used: `symbol` when both seats resolved
    /// a SCIP store generation (the symbol intersection below is
    /// populated), else `file` (git diff against base only).
    pub level: String,
    /// A SCIP store entry for one of seat A's generations (HEAD tree
    /// or base tree) is present in the index store.
    pub scip_index_a: bool,
    /// A SCIP store entry for one of seat B's generations is present.
    pub scip_index_b: bool,
    /// Symbol-level availability, stated explicitly on every result:
    /// `available` or `unavailable`. When `unavailable`, the answer
    /// is the file-level floor and `symbol_unavailable_reason` says
    /// why — the downgrade is never silent.
    pub symbol_level: String,
    /// Why the symbol level is unavailable: `seat_a:<reason>` /
    /// `seat_b:<reason>` entries joined by `;`, naming each failing
    /// seat, with reason `no_repo_remote`, `no_store_entry`, or
    /// `corrupt_index`. Null when the symbol level is available.
    pub symbol_unavailable_reason: Option<String>,
    /// The git tree hash of the store generation used for seat A
    /// (its HEAD tree, or its base tree when the HEAD generation has
    /// no entry). Null when seat A did not resolve.
    pub generation_a: Option<String>,
    /// The git tree hash of the store generation used for seat B.
    pub generation_b: Option<String>,
    /// Symbols BOTH seats touch (defined or occurring in their
    /// touched files per their resolved generations' indexes),
    /// sorted by symbol string. Empty when the symbol level is
    /// unavailable.
    pub shared_symbols: Vec<SharedSymbol>,
    /// True when the shared-symbol set exceeded
    /// [`SHARED_SYMBOLS_MAX`] and was truncated to the bound.
    pub shared_symbols_truncated: bool,
}

/// The on-disk document: a version stamp plus the seat set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct SeatStoreFile {
    version: u32,
    seats: Vec<SeatRecord>,
}

/// A handle on one seat store file.
#[derive(Debug, Clone)]
pub struct SeatStore {
    path: PathBuf,
}

impl SeatStore {
    /// Open the store at `path`. A missing file is an empty store;
    /// the file is created on first write.
    pub fn open(path: &Path) -> SeatStore {
        SeatStore {
            path: path.to_path_buf(),
        }
    }

    /// The store file this handle writes.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Load and validate every record. Missing file → empty.
    /// Present but unparseable, mis-stamped, or over-bound →
    /// `corrupt_seat_store`, naming the cause; nothing is defaulted
    /// and nothing is skipped.
    pub fn load(&self) -> Result<Vec<SeatRecord>, String> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let meta = std::fs::metadata(&self.path)
            .map_err(|e| corrupt(&format!("stat {}: {e}", self.path.display())))?;
        if meta.len() > SEAT_STORE_FILE_MAX_BYTES {
            return Err(corrupt(&format!(
                "store file is {} bytes, over the {SEAT_STORE_FILE_MAX_BYTES}-byte bound",
                meta.len()
            )));
        }
        let text = std::fs::read_to_string(&self.path)
            .map_err(|e| corrupt(&format!("read {}: {e}", self.path.display())))?;
        let file: SeatStoreFile = serde_json::from_str(&text)
            .map_err(|e| corrupt(&format!("parse {}: {e}", self.path.display())))?;
        if file.version != SEAT_STORE_FORMAT_VERSION {
            return Err(corrupt(&format!(
                "store format version {} is not {SEAT_STORE_FORMAT_VERSION}",
                file.version
            )));
        }
        if file.seats.len() > SEATS_MAX {
            return Err(corrupt(&format!(
                "store holds {} seats, over the {SEATS_MAX} bound",
                file.seats.len()
            )));
        }
        let mut seen: Vec<&str> = Vec::with_capacity(file.seats.len());
        for seat in &file.seats {
            validate_stored_seat(seat)?;
            if seen.contains(&seat.path.as_str()) {
                return Err(corrupt(&format!(
                    "duplicate seat path '{}' in store",
                    seat.path
                )));
            }
            seen.push(seat.path.as_str());
        }
        Ok(file.seats)
    }

    /// Register a seat, or update the existing registration for the
    /// same path (re-registering never duplicates). Refuses (store
    /// untouched) when the path does not exist or the fields are
    /// invalid. Git facts (repo root, remote, branch, head) are
    /// probed from the seat itself; the base is the caller's override,
    /// else — on re-registration — the stored base, else the current
    /// head. The label is decided from the seat repo's own lane.
    pub fn register(&self, input: &SeatInput, now_epoch: i64) -> Result<SeatRecord, String> {
        validate_input(input)?;
        let seat_dir = Path::new(&input.path);
        if !seat_dir.is_dir() {
            return Err(invalid(&format!(
                "seat path '{}' does not exist or is not a directory",
                input.path
            )));
        }
        let canonical = seat_dir
            .canonicalize()
            .map_err(|e| invalid(&format!("canonicalise '{}': {e}", input.path)))?;
        let canonical_str = canonical.to_string_lossy().to_string();
        let facts = probe_seat(&canonical);
        let origin = repo_lane(&canonical);
        let stamp = decide_content_label(origin, input.claimed_label, &input.label_evidence);
        let mut seats = self.load()?;
        if let Some(existing) = seats.iter_mut().find(|s| s.path == canonical_str) {
            existing.repo_root = facts.repo_root;
            existing.repo_remote = facts.repo_remote;
            existing.branch = facts.branch;
            existing.base_commit = input
                .base_commit
                .clone()
                .or_else(|| existing.base_commit.clone())
                .or(facts.head);
            existing.purpose = input.purpose.clone();
            existing.tracker = input.tracker.clone();
            existing.origin_lane = stamp.origin_lane.as_str().to_string();
            existing.content_label = stamp.content_label.as_str().to_string();
            existing.evidence = stamp.evidence;
            existing.state = SeatState::Live.as_str().to_string();
            existing.updated_epoch = now_epoch;
            existing.closed_epoch = None;
            existing.final_head = None;
            existing.final_ahead = None;
            existing.final_behind = None;
            let updated = existing.clone();
            self.save(&seats)?;
            return Ok(updated);
        }
        if seats.len() >= SEATS_MAX {
            return Err(invalid(&format!(
                "store already holds the maximum {SEATS_MAX} seats"
            )));
        }
        let record = SeatRecord {
            path: canonical_str,
            repo_root: facts.repo_root,
            repo_remote: facts.repo_remote,
            branch: facts.branch,
            base_commit: input.base_commit.clone().or(facts.head),
            purpose: input.purpose.clone(),
            tracker: input.tracker.clone(),
            origin_lane: stamp.origin_lane.as_str().to_string(),
            content_label: stamp.content_label.as_str().to_string(),
            evidence: stamp.evidence,
            state: SeatState::Live.as_str().to_string(),
            registered_epoch: now_epoch,
            updated_epoch: now_epoch,
            closed_epoch: None,
            final_head: None,
            final_ahead: None,
            final_behind: None,
        };
        seats.push(record.clone());
        self.save(&seats)?;
        Ok(record)
    }

    /// Close a seat: mark it closed and record the final head commit
    /// plus divergence against its base at close. An unregistered
    /// path is `seat_not_found`, never a silent no-op.
    pub fn close(&self, path: &str, now_epoch: i64) -> Result<SeatRecord, String> {
        let key = lookup_key(path);
        let mut seats = self.load()?;
        let idx = seats
            .iter()
            .position(|s| s.path == key)
            .ok_or_else(|| not_found(path))?;
        let seat_dir = PathBuf::from(&seats[idx].path);
        let live = live_facts(&seat_dir, seats[idx].base_commit.as_deref());
        seats[idx].state = SeatState::Closed.as_str().to_string();
        seats[idx].closed_epoch = Some(now_epoch);
        seats[idx].updated_epoch = now_epoch;
        seats[idx].final_head = live.head;
        seats[idx].final_ahead = live.ahead;
        seats[idx].final_behind = live.behind;
        let closed = seats[idx].clone();
        self.save(&seats)?;
        Ok(closed)
    }

    /// Every registration, sorted by path (the store's canonical
    /// order), unfiltered — callers apply clearance themselves via
    /// [`SeatRecord::label`] + [`label_visible`].
    pub fn list(&self) -> Result<Vec<SeatRecord>, String> {
        let mut seats = self.load()?;
        seats.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(seats)
    }

    /// Census: the registered seats visible to the caller's clearance
    /// (live only, unless `include_closed`), each with live git facts,
    /// plus — when `sweep_roots` is non-empty — the seat-shaped
    /// directories under those roots that are NOT registered.
    pub fn census(
        &self,
        clearance_all: bool,
        include_closed: bool,
        sweep_roots: &[PathBuf],
    ) -> Result<SeatCensus, String> {
        let seats = self.list()?;
        let mut entries: Vec<SeatCensusEntry> = Vec::new();
        for seat in &seats {
            let label = seat.label().ok_or_else(|| {
                corrupt(&format!("seat '{}' has an unparseable label", seat.path))
            })?;
            if !label_visible(label, clearance_all) {
                continue;
            }
            if seat.seat_state() == Some(SeatState::Closed) && !include_closed {
                continue;
            }
            let live = live_facts(Path::new(&seat.path), seat.base_commit.as_deref());
            entries.push(SeatCensusEntry {
                seat: seat.clone(),
                live,
            });
        }
        let unregistered = if sweep_roots.is_empty() {
            Vec::new()
        } else {
            sweep_unregistered(&seats, sweep_roots)
        };
        Ok(SeatCensus {
            seats: entries,
            unregistered,
        })
    }

    /// Overlap: the files both named live seats touched relative to
    /// their bases, plus — when the SCIP index store resolves a
    /// generation for both seats — the symbols both seats touch.
    /// Both seats must be registered, live, and visible to the
    /// caller's clearance — an invisible seat is reported as not
    /// found, so its existence never leaks through this op. The
    /// index store is the default estate store (see
    /// [`scip_store_root`]).
    pub fn overlap(&self, a: &str, b: &str, clearance_all: bool) -> Result<SeatOverlap, String> {
        self.overlap_with_store(a, b, clearance_all, scip_store_root().as_deref())
    }

    /// Overlap against an explicit SCIP index store root (none =
    /// symbol level unavailable). This is the single implementation
    /// both faces ride: the CLI and the MCP tool call
    /// [`SeatStore::overlap`], which delegates here, so the surfaces
    /// cannot diverge.
    pub fn overlap_with_store(
        &self,
        a: &str,
        b: &str,
        clearance_all: bool,
        store_root: Option<&Path>,
    ) -> Result<SeatOverlap, String> {
        let seats = self.list()?;
        let find = |raw: &str| -> Result<&SeatRecord, String> {
            let key = lookup_key(raw);
            let seat = seats
                .iter()
                .find(|s| s.path == key)
                .ok_or_else(|| not_found(raw))?;
            let label = seat.label().ok_or_else(|| {
                corrupt(&format!("seat '{}' has an unparseable label", seat.path))
            })?;
            if !label_visible(label, clearance_all) || seat.seat_state() != Some(SeatState::Live) {
                return Err(not_found(raw));
            }
            Ok(seat)
        };
        let seat_a = find(a)?.clone();
        let seat_b = find(b)?.clone();
        let facts_a = live_facts(Path::new(&seat_a.path), seat_a.base_commit.as_deref());
        let facts_b = live_facts(Path::new(&seat_b.path), seat_b.base_commit.as_deref());
        let set_b: BTreeSet<&String> = facts_b.touched_files.iter().collect();
        let shared: Vec<String> = facts_a
            .touched_files
            .iter()
            .filter(|f| set_b.contains(f))
            .cloned()
            .collect();
        let res_a = resolve_seat_symbols(store_root, &seat_a, &facts_a);
        let res_b = resolve_seat_symbols(store_root, &seat_b, &facts_b);
        let scip_index_a = res_a.present;
        let scip_index_b = res_b.present;
        // A seat that resolved reports its generation even when the
        // pair as a whole degrades: which generation WAS available is
        // part of the honest answer.
        let generation_a = res_a.symbols.as_ref().ok().map(|s| s.generation.clone());
        let generation_b = res_b.symbols.as_ref().ok().map(|s| s.generation.clone());
        let (level, symbol_level, reason, shared_symbols, truncated) =
            match (res_a.symbols, res_b.symbols) {
                (Ok(syms_a), Ok(syms_b)) => {
                    let (shared_symbols, truncated) = intersect_symbols(&syms_a, &syms_b);
                    ("symbol", "available", None, shared_symbols, truncated)
                }
                (ra, rb) => {
                    let mut parts: Vec<String> = Vec::new();
                    if let Err(r) = ra {
                        parts.push(format!("seat_a:{r}"));
                    }
                    if let Err(r) = rb {
                        parts.push(format!("seat_b:{r}"));
                    }
                    (
                        "file",
                        "unavailable",
                        Some(parts.join(";")),
                        Vec::new(),
                        false,
                    )
                }
            };
        Ok(SeatOverlap {
            a: seat_a.path,
            b: seat_b.path,
            shared_files: shared,
            level: level.to_string(),
            scip_index_a,
            scip_index_b,
            symbol_level: symbol_level.to_string(),
            symbol_unavailable_reason: reason,
            generation_a,
            generation_b,
            shared_symbols,
            shared_symbols_truncated: truncated,
        })
    }

    /// Commit a validated seat set: sorted by path, serialised,
    /// written atomically (temp file + rename via
    /// [`crate::atomic_write`]). Parent directories are created.
    fn save(&self, seats: &[SeatRecord]) -> Result<(), String> {
        let mut sorted: Vec<SeatRecord> = seats.to_vec();
        sorted.sort_by(|a, b| a.path.cmp(&b.path));
        let file = SeatStoreFile {
            version: SEAT_STORE_FORMAT_VERSION,
            seats: sorted,
        };
        let text = serde_json::to_string_pretty(&file)
            .map_err(|e| invalid(&format!("serialise store: {e}")))?;
        if text.len() as u64 > SEAT_STORE_FILE_MAX_BYTES {
            return Err(invalid(&format!(
                "store would exceed the {SEAT_STORE_FILE_MAX_BYTES}-byte bound"
            )));
        }
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    String::from(McpRefusal::WriteFailed(format!(
                        "create {}: {e}",
                        parent.display()
                    )))
                })?;
            }
        }
        crate::atomic_write(&self.path, &text)
            .map_err(|e| String::from(McpRefusal::WriteFailed(e.to_string())))
    }
}

/// Bloch-law visibility (SPEC §9.1), mirroring the server's
/// `Clearance::can_see`: sfw is visible to every caller; nsfw only to
/// callers holding all-label clearance.
pub fn label_visible(label: ContentLabel, clearance_all: bool) -> bool {
    match label {
        ContentLabel::Sfw => true,
        ContentLabel::Nsfw => clearance_all,
    }
}

/// The default sweep roots under a home directory: the estate's two
/// standing seat homes. Callers may configure others; these are the
/// floor, per the Phase C commission.
pub fn default_sweep_roots(home: &Path) -> Vec<PathBuf> {
    vec![
        home.join(".work").join("seats"),
        home.join(".local").join("share").join("pax"),
    ]
}

/// Registration-time git facts probed from the seat itself.
struct ProbedFacts {
    repo_root: Option<String>,
    repo_remote: Option<String>,
    branch: Option<String>,
    head: Option<String>,
}

fn probe_seat(dir: &Path) -> ProbedFacts {
    let repo_root = git_out(dir, &["rev-parse", "--show-toplevel"]);
    let repo_remote = git_out(dir, &["remote", "get-url", "origin"]).or_else(|| {
        git_out(dir, &["remote"]).and_then(|list| {
            list.lines()
                .next()
                .and_then(|name| git_out(dir, &["remote", "get-url", name.trim()]))
        })
    });
    ProbedFacts {
        repo_root,
        repo_remote,
        branch: git_out(dir, &["branch", "--show-current"]).filter(|s| !s.is_empty()),
        head: git_out(dir, &["rev-parse", "HEAD"]),
    }
}

/// Live git facts for one seat directory. A missing directory or a
/// non-git directory yields all-empty facts (the census reports the
/// registration as-is rather than failing the whole census).
pub fn live_facts(dir: &Path, base: Option<&str>) -> SeatLiveFacts {
    let empty = SeatLiveFacts {
        head: None,
        branch: None,
        ahead: None,
        behind: None,
        touched_files: Vec::new(),
        uncommitted_bytes: 0,
        uncommitted_files: 0,
    };
    if !dir.is_dir() || git_out(dir, &["rev-parse", "--git-dir"]).is_none() {
        return empty;
    }
    let head = git_out(dir, &["rev-parse", "HEAD"]);
    let branch = git_out(dir, &["branch", "--show-current"]).filter(|s| !s.is_empty());
    let (ahead, behind) = match base {
        Some(base) => (
            git_out(dir, &["rev-list", "--count", &format!("{base}..HEAD")])
                .and_then(|s| s.parse::<u64>().ok()),
            git_out(dir, &["rev-list", "--count", &format!("HEAD..{base}")])
                .and_then(|s| s.parse::<u64>().ok()),
        ),
        None => (None, None),
    };
    let mut touched: BTreeSet<String> = BTreeSet::new();
    if let Some(base) = base {
        if let Some(out) = git_out(dir, &["diff", "--name-only", &format!("{base}..HEAD")]) {
            touched.extend(out.lines().map(|l| l.to_string()));
        }
    }
    let mut uncommitted: BTreeSet<String> = BTreeSet::new();
    if let Some(out) = git_out(dir, &["diff", "--name-only", "HEAD"]) {
        uncommitted.extend(out.lines().map(|l| l.to_string()));
    }
    if let Some(out) = git_out(dir, &["ls-files", "--others", "--exclude-standard"]) {
        uncommitted.extend(out.lines().map(|l| l.to_string()));
    }
    let mut uncommitted_bytes: u64 = 0;
    for rel in &uncommitted {
        if let Ok(meta) = std::fs::metadata(dir.join(rel)) {
            if meta.is_file() {
                uncommitted_bytes += meta.len();
            }
        }
    }
    touched.extend(uncommitted.iter().cloned());
    let touched_files: Vec<String> = touched.into_iter().take(TOUCHED_FILES_MAX).collect();
    SeatLiveFacts {
        head,
        branch,
        ahead,
        behind,
        touched_files,
        uncommitted_bytes,
        uncommitted_files: uncommitted.len(),
    }
}

/// Sweep: immediate child directories of each root that look like
/// seats (they carry a `.git` entry — a directory for a standalone
/// repo, a file for a linked worktree) but whose canonical path is
/// not registered. Reported, never auto-registered.
fn sweep_unregistered(registered: &[SeatRecord], roots: &[PathBuf]) -> Vec<UnregisteredSeat> {
    let registered_paths: BTreeSet<String> = registered.iter().map(|s| s.path.clone()).collect();
    let mut found: Vec<UnregisteredSeat> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for root in roots {
        let Ok(children) = std::fs::read_dir(root) else {
            continue;
        };
        let mut child_paths: Vec<PathBuf> = children
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        child_paths.sort();
        for child in child_paths {
            if !child.join(".git").exists() {
                continue;
            }
            let canonical = child
                .canonicalize()
                .unwrap_or_else(|_| child.clone())
                .to_string_lossy()
                .to_string();
            if registered_paths.contains(&canonical) || !seen.insert(canonical.clone()) {
                continue;
            }
            found.push(UnregisteredSeat {
                path: canonical,
                branch: git_out(&child, &["branch", "--show-current"]).filter(|s| !s.is_empty()),
                head: git_out(&child, &["rev-parse", "HEAD"]),
            });
        }
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

/// The default SCIP index store root: the `BLOCH_SCIP_INDEX_STORE`
/// environment override when set and non-empty, else
/// `~/.local/share/scip-index-store` (the Phase B layout). None when
/// neither is available (no override and no HOME).
fn scip_store_root() -> Option<PathBuf> {
    if let Some(raw) = std::env::var_os("BLOCH_SCIP_INDEX_STORE") {
        if !raw.is_empty() {
            return Some(PathBuf::from(raw));
        }
    }
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("scip-index-store"),
    )
}

/// Derive the store's (owner, repo) pair from a git remote URL.
/// Accepts scp-like (`git@host:owner/repo.git`), scheme
/// (`https://host/owner/repo`, `ssh://git@host/owner/repo.git`), and
/// plain path forms; the repo segment loses a trailing `.git`. The
/// pair is the LAST two path segments — deeper paths (GitLab-style
/// groups) address the store by their final two, matching the
/// store's two-level layout. None when fewer than two non-empty
/// segments remain.
fn store_owner_repo(remote: &str) -> Option<(String, String)> {
    let trimmed = remote.trim().trim_end_matches('/');
    let path = if let Some(rest) = trimmed.split("://").nth(1) {
        // scheme://[user@]host/owner/repo — drop the host segment.
        rest.split_once('/')?.1
    } else if let Some((_, after_colon)) = trimmed.split_once(':') {
        // scp-like user@host:owner/repo (the colon follows the host).
        after_colon
    } else {
        trimmed
    };
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    if segments.len() < 2 {
        return None;
    }
    let owner = segments[segments.len() - 2].to_string();
    let repo = segments[segments.len() - 1]
        .strip_suffix(".git")
        .unwrap_or(segments[segments.len() - 1])
        .to_string();
    if owner.is_empty() || repo.is_empty() {
        return None;
    }
    Some((owner, repo))
}

/// One seat's symbols at one resolved store generation.
struct SeatSymbols {
    /// The git tree hash whose store entry supplied the index.
    generation: String,
    /// Symbols defined in the seat's touched files.
    defined: BTreeSet<String>,
    /// Symbols occurring (without a definition) in the touched files.
    referenced: BTreeSet<String>,
}

/// The outcome of resolving one seat against the index store:
/// whether any entry for the seat's generations is present, and the
/// symbols when an entry loaded — else the named unavailability
/// reason (`no_repo_remote` / `no_store_entry` / `corrupt_index`).
struct SeatResolution {
    present: bool,
    symbols: Result<SeatSymbols, &'static str>,
}

/// Resolve one seat's symbols from the index store. Generation
/// candidates, in order: the tree of the seat's current HEAD, then
/// the tree of its base commit (indexing lags lane work; the base
/// generation is the one most likely indexed, the HEAD generation
/// the most faithful). The first candidate with a store entry wins,
/// and its tree hash is the reported generation. A present but
/// unusable entry is `corrupt_index` — it is NOT skipped in favour
/// of a later candidate, because silently answering from a different
/// generation than the one the store names for this seat would be a
/// silent substitution.
fn resolve_seat_symbols(
    store_root: Option<&Path>,
    seat: &SeatRecord,
    facts: &SeatLiveFacts,
) -> SeatResolution {
    let unavailable = |present: bool, reason: &'static str| SeatResolution {
        present,
        symbols: Err(reason),
    };
    let Some(root) = store_root else {
        return unavailable(false, "no_store_entry");
    };
    let Some(remote) = seat.repo_remote.as_deref() else {
        return unavailable(false, "no_repo_remote");
    };
    let Some((owner, repo)) = store_owner_repo(remote) else {
        return unavailable(false, "no_repo_remote");
    };
    let seat_dir = Path::new(&seat.path);
    let mut candidates: Vec<String> = Vec::new();
    if let Some(head) = facts.head.as_deref() {
        if let Some(tree) = git_out(seat_dir, &["rev-parse", &format!("{head}^{{tree}}")]) {
            candidates.push(tree);
        }
    }
    if let Some(base) = seat.base_commit.as_deref() {
        if let Some(tree) = git_out(seat_dir, &["rev-parse", &format!("{base}^{{tree}}")]) {
            if !candidates.contains(&tree) {
                candidates.push(tree);
            }
        }
    }
    // Owner directories in the live store carry both the recorded
    // case and a lowercase form; try the recorded case first.
    let mut owner_dirs = vec![owner.clone()];
    let lowered = owner.to_lowercase();
    if lowered != owner {
        owner_dirs.push(lowered);
    }
    for tree in &candidates {
        for owner_dir in &owner_dirs {
            let entry = root.join(owner_dir).join(&repo).join(tree);
            if !entry.is_dir() {
                continue;
            }
            return match load_entry_symbols(&entry, &facts.touched_files) {
                Ok((defined, referenced)) => SeatResolution {
                    present: true,
                    symbols: Ok(SeatSymbols {
                        generation: tree.clone(),
                        defined,
                        referenced,
                    }),
                },
                Err(()) => unavailable(true, "corrupt_index"),
            };
        }
    }
    unavailable(false, "no_store_entry")
}

/// Load one store entry and collect the defined / referenced symbol
/// sets over the given touched files. Err(()) = the entry is present
/// but unusable (no usable manifest or index, an index file over the
/// size bound, or an index that does not parse) — corrupt, never
/// silently skipped.
fn load_entry_symbols(
    entry: &Path,
    touched_files: &[String],
) -> Result<(BTreeSet<String>, BTreeSet<String>), ()> {
    let mut index_files: Vec<String> = Vec::new();
    let manifest_path = entry.join("manifest.json");
    if manifest_path.is_file() {
        let text = std::fs::read_to_string(&manifest_path).map_err(|_| ())?;
        let manifest: serde_json::Value = serde_json::from_str(&text).map_err(|_| ())?;
        if let Some(primary) = manifest.get("primary_index_file").and_then(|v| v.as_str()) {
            index_files.push(primary.to_string());
        }
        if let Some(indexers) = manifest.get("indexers").and_then(|v| v.as_array()) {
            for indexer in indexers {
                if let Some(file) = indexer.get("index_file").and_then(|v| v.as_str()) {
                    if !index_files.iter().any(|f| f == file) {
                        index_files.push(file.to_string());
                    }
                }
            }
        }
        if index_files.is_empty() {
            return Err(());
        }
    } else if entry.join("index.scip").is_file() {
        index_files.push("index.scip".to_string());
    } else {
        return Err(());
    }
    // Index files are named by basename in the manifest; a name
    // carrying a path separator would escape the entry — corrupt.
    for name in &index_files {
        if name.is_empty() || name.contains('/') || name.contains('\\') || name == ".." {
            return Err(());
        }
    }
    let touched: BTreeSet<&str> = touched_files.iter().map(|f| f.as_str()).collect();
    let mut defined: BTreeSet<String> = BTreeSet::new();
    let mut referenced: BTreeSet<String> = BTreeSet::new();
    for name in &index_files {
        let path = entry.join(name);
        let meta = std::fs::metadata(&path).map_err(|_| ())?;
        if !meta.is_file() || meta.len() > SCIP_INDEX_FILE_MAX_BYTES {
            return Err(());
        }
        let data = std::fs::read(&path).map_err(|_| ())?;
        let index: scip::types::Index =
            protobuf::Message::parse_from_bytes(&data).map_err(|_| ())?;
        for document in &index.documents {
            if !touched.contains(document.relative_path.as_str()) {
                continue;
            }
            for info in &document.symbols {
                if is_shareable_symbol(&info.symbol) && defined.len() < SEAT_SYMBOLS_MAX {
                    defined.insert(info.symbol.clone());
                }
            }
            for occurrence in &document.occurrences {
                if !is_shareable_symbol(&occurrence.symbol) {
                    continue;
                }
                let is_definition =
                    occurrence.symbol_roles & scip::types::SymbolRole::Definition as i32 != 0;
                if is_definition {
                    if defined.len() < SEAT_SYMBOLS_MAX {
                        defined.insert(occurrence.symbol.clone());
                    }
                } else if referenced.len() < SEAT_SYMBOLS_MAX {
                    referenced.insert(occurrence.symbol.clone());
                }
            }
        }
    }
    // Defined takes precedence: a symbol defined in a touched file
    // is not also merely referenced there.
    for symbol in &defined {
        referenced.remove(symbol);
    }
    Ok((defined, referenced))
}

/// Whether a SCIP symbol string can be shared across files: locals
/// (`local …`) are document-scoped identities — the same textual
/// local in two files is not a shared symbol — and the empty string
/// names nothing.
fn is_shareable_symbol(symbol: &str) -> bool {
    !symbol.is_empty() && !symbol.starts_with("local ")
}

/// Intersect two seats' symbol sets: every symbol either seat
/// defines or references that the other also touches, annotated
/// with each seat's role, sorted by symbol string, bounded at
/// [`SHARED_SYMBOLS_MAX`] with the truncation reported.
fn intersect_symbols(a: &SeatSymbols, b: &SeatSymbols) -> (Vec<SharedSymbol>, bool) {
    let role = |syms: &SeatSymbols, symbol: &str| -> &'static str {
        if syms.defined.contains(symbol) {
            "defined"
        } else {
            "referenced"
        }
    };
    let mut shared: Vec<SharedSymbol> = Vec::new();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for symbol in a.defined.iter().chain(a.referenced.iter()) {
        if !seen.insert(symbol.as_str()) {
            continue;
        }
        if b.defined.contains(symbol) || b.referenced.contains(symbol) {
            shared.push(SharedSymbol {
                symbol: symbol.clone(),
                a_role: role(a, symbol).to_string(),
                b_role: role(b, symbol).to_string(),
            });
        }
    }
    shared.sort_by(|x, y| x.symbol.cmp(&y.symbol));
    let truncated = shared.len() > SHARED_SYMBOLS_MAX;
    shared.truncate(SHARED_SYMBOLS_MAX);
    (shared, truncated)
}

/// Run git in `dir`; trimmed stdout on success, none on any failure.
fn git_out(dir: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_COMMON_DIR")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// The store lookup key for a caller-supplied path: the canonical
/// path when it resolves, else the string as supplied (so close /
/// overlap on a since-deleted seat still find their record).
fn lookup_key(raw: &str) -> String {
    Path::new(raw)
        .canonicalize()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| raw.to_string())
}

fn validate_input(input: &SeatInput) -> Result<(), String> {
    if input.path.is_empty() || input.path.chars().count() > PATH_MAX_CHARS {
        return Err(invalid(&format!(
            "seat path must be 1..={PATH_MAX_CHARS} characters"
        )));
    }
    if input.purpose.trim().is_empty() || input.purpose.chars().count() > PURPOSE_MAX_CHARS {
        return Err(invalid(&format!(
            "purpose must be 1..={PURPOSE_MAX_CHARS} characters"
        )));
    }
    if input.tracker.trim().is_empty() || input.tracker.chars().count() > TRACKER_MAX_CHARS {
        return Err(invalid(&format!(
            "tracker must be 1..={TRACKER_MAX_CHARS} characters"
        )));
    }
    if input.label_evidence.chars().count() > SEAT_EVIDENCE_MAX_CHARS {
        return Err(invalid(&format!(
            "label evidence must be at most {SEAT_EVIDENCE_MAX_CHARS} characters"
        )));
    }
    Ok(())
}

fn validate_stored_seat(seat: &SeatRecord) -> Result<(), String> {
    if seat.path.is_empty() || seat.path.chars().count() > PATH_MAX_CHARS {
        return Err(corrupt(&format!(
            "seat path out of bounds: '{}'",
            seat.path
        )));
    }
    if seat.purpose.chars().count() > PURPOSE_MAX_CHARS {
        return Err(corrupt(&format!(
            "seat '{}' purpose over the {PURPOSE_MAX_CHARS}-character bound",
            seat.path
        )));
    }
    if seat.tracker.chars().count() > TRACKER_MAX_CHARS {
        return Err(corrupt(&format!(
            "seat '{}' tracker over the {TRACKER_MAX_CHARS}-character bound",
            seat.path
        )));
    }
    if Lane::parse(&seat.origin_lane).is_none() {
        return Err(corrupt(&format!(
            "seat '{}' has unparseable origin lane '{}'",
            seat.path, seat.origin_lane
        )));
    }
    if ContentLabel::parse(&seat.content_label).is_none() {
        return Err(corrupt(&format!(
            "seat '{}' has unparseable content label '{}'",
            seat.path, seat.content_label
        )));
    }
    if SeatState::parse(&seat.state).is_none() {
        return Err(corrupt(&format!(
            "seat '{}' has unparseable state '{}'",
            seat.path, seat.state
        )));
    }
    Ok(())
}

fn invalid(detail: &str) -> String {
    String::from(McpRefusal::InvalidSeat(detail.to_string()))
}

fn corrupt(detail: &str) -> String {
    String::from(McpRefusal::CorruptSeatStore(detail.to_string()))
}

fn not_found(path: &str) -> String {
    String::from(McpRefusal::SeatNotFound(format!(
        "no registered seat at '{path}'"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn tmp_dir(name: &str) -> PathBuf {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("bloch-seat-{}-{n}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn git(dir: &Path, args: &[&str]) {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    fn init_repo(dir: &Path) -> String {
        std::fs::create_dir_all(dir).unwrap();
        git(dir, &["init", "-q", "-b", "main"]);
        git(dir, &["config", "user.email", "seat@test"]);
        git(dir, &["config", "user.name", "Seat Test"]);
        std::fs::write(dir.join("a.txt"), "a\n").unwrap();
        git(dir, &["add", "."]);
        git(dir, &["commit", "-q", "-m", "base"]);
        git_out(dir, &["rev-parse", "HEAD"]).unwrap()
    }

    fn input(path: &Path, purpose: &str) -> SeatInput {
        SeatInput {
            path: path.to_string_lossy().to_string(),
            purpose: purpose.to_string(),
            tracker: "phase-c-test".to_string(),
            base_commit: None,
            claimed_label: None,
            label_evidence: String::new(),
        }
    }

    #[test]
    fn register_refuses_a_missing_path() {
        let dir = tmp_dir("missing");
        let store = SeatStore::open(&dir.join("seats.json"));
        let err = store
            .register(&input(&dir.join("nope"), "x"), 100)
            .unwrap_err();
        assert!(err.contains("invalid_seat"), "{err}");
        assert!(
            !store.path().exists(),
            "refused write must not create the store"
        );
    }

    #[test]
    fn reregister_updates_rather_than_duplicates() {
        let dir = tmp_dir("upsert");
        let repo = dir.join("repo");
        init_repo(&repo);
        let store = SeatStore::open(&dir.join("seats.json"));
        store.register(&input(&repo, "first"), 100).unwrap();
        let updated = store.register(&input(&repo, "second"), 200).unwrap();
        assert_eq!(updated.purpose, "second");
        assert_eq!(updated.registered_epoch, 100, "birth stamp preserved");
        assert_eq!(store.list().unwrap().len(), 1);
    }

    #[test]
    fn restricted_origin_seat_defaults_nsfw_and_is_gated_at_read() {
        let dir = tmp_dir("label");
        let repo = dir.join("repo");
        init_repo(&repo);
        std::fs::create_dir_all(repo.join(".ai")).unwrap();
        std::fs::write(repo.join(".ai").join("lane"), "lane: restricted\n").unwrap();
        let store = SeatStore::open(&dir.join("seats.json"));
        let record = store.register(&input(&repo, "nsfw seat"), 100).unwrap();
        assert_eq!(record.content_label, "nsfw");
        // General census: the seat (and its purpose) is absent.
        let general = store.census(false, false, &[]).unwrap();
        assert_eq!(general.seats.len(), 0);
        // All-clearance census: present.
        let all = store.census(true, false, &[]).unwrap();
        assert_eq!(all.seats.len(), 1);
    }

    #[test]
    fn close_records_final_head_and_divergence() {
        let dir = tmp_dir("close");
        let repo = dir.join("repo");
        let base = init_repo(&repo);
        let store = SeatStore::open(&dir.join("seats.json"));
        let record = store.register(&input(&repo, "to close"), 100).unwrap();
        assert_eq!(record.base_commit.as_deref(), Some(base.as_str()));
        std::fs::write(repo.join("b.txt"), "b\n").unwrap();
        git(&repo, &["add", "."]);
        git(&repo, &["commit", "-q", "-m", "ahead"]);
        let closed = store.close(&repo.to_string_lossy(), 300).unwrap();
        assert_eq!(closed.state, "closed");
        assert_eq!(closed.final_ahead, Some(1));
        assert_eq!(closed.final_behind, Some(0));
        assert!(closed.final_head.is_some());
        // Closed seats leave the default census, stay in include-closed.
        assert_eq!(store.census(true, false, &[]).unwrap().seats.len(), 0);
        assert_eq!(store.census(true, true, &[]).unwrap().seats.len(), 1);
    }

    #[test]
    fn close_of_unregistered_path_is_named_not_silent() {
        let dir = tmp_dir("close-missing");
        let store = SeatStore::open(&dir.join("seats.json"));
        let err = store.close("/nonexistent/seat", 100).unwrap_err();
        assert!(err.contains("seat_not_found"), "{err}");
    }

    // ---- Symbol-level overlap (W1) ----

    const SHARED_FN: &str = "seat-test 0.1.0 src/shared_helper().";
    const COLLIDE_FN: &str = "seat-test 0.1.0 src/collide().";
    const LONELY_FN: &str = "seat-test 0.1.0 src/lonely().";

    fn git_out_test(dir: &Path, args: &[&str]) -> String {
        git_out(dir, args).unwrap()
    }

    fn commit_file_test(dir: &Path, name: &str, body: &str) {
        std::fs::write(dir.join(name), body).unwrap();
        git(dir, &["add", "."]);
        git(dir, &["commit", "-q", "-m", "plant"]);
    }

    fn scip_doc(path: &str, defined: &[&str], referenced: &[&str]) -> scip::types::Document {
        let mut doc = scip::types::Document::new();
        doc.relative_path = path.to_string();
        for symbol in defined {
            let mut info = scip::types::SymbolInformation::new();
            info.symbol = (*symbol).to_string();
            doc.symbols.push(info);
            let mut occ = scip::types::Occurrence::new();
            occ.symbol = (*symbol).to_string();
            occ.symbol_roles = scip::types::SymbolRole::Definition as i32;
            occ.range = vec![0, 0, 1];
            doc.occurrences.push(occ);
        }
        for symbol in referenced {
            let mut occ = scip::types::Occurrence::new();
            occ.symbol = (*symbol).to_string();
            occ.symbol_roles = 0;
            occ.range = vec![1, 0, 1];
            doc.occurrences.push(occ);
        }
        doc
    }

    /// Write one store entry (manifest + index.scip) for a tree.
    fn write_store_entry(
        store_root: &Path,
        owner: &str,
        repo: &str,
        tree: &str,
        docs: Vec<scip::types::Document>,
    ) {
        let entry = store_root.join(owner).join(repo).join(tree);
        std::fs::create_dir_all(&entry).unwrap();
        let mut index = scip::types::Index::new();
        index.documents = docs;
        let bytes = protobuf::Message::write_to_bytes(&index).unwrap();
        std::fs::write(entry.join("index.scip"), bytes).unwrap();
        std::fs::write(
            entry.join("manifest.json"),
            "{\"version\":1,\"primary_index_file\":\"index.scip\",\"indexers\":[]}",
        )
        .unwrap();
    }

    /// The planted colliding pair: seat A touches def.rs + dupe_a.rs,
    /// seat B touches use.rs + dupe_b.rs — zero shared files, so the
    /// file level sees nothing, while def.rs defines a symbol use.rs
    /// references and the two dupe files define the same symbol.
    /// Returns (seat store, store root, seat A, seat B, base tree).
    fn planted_pair(dir: &Path) -> (SeatStore, PathBuf, PathBuf, PathBuf, String) {
        let repo = dir.join("repo");
        std::fs::create_dir_all(repo.join("src")).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        git(&repo, &["config", "user.email", "seat@test"]);
        git(&repo, &["config", "user.name", "Seat Test"]);
        git(
            &repo,
            &[
                "remote",
                "add",
                "origin",
                "git@github.com:SeatTest/seat-repo.git",
            ],
        );
        for (name, body) in [
            ("src/def.rs", "pub fn shared_helper() {}\n"),
            ("src/use.rs", "pub fn caller() { shared_helper() }\n"),
            ("src/dupe_a.rs", "pub fn collide() {}\n"),
            ("src/dupe_b.rs", "pub fn collide() {}\n"),
            ("src/lonely.rs", "pub fn lonely() {}\n"),
        ] {
            std::fs::write(repo.join(name), body).unwrap();
        }
        git(&repo, &["add", "."]);
        git(&repo, &["commit", "-q", "-m", "base"]);
        let base_tree = git_out_test(&repo, &["rev-parse", "HEAD^{tree}"]);

        let seat_a = dir.join("seat-a");
        let seat_b = dir.join("seat-b");
        git(
            &repo,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "sa",
                seat_a.to_str().unwrap(),
                "HEAD",
            ],
        );
        git(
            &repo,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "sb",
                seat_b.to_str().unwrap(),
                "HEAD",
            ],
        );
        let store = SeatStore::open(&dir.join("seats.json"));
        store
            .register(&input(&seat_a, "planted seat A"), 100)
            .unwrap();
        store
            .register(&input(&seat_b, "planted seat B"), 100)
            .unwrap();
        commit_file_test(&seat_a, "src/def.rs", "pub fn shared_helper() {}\n// a\n");
        commit_file_test(&seat_a, "src/dupe_a.rs", "pub fn collide() {}\n// a\n");
        commit_file_test(
            &seat_b,
            "src/use.rs",
            "pub fn caller() { shared_helper() }\n// b\n",
        );
        commit_file_test(&seat_b, "src/dupe_b.rs", "pub fn collide() {}\n// b\n");

        // The store entry sits at the BASE generation (head trees are
        // unindexed — the fallback order must find it), filed under
        // the LOWERCASE owner while the remote records mixed case.
        let store_root = dir.join("scip-store");
        write_store_entry(
            &store_root,
            "seattest",
            "seat-repo",
            &base_tree,
            vec![
                scip_doc("src/def.rs", &[SHARED_FN, "local 42"], &[]),
                scip_doc("src/use.rs", &[], &[SHARED_FN, "local 42"]),
                scip_doc("src/dupe_a.rs", &[COLLIDE_FN], &[]),
                scip_doc("src/dupe_b.rs", &[COLLIDE_FN], &[]),
                scip_doc("src/lonely.rs", &[LONELY_FN], &[]),
            ],
        );
        (store, store_root, seat_a, seat_b, base_tree)
    }

    #[test]
    fn store_owner_repo_parses_the_remote_forms() {
        assert_eq!(
            store_owner_repo("git@github.com:qompassai/bloch.git"),
            Some(("qompassai".to_string(), "bloch".to_string()))
        );
        assert_eq!(
            store_owner_repo("https://github.com/qompassai/bloch.git"),
            Some(("qompassai".to_string(), "bloch".to_string()))
        );
        assert_eq!(
            store_owner_repo("ssh://git@github.com/Qompass/Bloch"),
            Some(("Qompass".to_string(), "Bloch".to_string()))
        );
        // A single-segment path has no owner/repo pair.
        assert_eq!(
            store_owner_repo("https://example.invalid/seat-repo.git"),
            None
        );
        assert_eq!(store_owner_repo(""), None);
    }

    #[test]
    fn planted_pair_flags_symbols_file_level_misses() {
        let dir = tmp_dir("symbol-planted");
        let (store, store_root, seat_a, seat_b, base_tree) = planted_pair(&dir);
        let overlap = store
            .overlap_with_store(
                &seat_a.to_string_lossy(),
                &seat_b.to_string_lossy(),
                true,
                Some(&store_root),
            )
            .unwrap();
        // The file level sees NOTHING: the pair shares no file.
        assert!(
            overlap.shared_files.is_empty(),
            "planted pair must share no files: {:?}",
            overlap.shared_files
        );
        // The symbol level flags the pair BY NAME.
        assert_eq!(overlap.level, "symbol");
        assert_eq!(overlap.symbol_level, "available");
        assert_eq!(overlap.symbol_unavailable_reason, None);
        assert!(overlap.scip_index_a && overlap.scip_index_b);
        assert_eq!(overlap.generation_a.as_deref(), Some(base_tree.as_str()));
        assert_eq!(overlap.generation_b.as_deref(), Some(base_tree.as_str()));
        let by_symbol: std::collections::BTreeMap<&str, (&str, &str)> = overlap
            .shared_symbols
            .iter()
            .map(|s| (s.symbol.as_str(), (s.a_role.as_str(), s.b_role.as_str())))
            .collect();
        assert_eq!(
            by_symbol.get(SHARED_FN),
            Some(&("defined", "referenced")),
            "def/ref coupling across different files: {by_symbol:?}"
        );
        assert_eq!(
            by_symbol.get(COLLIDE_FN),
            Some(&("defined", "defined")),
            "same symbol defined in two different files: {by_symbol:?}"
        );
        assert!(
            !by_symbol.contains_key("local 42"),
            "locals are document-scoped and never shared"
        );
        assert!(
            !by_symbol.contains_key(LONELY_FN),
            "symbols in untouched files are not in either seat's set"
        );
        assert!(!overlap.shared_symbols_truncated);
    }

    #[test]
    fn overlap_degrades_to_file_level_with_an_explicit_marker() {
        let dir = tmp_dir("symbol-degrade");
        let repo = dir.join("repo");
        let base = init_repo(&repo);
        git(
            &repo,
            &[
                "remote",
                "add",
                "origin",
                "git@github.com:SeatTest/seat-repo.git",
            ],
        );
        let seat_a = dir.join("seat-a");
        let seat_b = dir.join("seat-b");
        git(
            &repo,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "sa",
                seat_a.to_str().unwrap(),
                "HEAD",
            ],
        );
        git(
            &repo,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "sb",
                seat_b.to_str().unwrap(),
                "HEAD",
            ],
        );
        let store = SeatStore::open(&dir.join("seats.json"));
        store.register(&input(&seat_a, "degrade A"), 100).unwrap();
        store.register(&input(&seat_b, "degrade B"), 100).unwrap();
        assert_eq!(
            store.list().unwrap()[0].base_commit.as_deref(),
            Some(base.as_str())
        );
        commit_file_test(&seat_a, "a.txt", "a2\n");
        commit_file_test(&seat_b, "a.txt", "a3\n");
        // An EMPTY store root: no entries for either generation.
        let empty_store = dir.join("empty-store");
        std::fs::create_dir_all(&empty_store).unwrap();
        let overlap = store
            .overlap_with_store(
                &seat_a.to_string_lossy(),
                &seat_b.to_string_lossy(),
                true,
                Some(&empty_store),
            )
            .unwrap();
        // The file-level floor still answers…
        assert_eq!(overlap.shared_files, vec!["a.txt".to_string()]);
        // …and the downgrade is explicit, per seat, never silent.
        assert_eq!(overlap.level, "file");
        assert_eq!(overlap.symbol_level, "unavailable");
        assert_eq!(
            overlap.symbol_unavailable_reason.as_deref(),
            Some("seat_a:no_store_entry;seat_b:no_store_entry")
        );
        assert!(overlap.shared_symbols.is_empty());
        assert!(!overlap.scip_index_a && !overlap.scip_index_b);
        assert_eq!(overlap.generation_a, None);
        assert_eq!(overlap.generation_b, None);
    }

    #[test]
    fn corrupt_store_entry_is_named_not_silently_skipped() {
        let dir = tmp_dir("symbol-corrupt");
        let (store, store_root, seat_a, seat_b, base_tree) = planted_pair(&dir);
        // Corrupt the one entry both seats resolve to.
        let entry = store_root
            .join("seattest")
            .join("seat-repo")
            .join(&base_tree);
        std::fs::write(entry.join("index.scip"), b"not a protobuf index").unwrap();
        let overlap = store
            .overlap_with_store(
                &seat_a.to_string_lossy(),
                &seat_b.to_string_lossy(),
                true,
                Some(&store_root),
            )
            .unwrap();
        assert_eq!(overlap.level, "file");
        assert_eq!(overlap.symbol_level, "unavailable");
        assert_eq!(
            overlap.symbol_unavailable_reason.as_deref(),
            Some("seat_a:corrupt_index;seat_b:corrupt_index")
        );
        // Presence is still reported honestly: the entry exists.
        assert!(overlap.scip_index_a && overlap.scip_index_b);
        assert!(overlap.shared_symbols.is_empty());
    }
}

//! Fact store (SQLite backend build; Owner ruling 2026-12-15,
//! "commission as recommended" on the 2026-12-15 09:52 PT
//! recommendation): the longitudinal tracking + agent-memory store.
//!
//! WHY THIS STORE, in one paragraph: the estate's tracking
//! surfaces keyed on seats-by-path, facts-by-repo+treehash, and
//! memory-by-repo+relpath, so "where is X and what is its state"
//! was not one query on any surface (tracking-resolution
//! diagnosis, 2026-12-15: registry surfaces resolved exactly 1 of
//! 16 named items). This module is the resolution layer those
//! diagnoses named: ONE append-only fact log in a single SQLite
//! file (WAL mode, no daemon — bloch stays a stdio MCP + CLI and
//! the DB opens per process), holding two schemas over one
//! datatype:
//!
//! - **tracking** facts — seats, lane-record evidence pointers,
//!   SCIP index generations keyed by tree-hash, per-repo state,
//!   and the artefact registry (tools, records, tracker rows,
//!   repos, documents) the diagnoses found missing;
//! - **memory** facts — agent-memory claims in the B1 claims
//!   shape (subject / predicate / value + provenance), ingested
//!   from bloch-held claims files only.
//!
//! THE DATATYPE: a fact is (entity, attribute, value,
//! generation, provenance) with a learned-at time (when the fact
//! was true in the world, when known) and a recorded-at epoch
//! (when this store learned it). Facts are never updated or
//! deleted. A correction is a NEW fact plus a supersession link
//! (`fact_links`); CURRENT state is the `current_facts` VIEW —
//! facts no link supersedes — so supersession is resolved in the
//! store, never in a prompt. History is the same log read without
//! the view: bounded time-travel, not a second store.
//!
//! ARTEFACTS ARE ENTITIES, not a side table: an artefact is
//! `artefact:<name-key>` with single-valued attribute facts
//! (kind, canonical_path, machine, state, anchor, anchor_kind).
//! `state = "absent"` is a first-class value — a checked-and-not-
//! found artefact (the Pure Onyx case) is a recorded fact with
//! the check as its provenance, distinct from never-indexed.
//! [`FactStore::resolve`] is the one-query verb over this: name
//! in, canonical path + state + provenance out.
//!
//! LABEL LAW is the estate's, unchanged: every fact carries its
//! decided content label; reads take the caller's clearance —
//! sfw facts are visible to every caller, nsfw facts only to
//! all-clearance callers, and an nsfw artefact under a general
//! caller resolves exactly like an unindexed one, so existence
//! does not leak (the seat registry's read-gate precedent).
//!
//! HEAVY PAYLOADS STAY OUT: SCIP protobufs remain content-
//! addressed files in the index store; this DB holds their
//! hashes and the facts extracted from them (defined symbols as
//! raw SCIP symbol strings, unique per definition), never the
//! payloads. The file records (seats.json, claims.jsonl, lane
//! records, manifests) remain the human-readable documents of
//! record — every ingest here is a pure function of those
//! files, so the DB is rebuildable from them end to end.
//!
//! Bounds are Tiger-style constants below; every refusal names
//! its cause, and a refused ingest writes nothing (ingests run
//! inside one transaction).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::claims::parse_claims_file;
use crate::roadmap::{decide_content_label, repo_lane, ContentLabel, Lane};
use crate::McpRefusal;

/// The two schema names (closed set).
pub const SCHEMA_TRACKING: &str = "tracking";
/// The two schema names (closed set).
pub const SCHEMA_MEMORY: &str = "memory";
/// Maximum characters in an entity string.
pub const ENTITY_MAX_CHARS: usize = 1_024;
/// Maximum characters in an attribute string.
pub const ATTRIBUTE_MAX_CHARS: usize = 256;
/// Maximum characters in a fact value.
pub const VALUE_MAX_CHARS: usize = 65_536;
/// Maximum characters in a provenance string.
pub const PROVENANCE_MAX_CHARS: usize = 4_096;
/// Maximum characters in a resolution name.
pub const NAME_MAX_CHARS: usize = 512;
/// Maximum rows one fact query returns.
pub const QUERY_LIMIT_MAX: usize = 200;
/// Maximum bytes of one lane record indexed into full-text
/// search; larger records are skipped and counted.
pub const RECORD_TEXT_MAX_BYTES: usize = 2 * 1024 * 1024;
/// Maximum lane-record files indexed in one ingest.
pub const RECORD_FILES_MAX: usize = 10_000;
/// Maximum candidates one resolution fallback returns.
pub const RESOLVE_CANDIDATES_MAX: usize = 10;

/// The SQLite schema: one fact log, one link table, the current
/// view, one FTS5 index over record/claim text. Created at open;
/// `IF NOT EXISTS` throughout, so opening an existing store is
/// the migration path (there is no other).
const SCHEMA_SQL: &str = "\
CREATE TABLE IF NOT EXISTS facts (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    schema TEXT NOT NULL CHECK (schema IN ('tracking', 'memory')),
    entity TEXT NOT NULL,
    attribute TEXT NOT NULL,
    value TEXT NOT NULL,
    generation TEXT,
    provenance TEXT NOT NULL,
    learned_at TEXT,
    recorded_epoch INTEGER NOT NULL,
    content_label TEXT NOT NULL CHECK (content_label IN ('sfw', 'nsfw')),
    dedupe TEXT NOT NULL UNIQUE
);
CREATE INDEX IF NOT EXISTS facts_entity_attr ON facts(entity, attribute);
CREATE INDEX IF NOT EXISTS facts_generation ON facts(generation, entity, attribute);
CREATE TABLE IF NOT EXISTS fact_links (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    from_fact INTEGER NOT NULL REFERENCES facts(seq),
    to_fact INTEGER NOT NULL REFERENCES facts(seq),
    kind TEXT NOT NULL CHECK (kind IN ('supersedes')),
    recorded_epoch INTEGER NOT NULL,
    UNIQUE (from_fact, to_fact, kind)
);
CREATE VIEW IF NOT EXISTS current_facts AS
    SELECT f.* FROM facts f
    WHERE NOT EXISTS (
        SELECT 1 FROM fact_links l WHERE l.to_fact = f.seq AND l.kind = 'supersedes'
    );
CREATE VIRTUAL TABLE IF NOT EXISTS record_search USING fts5(kind, ref, text);
";

/// One fact to append. `dedupe` is derived from the tuple, so
/// re-appending the identical fact is a no-op (ingest
/// idempotence is content-addressed, like B4's).
#[derive(Debug, Clone, PartialEq)]
pub struct FactInput {
    /// `tracking` or `memory`.
    pub schema: String,
    /// What the fact is about (`seat:<path>`, `repo:<owner>/<repo>`,
    /// `artefact:<name-key>`, a claim subject, …).
    pub entity: String,
    /// The aspect the fact speaks to (a claim predicate, a seat
    /// field name, `defines`, …).
    pub attribute: String,
    /// The fact itself.
    pub value: String,
    /// Generation key (a SCIP tree-hash) when the fact belongs to
    /// one generation of its entity.
    pub generation: Option<String>,
    /// Where this fact came from — required, never empty.
    pub provenance: String,
    /// When the fact was true in the world (ISO date/datetime),
    /// when known.
    pub learned_at: Option<String>,
    /// The fact's decided content label.
    pub content_label: ContentLabel,
}

/// One stored fact, as read back.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FactRow {
    /// Store sequence (the fact's identity inside this store).
    pub seq: i64,
    /// `tracking` or `memory`.
    pub schema: String,
    /// Entity string.
    pub entity: String,
    /// Attribute string.
    pub attribute: String,
    /// Fact value.
    pub value: String,
    /// Generation key, when any.
    pub generation: Option<String>,
    /// Provenance string.
    pub provenance: String,
    /// Learned-at time, when known.
    pub learned_at: Option<String>,
    /// Recorded-at, Unix epoch seconds.
    pub recorded_epoch: i64,
    /// Decided content label (`sfw` / `nsfw`).
    pub content_label: String,
    /// True when a supersession link retires this fact.
    pub superseded: bool,
}

/// Exact-match filters for [`FactStore::query_facts`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FactFilter {
    /// Schema filter (`tracking` / `memory`).
    pub schema: Option<String>,
    /// Entity filter (exact).
    pub entity: Option<String>,
    /// Attribute filter (exact).
    pub attribute: Option<String>,
    /// Generation filter (exact).
    pub generation: Option<String>,
}

/// The outcome of one ingest run: what was new, what already
/// stood, what was linked.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct IngestCounts {
    /// Facts inserted by this run.
    pub inserted: usize,
    /// Facts that already stood (content-addressed duplicates).
    pub duplicates: usize,
    /// Supersession links added by this run.
    pub links_added: usize,
}

/// One artefact registration (the manifest shape and the
/// programmatic shape are the same struct).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArtefactInput {
    /// Display name — the name an agent would ask for.
    pub name: String,
    /// Alternate names that must resolve to the same artefact.
    #[serde(default)]
    pub aliases: Vec<String>,
    /// Artefact kind (`tool`, `record`, `tracker_row`, `repo`,
    /// `seat`, `document`, … — open vocabulary, recorded as-is).
    pub kind: String,
    /// Canonical filesystem path, when the artefact exists.
    /// Absent exactly when `state` is `absent`.
    #[serde(default)]
    pub canonical_path: Option<String>,
    /// Machine the path lives on (`primo`, `hatch`).
    #[serde(default = "default_machine")]
    pub machine: String,
    /// State of record (`present`, `absent`, `live`, `closed`,
    /// `indexed`, … — the producing surface's own word).
    pub state: String,
    /// Integrity anchor (record-seal hash, sha256, commit),
    /// when the artefact class has one.
    #[serde(default)]
    pub anchor: Option<String>,
    /// What kind of anchor (`record-seal`, `sha256`, `git-commit`).
    #[serde(default)]
    pub anchor_kind: Option<String>,
    /// Where this registration came from — required.
    pub provenance: String,
    /// Claimed content label (`sfw` / `nsfw`); decided at ingest
    /// under bloch law with the provenance as evidence.
    #[serde(default)]
    pub content_label: Option<String>,
    /// Family-specific extra attributes (skill pin/installed
    /// versions, tool counts, card/config/shadow state, cell
    /// enrolment detail): each becomes a single-valued attribute
    /// fact on the artefact entity, in the same shape.
    #[serde(default)]
    pub attributes: Vec<(String, String)>,
}

fn default_machine() -> String {
    "primo".to_string()
}

/// One near-match candidate from a resolution fallback.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResolveCandidate {
    /// The candidate artefact's display name.
    pub name: String,
    /// Its kind.
    pub kind: Option<String>,
    /// Its canonical path, when it has one.
    pub canonical_path: Option<String>,
}

/// The one-query resolution answer: name in, canonical path +
/// state + provenance out. `status` is `resolved` (the artefact
/// stands as recorded), `absent` (a checked-and-not-found fact
/// of record), `ambiguous` (the name names more than one
/// artefact), or `not_indexed` (no entry — with near-match
/// candidates when the store holds any).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResolveAnswer {
    /// Resolution status (see the type docs).
    pub status: String,
    /// The name as asked.
    pub name: String,
    /// The normalised name key the lookup used.
    pub name_key: String,
    /// The artefact's display name of record.
    pub artefact_name: Option<String>,
    /// The artefact's kind.
    pub kind: Option<String>,
    /// Canonical path (absent exactly for `absent` artefacts).
    pub canonical_path: Option<String>,
    /// Machine the path lives on.
    pub machine: Option<String>,
    /// State of record.
    pub state: Option<String>,
    /// Integrity anchor, when the class has one.
    pub anchor: Option<String>,
    /// Anchor kind.
    pub anchor_kind: Option<String>,
    /// Provenance of the registration.
    pub provenance: Option<String>,
    /// Near-match candidates (fallback only).
    pub candidates: Vec<ResolveCandidate>,
}

/// A generation-vs-generation set difference over one repo's
/// `defines` facts — the longitudinal diff as one query.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GenerationDiff {
    /// The repo entity (`repo:<owner>/<repo>`).
    pub repo: String,
    /// The FROM generation (tree-hash).
    pub from_generation: String,
    /// The TO generation (tree-hash).
    pub to_generation: String,
    /// Symbols defined in FROM only.
    pub only_from: u64,
    /// Symbols defined in TO only.
    pub only_to: u64,
    /// Symbols defined in both.
    pub both: u64,
    /// Total distinct defined symbols in FROM.
    pub total_from: u64,
    /// Total distinct defined symbols in TO.
    pub total_to: u64,
    /// A bounded sample of the TO-only symbols.
    pub sample_only_to: Vec<String>,
}

/// Store census for the status face.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FactStatus {
    /// Total facts in the log.
    pub facts: u64,
    /// Current (unsuperseded) facts.
    pub current_facts: u64,
    /// Supersession links.
    pub links: u64,
    /// Facts per schema.
    pub tracking_facts: u64,
    /// Facts per schema.
    pub memory_facts: u64,
    /// Registered artefacts (distinct artefact entities).
    pub artefacts: u64,
    /// Distinct repos carrying generation facts.
    pub repos_with_generations: u64,
    /// Full-text indexed documents.
    pub search_documents: u64,
}

/// Normalise a name to its lookup key: lowercase, every run of
/// non-alphanumeric characters collapsed to one `-`, edges
/// trimmed. `Hypnosis Knight-Princess`, `hypnosis_knight
/// princess` and `HYPNOSIS-KNIGHT-PRINCESS` are the same key.
pub fn name_key(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut pending_dash = false;
    for c in name.chars() {
        if c.is_alphanumeric() {
            if pending_dash && !out.is_empty() {
                out.push('-');
            }
            pending_dash = false;
            out.extend(c.to_lowercase());
        } else {
            pending_dash = true;
        }
    }
    out
}

/// The default fact-store path: bloch's XDG data home
/// (`$XDG_DATA_HOME/bloch/bloch.sqlite`, else
/// `~/.local/share/bloch/bloch.sqlite`). None when no home is
/// resolvable.
pub fn default_db_path() -> Option<PathBuf> {
    if let Some(x) = std::env::var_os("XDG_DATA_HOME") {
        if !x.is_empty() {
            return Some(PathBuf::from(x).join("bloch").join("bloch.sqlite"));
        }
    }
    std::env::var_os("HOME").map(|h| {
        PathBuf::from(h)
            .join(".local")
            .join("share")
            .join("bloch")
            .join("bloch.sqlite")
    })
}

fn invalid(detail: &str) -> String {
    String::from(McpRefusal::InvalidFact(detail.to_string()))
}

fn corrupt(detail: &str) -> String {
    String::from(McpRefusal::CorruptFactStore(detail.to_string()))
}

fn validate_fact(input: &FactInput) -> Result<(), String> {
    if input.schema != SCHEMA_TRACKING && input.schema != SCHEMA_MEMORY {
        return Err(invalid(&format!(
            "schema '{}' is not tracking|memory",
            input.schema
        )));
    }
    if input.entity.is_empty() || input.entity.chars().count() > ENTITY_MAX_CHARS {
        return Err(invalid(&format!(
            "entity must be 1..={ENTITY_MAX_CHARS} characters"
        )));
    }
    if input.attribute.is_empty() || input.attribute.chars().count() > ATTRIBUTE_MAX_CHARS {
        return Err(invalid(&format!(
            "attribute must be 1..={ATTRIBUTE_MAX_CHARS} characters"
        )));
    }
    if input.value.chars().count() > VALUE_MAX_CHARS {
        return Err(invalid(&format!(
            "value over the {VALUE_MAX_CHARS}-character bound"
        )));
    }
    if input.provenance.trim().is_empty() || input.provenance.chars().count() > PROVENANCE_MAX_CHARS
    {
        return Err(invalid(&format!(
            "provenance must be 1..={PROVENANCE_MAX_CHARS} characters"
        )));
    }
    Ok(())
}

fn dedupe_key(input: &FactInput) -> String {
    let joined = format!(
        "{}\u{0}{}\u{0}{}\u{0}{}\u{0}{}\u{0}{}",
        input.schema,
        input.entity,
        input.attribute,
        input.value,
        input.generation.as_deref().unwrap_or(""),
        input.provenance
    );
    crate::content_sha256(joined.as_bytes())
}

/// A handle on one fact-store file. Opening creates the file
/// (and its parent directories) and applies the schema; the WAL
/// journal mode is set on the file itself, so every later open
/// inherits it.
#[derive(Debug)]
pub struct FactStore {
    conn: Connection,
    path: PathBuf,
}

impl FactStore {
    /// Open (creating when missing) the fact store at `path`.
    pub fn open(path: &Path) -> Result<FactStore, String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| corrupt(&format!("create {}: {e}", parent.display())))?;
            }
        }
        let conn = Connection::open(path)
            .map_err(|e| corrupt(&format!("open {}: {e}", path.display())))?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA busy_timeout = 5000;")
            .map_err(|e| corrupt(&format!("journal mode: {e}")))?;
        conn.execute_batch(SCHEMA_SQL)
            .map_err(|e| corrupt(&format!("schema: {e}")))?;
        Ok(FactStore {
            conn,
            path: path.to_path_buf(),
        })
    }

    /// The store file this handle writes.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Append one fact. Returns the new fact's seq, or None when
    /// the identical fact already stands (content-addressed
    /// idempotence — a re-ingest is a no-op, never a duplicate).
    pub fn append(&self, input: &FactInput, recorded_epoch: i64) -> Result<Option<i64>, String> {
        validate_fact(input)?;
        let dedupe = dedupe_key(input);
        let n = self
            .conn
            .execute(
                "INSERT OR IGNORE INTO facts \
                 (schema, entity, attribute, value, generation, provenance, learned_at, \
                  recorded_epoch, content_label, dedupe) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    input.schema,
                    input.entity,
                    input.attribute,
                    input.value,
                    input.generation,
                    input.provenance,
                    input.learned_at,
                    recorded_epoch,
                    input.content_label.as_str(),
                    dedupe,
                ],
            )
            .map_err(|e| corrupt(&format!("append fact: {e}")))?;
        if n == 0 {
            return Ok(None);
        }
        Ok(Some(self.conn.last_insert_rowid()))
    }

    /// The seq of the standing (dedupe-identical) fact, when it
    /// exists — how an ingest finds the fact it just appended or
    /// found already standing.
    pub fn seq_of(&self, input: &FactInput) -> Result<Option<i64>, String> {
        let dedupe = dedupe_key(input);
        let seq = self
            .conn
            .query_row(
                "SELECT seq FROM facts WHERE dedupe = ?1",
                params![dedupe],
                |row| row.get::<_, i64>(0),
            )
            .optional()
            .map_err(|e| corrupt(&format!("seq lookup: {e}")))?;
        Ok(seq)
    }

    /// Link `new_seq` as superseding `old_seq`. Re-linking the
    /// same pair is a no-op. A self-link or a link naming a
    /// missing fact is refused by name.
    pub fn supersede(
        &self,
        new_seq: i64,
        old_seq: i64,
        recorded_epoch: i64,
    ) -> Result<bool, String> {
        if new_seq == old_seq {
            return Err(invalid(&format!("fact {new_seq} cannot supersede itself")));
        }
        let n = self
            .conn
            .execute(
                "INSERT OR IGNORE INTO fact_links (from_fact, to_fact, kind, recorded_epoch) \
                 VALUES (?1, ?2, 'supersedes', ?3)",
                params![new_seq, old_seq, recorded_epoch],
            )
            .map_err(|e| corrupt(&format!("supersede {old_seq} by {new_seq}: {e}")))?;
        Ok(n > 0)
    }

    /// Set a single-valued attribute: append the fact, and when a
    /// DIFFERENT current fact stands for the same (schema,
    /// entity, attribute, generation), supersede it. This is how
    /// state changes enter an append-only log.
    pub fn set_attribute(
        &self,
        input: &FactInput,
        counts: &mut IngestCounts,
        recorded_epoch: i64,
    ) -> Result<(), String> {
        let prior = self.current_fact_seqs(
            &input.schema,
            &input.entity,
            &input.attribute,
            input.generation.as_deref(),
        )?;
        match self.append(input, recorded_epoch)? {
            Some(seq) => {
                counts.inserted += 1;
                for old in prior {
                    if old != seq && self.supersede(seq, old, recorded_epoch)? {
                        counts.links_added += 1;
                    }
                }
            }
            None => counts.duplicates += 1,
        }
        Ok(())
    }

    fn current_fact_seqs(
        &self,
        schema: &str,
        entity: &str,
        attribute: &str,
        generation: Option<&str>,
    ) -> Result<Vec<i64>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT seq FROM current_facts \
                 WHERE schema = ?1 AND entity = ?2 AND attribute = ?3 \
                 AND generation IS ?4",
            )
            .map_err(|e| corrupt(&format!("current seq prepare: {e}")))?;
        let rows = stmt
            .query_map(params![schema, entity, attribute, generation], |row| {
                row.get::<_, i64>(0)
            })
            .map_err(|e| corrupt(&format!("current seq query: {e}")))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| corrupt(&format!("current seq row: {e}")))?);
        }
        Ok(out)
    }

    /// Query facts by exact-match filters. `current_only` reads
    /// the current view; otherwise the full log, with each row's
    /// superseded flag set. Label law: nsfw facts are returned
    /// only under `clearance_all`.
    pub fn query_facts(
        &self,
        filter: &FactFilter,
        current_only: bool,
        clearance_all: bool,
        limit: usize,
    ) -> Result<Vec<FactRow>, String> {
        let limit = limit.clamp(1, QUERY_LIMIT_MAX);
        let source = if current_only {
            "current_facts"
        } else {
            "facts"
        };
        let sql = format!(
            "SELECT seq, schema, entity, attribute, value, generation, provenance, \
             learned_at, recorded_epoch, content_label, \
             EXISTS (SELECT 1 FROM fact_links l WHERE l.to_fact = facts.seq \
                     AND l.kind = 'supersedes') \
             FROM {source} AS facts \
             WHERE (?1 IS NULL OR schema = ?1) \
             AND (?2 IS NULL OR entity = ?2) \
             AND (?3 IS NULL OR attribute = ?3) \
             AND (?4 IS NULL OR generation = ?4) \
             AND (?5 OR content_label = 'sfw') \
             ORDER BY seq LIMIT ?6"
        );
        let mut stmt = self
            .conn
            .prepare(&sql)
            .map_err(|e| corrupt(&format!("fact query prepare: {e}")))?;
        let rows = stmt
            .query_map(
                params![
                    filter.schema,
                    filter.entity,
                    filter.attribute,
                    filter.generation,
                    clearance_all,
                    limit as i64,
                ],
                |row| {
                    Ok(FactRow {
                        seq: row.get(0)?,
                        schema: row.get(1)?,
                        entity: row.get(2)?,
                        attribute: row.get(3)?,
                        value: row.get(4)?,
                        generation: row.get(5)?,
                        provenance: row.get(6)?,
                        learned_at: row.get(7)?,
                        recorded_epoch: row.get(8)?,
                        content_label: row.get(9)?,
                        superseded: row.get::<_, i64>(10)? != 0,
                    })
                },
            )
            .map_err(|e| corrupt(&format!("fact query: {e}")))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| corrupt(&format!("fact query row: {e}")))?);
        }
        Ok(out)
    }

    /// Index one document into the full-text search (record text,
    /// claim text). Re-indexing the same ref replaces its rows —
    /// the FTS index is derived state, rebuilt freely.
    pub fn index_text(&self, kind: &str, ref_: &str, text: &str) -> Result<(), String> {
        self.conn
            .execute(
                "DELETE FROM record_search WHERE kind = ?1 AND ref = ?2",
                params![kind, ref_],
            )
            .map_err(|e| corrupt(&format!("fts clear {ref_}: {e}")))?;
        self.conn
            .execute(
                "INSERT INTO record_search (kind, ref, text) VALUES (?1, ?2, ?3)",
                params![kind, ref_, text],
            )
            .map_err(|e| corrupt(&format!("fts insert {ref_}: {e}")))?;
        Ok(())
    }

    /// Full-text search over indexed record/claim text. Returns
    /// (kind, ref) pairs, best first.
    pub fn search_text(&self, query: &str, limit: usize) -> Result<Vec<(String, String)>, String> {
        let limit = limit.clamp(1, QUERY_LIMIT_MAX);
        // FTS5 MATCH over a phrase-per-token AND: quote each token
        // so caller text can never become FTS syntax.
        let expr: Vec<String> = query
            .split_whitespace()
            .map(|t| format!("\"{}\"", t.replace('"', "\"\"")))
            .collect();
        if expr.is_empty() {
            return Ok(Vec::new());
        }
        let mut stmt = self
            .conn
            .prepare(
                "SELECT kind, ref FROM record_search WHERE record_search MATCH ?1 \
                 ORDER BY rank LIMIT ?2",
            )
            .map_err(|e| corrupt(&format!("fts prepare: {e}")))?;
        let rows = stmt
            .query_map(params![expr.join(" "), limit as i64], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| corrupt(&format!("fts query: {e}")))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| corrupt(&format!("fts row: {e}")))?);
        }
        Ok(out)
    }

    /// The one-query resolution verb: NAME in, canonical path +
    /// state + provenance out. Exact key first, then alias, then
    /// a token-overlap candidate scan over registered artefacts
    /// (the honest fallback: the answer says `not_indexed` and
    /// shows its near matches rather than guessing). Label law:
    /// an artefact whose facts are nsfw-labelled is
    /// indistinguishable from unindexed under general clearance.
    pub fn resolve(&self, name: &str, clearance_all: bool) -> Result<ResolveAnswer, String> {
        if name.trim().is_empty() || name.chars().count() > NAME_MAX_CHARS {
            return Err(invalid(&format!(
                "name must be 1..={NAME_MAX_CHARS} characters"
            )));
        }
        let key = name_key(name);
        let mut answer = ResolveAnswer {
            status: "not_indexed".to_string(),
            name: name.to_string(),
            name_key: key.clone(),
            artefact_name: None,
            kind: None,
            canonical_path: None,
            machine: None,
            state: None,
            anchor: None,
            anchor_kind: None,
            provenance: None,
            candidates: Vec::new(),
        };
        // Exact entity, then alias.
        let mut entities = self.artefact_entities_for_key(&key, clearance_all)?;
        if entities.is_empty() {
            entities = self.artefact_entities_for_alias(&key, clearance_all)?;
        }
        if entities.len() > 1 {
            answer.status = "ambiguous".to_string();
            for entity in &entities {
                if let Some(c) = self.artefact_candidate(entity)? {
                    answer.candidates.push(c);
                }
            }
            return Ok(answer);
        }
        if let Some(entity) = entities.into_iter().next() {
            let fields = self.artefact_fields(&entity)?;
            answer.artefact_name = fields.get("name").cloned();
            answer.kind = fields.get("kind").cloned();
            answer.canonical_path = fields.get("canonical_path").cloned();
            answer.machine = fields.get("machine").cloned();
            answer.state = fields.get("state").cloned();
            answer.anchor = fields.get("anchor").cloned();
            answer.anchor_kind = fields.get("anchor_kind").cloned();
            answer.provenance = fields.get("provenance").cloned();
            answer.status = if answer.state.as_deref() == Some("absent") {
                "absent".to_string()
            } else {
                "resolved".to_string()
            };
            return Ok(answer);
        }
        // Fallback: token overlap over visible artefact names.
        let wanted: HashSet<&str> = key.split('-').filter(|t| !t.is_empty()).collect();
        let mut scored: Vec<(usize, ResolveCandidate)> = Vec::new();
        for entity in self.all_artefact_entities(clearance_all)? {
            let fields = self.artefact_fields(&entity)?;
            let Some(display) = fields.get("name") else {
                continue;
            };
            let have: HashSet<String> = name_key(display)
                .split('-')
                .filter(|t| !t.is_empty())
                .map(|t| t.to_string())
                .collect();
            let overlap = wanted.iter().filter(|t| have.contains(**t)).count();
            if overlap > 0 {
                scored.push((
                    overlap,
                    ResolveCandidate {
                        name: display.clone(),
                        kind: fields.get("kind").cloned(),
                        canonical_path: fields.get("canonical_path").cloned(),
                    },
                ));
            }
        }
        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
        answer.candidates = scored
            .into_iter()
            .take(RESOLVE_CANDIDATES_MAX)
            .map(|(_, c)| c)
            .collect();
        Ok(answer)
    }

    fn artefact_entities_for_key(
        &self,
        key: &str,
        clearance_all: bool,
    ) -> Result<Vec<String>, String> {
        let entity = format!("artefact:{key}");
        let n: i64 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM current_facts WHERE entity = ?1 \
                 AND (?2 OR content_label = 'sfw')",
                params![entity, clearance_all],
                |row| row.get(0),
            )
            .map_err(|e| corrupt(&format!("resolve key count: {e}")))?;
        if n > 0 {
            Ok(vec![entity])
        } else {
            Ok(Vec::new())
        }
    }

    fn artefact_entities_for_alias(
        &self,
        key: &str,
        clearance_all: bool,
    ) -> Result<Vec<String>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT DISTINCT entity FROM current_facts \
                 WHERE attribute = 'alias' AND value = ?1 \
                 AND (?2 OR content_label = 'sfw') ORDER BY entity",
            )
            .map_err(|e| corrupt(&format!("resolve alias prepare: {e}")))?;
        let rows = stmt
            .query_map(params![key, clearance_all], |row| row.get::<_, String>(0))
            .map_err(|e| corrupt(&format!("resolve alias query: {e}")))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| corrupt(&format!("resolve alias row: {e}")))?);
        }
        Ok(out)
    }

    fn all_artefact_entities(&self, clearance_all: bool) -> Result<Vec<String>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT DISTINCT entity FROM current_facts \
                 WHERE entity LIKE 'artefact:%' AND (?1 OR content_label = 'sfw') \
                 ORDER BY entity",
            )
            .map_err(|e| corrupt(&format!("artefact census prepare: {e}")))?;
        let rows = stmt
            .query_map(params![clearance_all], |row| row.get::<_, String>(0))
            .map_err(|e| corrupt(&format!("artefact census query: {e}")))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| corrupt(&format!("artefact census row: {e}")))?);
        }
        Ok(out)
    }

    /// The current single-valued attribute map of one artefact
    /// entity (name/kind/canonical_path/machine/state/anchor/
    /// anchor_kind/provenance).
    fn artefact_fields(&self, entity: &str) -> Result<HashMap<String, String>, String> {
        let rows = self.query_facts(
            &FactFilter {
                schema: Some(SCHEMA_TRACKING.to_string()),
                entity: Some(entity.to_string()),
                attribute: None,
                generation: None,
            },
            true,
            true,
            QUERY_LIMIT_MAX,
        )?;
        let mut fields = HashMap::new();
        for row in rows {
            if row.attribute != "alias" {
                fields.insert(row.attribute, row.value);
            }
        }
        Ok(fields)
    }

    fn artefact_candidate(&self, entity: &str) -> Result<Option<ResolveCandidate>, String> {
        let fields = self.artefact_fields(entity)?;
        Ok(fields.get("name").map(|display| ResolveCandidate {
            name: display.clone(),
            kind: fields.get("kind").cloned(),
            canonical_path: fields.get("canonical_path").cloned(),
        }))
    }

    /// The longitudinal diff as ONE query shape: set differences
    /// over one repo entity's `defines` facts between two
    /// generations (the EXCEPT form), with the arithmetic closed
    /// in the answer (only_from + both = total_from, only_to +
    /// both = total_to — the caller reconciles, the store
    /// guarantees the sets are the log's own).
    pub fn diff_generations(
        &self,
        repo_entity: &str,
        from_generation: &str,
        to_generation: &str,
    ) -> Result<GenerationDiff, String> {
        // Each statement binds exactly its own parameters:
        // ?1 = repo entity, ?2 = FROM generation, ?3 = TO
        // generation in the two-set statements; the totals bind
        // (?1, ?2) with ?2 = the generation they total.
        let count3 = |sql: &str| -> Result<u64, String> {
            let n: i64 = self
                .conn
                .query_row(
                    sql,
                    params![repo_entity, from_generation, to_generation],
                    |row| row.get(0),
                )
                .map_err(|e| corrupt(&format!("generation diff: {e}")))?;
            Ok(n as u64)
        };
        let count_total = |generation: &str| -> Result<u64, String> {
            let n: i64 = self
                .conn
                .query_row(
                    "SELECT COUNT(*) FROM (SELECT DISTINCT value FROM facts \
                     WHERE entity = ?1 AND attribute = 'defines' AND generation = ?2)",
                    params![repo_entity, generation],
                    |row| row.get(0),
                )
                .map_err(|e| corrupt(&format!("generation diff total: {e}")))?;
            Ok(n as u64)
        };
        let set = "SELECT value FROM facts WHERE entity = ?1 AND attribute = 'defines'";
        let total_from = count_total(from_generation)?;
        let total_to = count_total(to_generation)?;
        let only_from = count3(&format!(
            "SELECT COUNT(*) FROM ({set} AND generation = ?2 \
             EXCEPT {set} AND generation = ?3)"
        ))?;
        let only_to = count3(&format!(
            "SELECT COUNT(*) FROM ({set} AND generation = ?3 \
             EXCEPT {set} AND generation = ?2)"
        ))?;
        let both = count3(&format!(
            "SELECT COUNT(*) FROM ({set} AND generation = ?2 \
             INTERSECT {set} AND generation = ?3)"
        ))?;
        let mut stmt = self
            .conn
            .prepare(&format!(
                "SELECT value FROM ({set} AND generation = ?3 \
                 EXCEPT {set} AND generation = ?2) ORDER BY value LIMIT 20"
            ))
            .map_err(|e| corrupt(&format!("generation diff sample prepare: {e}")))?;
        let rows = stmt
            .query_map(
                params![repo_entity, from_generation, to_generation],
                |row| row.get::<_, String>(0),
            )
            .map_err(|e| corrupt(&format!("generation diff sample: {e}")))?;
        let mut sample = Vec::new();
        for row in rows {
            sample.push(row.map_err(|e| corrupt(&format!("generation diff sample row: {e}")))?);
        }
        Ok(GenerationDiff {
            repo: repo_entity.to_string(),
            from_generation: from_generation.to_string(),
            to_generation: to_generation.to_string(),
            only_from,
            only_to,
            both,
            total_from,
            total_to,
            sample_only_to: sample,
        })
    }

    /// Store census (the status face).
    pub fn status(&self) -> Result<FactStatus, String> {
        let one = |sql: &str| -> Result<u64, String> {
            let n: i64 = self
                .conn
                .query_row(sql, [], |row| row.get(0))
                .map_err(|e| corrupt(&format!("fact status: {e}")))?;
            Ok(n as u64)
        };
        Ok(FactStatus {
            facts: one("SELECT COUNT(*) FROM facts")?,
            current_facts: one("SELECT COUNT(*) FROM current_facts")?,
            links: one("SELECT COUNT(*) FROM fact_links")?,
            tracking_facts: one("SELECT COUNT(*) FROM facts WHERE schema = 'tracking'")?,
            memory_facts: one("SELECT COUNT(*) FROM facts WHERE schema = 'memory'")?,
            artefacts: one(
                "SELECT COUNT(DISTINCT entity) FROM facts WHERE entity LIKE 'artefact:%'",
            )?,
            repos_with_generations: one(
                "SELECT COUNT(DISTINCT entity) FROM facts WHERE generation IS NOT NULL",
            )?,
            search_documents: one("SELECT COUNT(*) FROM record_search")?,
        })
    }

    /// Run `f` inside one transaction: commit on success, roll
    /// back on any error — a refused or failed ingest writes
    /// nothing.
    pub fn transact<T>(
        &self,
        f: impl FnOnce(&FactStore) -> Result<T, String>,
    ) -> Result<T, String> {
        self.conn
            .execute_batch("BEGIN IMMEDIATE")
            .map_err(|e| corrupt(&format!("begin: {e}")))?;
        match f(self) {
            Ok(value) => {
                self.conn
                    .execute_batch("COMMIT")
                    .map_err(|e| corrupt(&format!("commit: {e}")))?;
                Ok(value)
            }
            Err(e) => {
                let _ = self.conn.execute_batch("ROLLBACK");
                Err(e)
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Ingest: every family lands through the same fact shape. Ingests
// do not transact themselves; the caller wraps a whole ingest in
// [`FactStore::transact`] so a refused ingest writes nothing.
// ---------------------------------------------------------------------------

impl FactStore {
    /// Register one artefact: its single-valued attribute facts
    /// (name/kind/canonical_path/machine/state/anchor/anchor_kind/
    /// provenance + family extras) on the entity
    /// `artefact:<name-key>`, plus one multi-valued `alias` fact
    /// per alias. Re-registering with a changed state appends the
    /// new fact and supersedes the old — the registry's history
    /// is the log's history.
    pub fn ingest_artefact(
        &self,
        input: &ArtefactInput,
        recorded_epoch: i64,
    ) -> Result<IngestCounts, String> {
        if input.name.trim().is_empty() || input.name.chars().count() > NAME_MAX_CHARS {
            return Err(invalid(&format!(
                "artefact name must be 1..={NAME_MAX_CHARS} characters"
            )));
        }
        if input.provenance.trim().is_empty() {
            return Err(invalid("artefact provenance must not be empty"));
        }
        if input.state.trim().is_empty() {
            return Err(invalid("artefact state must not be empty"));
        }
        let claimed = match input.content_label.as_deref() {
            None => None,
            Some(raw) => Some(
                ContentLabel::parse(raw)
                    .ok_or_else(|| invalid(&format!("unknown content_label '{raw}' (sfw|nsfw)")))?,
            ),
        };
        let stamp = decide_content_label(Lane::General, claimed, &input.provenance);
        let label = stamp.content_label;
        let entity = format!("artefact:{}", name_key(&input.name));
        let mut counts = IngestCounts::default();
        let mut set = |attribute: &str, value: &str| -> Result<(), String> {
            self.set_attribute(
                &FactInput {
                    schema: SCHEMA_TRACKING.to_string(),
                    entity: entity.clone(),
                    attribute: attribute.to_string(),
                    value: value.to_string(),
                    generation: None,
                    provenance: input.provenance.clone(),
                    learned_at: None,
                    content_label: label,
                },
                &mut counts,
                recorded_epoch,
            )
        };
        set("name", &input.name)?;
        set("kind", &input.kind)?;
        if let Some(path) = &input.canonical_path {
            set("canonical_path", path)?;
        }
        set("machine", &input.machine)?;
        set("state", &input.state)?;
        if let Some(anchor) = &input.anchor {
            set("anchor", anchor)?;
        }
        if let Some(kind) = &input.anchor_kind {
            set("anchor_kind", kind)?;
        }
        set("provenance", &input.provenance)?;
        for (attribute, value) in &input.attributes {
            set(attribute, value)?;
        }
        for alias in &input.aliases {
            let alias_key = name_key(alias);
            if alias_key.is_empty() || alias_key == name_key(&input.name) {
                continue;
            }
            match self.append(
                &FactInput {
                    schema: SCHEMA_TRACKING.to_string(),
                    entity: entity.clone(),
                    attribute: "alias".to_string(),
                    value: alias_key,
                    generation: None,
                    provenance: input.provenance.clone(),
                    learned_at: None,
                    content_label: label,
                },
                recorded_epoch,
            )? {
                Some(_) => counts.inserted += 1,
                None => counts.duplicates += 1,
            }
        }
        Ok(counts)
    }

    /// Register a batch of artefacts (the curated-manifest and
    /// census route).
    pub fn ingest_artefacts(
        &self,
        inputs: &[ArtefactInput],
        recorded_epoch: i64,
    ) -> Result<IngestCounts, String> {
        let mut total = IngestCounts::default();
        for input in inputs {
            let c = self.ingest_artefact(input, recorded_epoch)?;
            total.inserted += c.inserted;
            total.duplicates += c.duplicates;
            total.links_added += c.links_added;
        }
        Ok(total)
    }

    /// Ingest the seat registry: one `seat:<path>` entity per
    /// seat with its registration fields as single-valued facts,
    /// plus an artefact registration under the seat's directory
    /// name when that name is unique across the registry (a
    /// shared basename would merge two seats into one artefact —
    /// those seats stay resolvable by path through fact_query,
    /// and the skip is counted in the caller's report via the
    /// returned per-seat outcomes).
    pub fn ingest_seats(
        &self,
        seats: &[crate::seat::SeatRecord],
        source: &str,
        recorded_epoch: i64,
    ) -> Result<IngestCounts, String> {
        let mut counts = IngestCounts::default();
        let mut basenames: HashMap<String, usize> = HashMap::new();
        for seat in seats {
            let base = Path::new(&seat.path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            *basenames.entry(base).or_insert(0) += 1;
        }
        for seat in seats {
            let label = seat.label().ok_or_else(|| {
                corrupt(&format!(
                    "seat '{}' has an unparseable content label '{}'",
                    seat.path, seat.content_label
                ))
            })?;
            let entity = format!("seat:{}", seat.path);
            let learned = Some(crate::roadmap::iso8601_utc(seat.registered_epoch));
            let mut set = |attribute: &str, value: &str| -> Result<(), String> {
                self.set_attribute(
                    &FactInput {
                        schema: SCHEMA_TRACKING.to_string(),
                        entity: entity.clone(),
                        attribute: attribute.to_string(),
                        value: value.to_string(),
                        generation: None,
                        provenance: source.to_string(),
                        learned_at: learned.clone(),
                        content_label: label,
                    },
                    &mut counts,
                    recorded_epoch,
                )
            };
            set("tracker", &seat.tracker)?;
            set("purpose", &seat.purpose)?;
            set("state", &seat.state)?;
            set("origin_lane", &seat.origin_lane)?;
            set("content_label", &seat.content_label)?;
            if let Some(v) = &seat.repo_root {
                set("repo_root", v)?;
            }
            if let Some(v) = &seat.repo_remote {
                set("repo_remote", v)?;
            }
            if let Some(v) = &seat.branch {
                set("branch", v)?;
            }
            if let Some(v) = &seat.base_commit {
                set("base_commit", v)?;
            }
            if let Some(v) = &seat.final_head {
                set("final_head", v)?;
            }
            let base = Path::new(&seat.path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if !base.is_empty() && basenames.get(&base) == Some(&1) {
                let c = self.ingest_artefact(
                    &ArtefactInput {
                        name: base,
                        aliases: Vec::new(),
                        kind: "seat".to_string(),
                        canonical_path: Some(seat.path.clone()),
                        machine: "primo".to_string(),
                        state: seat.state.clone(),
                        anchor: seat.base_commit.clone(),
                        anchor_kind: Some("git-commit".to_string()),
                        provenance: source.to_string(),
                        content_label: Some(seat.content_label.clone()),
                        attributes: vec![("tracker".to_string(), seat.tracker.clone())],
                    },
                    recorded_epoch,
                )?;
                counts.inserted += c.inserted;
                counts.duplicates += c.duplicates;
                counts.links_added += c.links_added;
            }
        }
        Ok(counts)
    }

    /// Ingest one claims file's text (the B1 shape) as MEMORY
    /// facts: entity = claim subject, attribute = claim
    /// predicate, value = claim value, provenance carrying the
    /// claims-file position and the claim's own source.
    /// Supersession links follow the claims' own `supersedes`
    /// ids where the id is unambiguous in the file (the B1 rule).
    /// Lane-predicate claims (lane_log / lane_record /
    /// lane_binary_pointer) additionally land as TRACKING facts
    /// — the lane-evidence pointers — and every claim's text is
    /// indexed for search. Returns the counts and the number of
    /// B1 refusals (refused claims are data: counted, named in
    /// the caller's report, never silently dropped).
    pub fn ingest_claims_text(
        &self,
        repo: &str,
        rel: &str,
        text: &str,
        origin: Lane,
        recorded_epoch: i64,
    ) -> Result<(IngestCounts, usize), String> {
        let (claims, refusals) = parse_claims_file(repo, rel, text, origin)?;
        let mut counts = IngestCounts::default();
        let mut seq_by_id: HashMap<String, i64> = HashMap::new();
        let mut ambiguous_ids: HashSet<String> = HashSet::new();
        for claim in &claims {
            let provenance = format!("{repo}:{rel}:{} (source: {})", claim.line, claim.source);
            let input = FactInput {
                schema: SCHEMA_MEMORY.to_string(),
                entity: claim.subject.clone(),
                attribute: claim.predicate.clone(),
                value: claim.value.clone(),
                generation: None,
                provenance: provenance.clone(),
                learned_at: claim.recorded_at.clone(),
                content_label: claim.label.content_label,
            };
            let seq = match self.append(&input, recorded_epoch)? {
                Some(seq) => {
                    counts.inserted += 1;
                    seq
                }
                None => {
                    counts.duplicates += 1;
                    self.seq_of(&input)?.unwrap_or_default()
                }
            };
            if seq_by_id.contains_key(&claim.id) {
                ambiguous_ids.insert(claim.id.clone());
            } else {
                seq_by_id.insert(claim.id.clone(), seq);
            }
            if matches!(
                claim.predicate.as_str(),
                "lane_log" | "lane_record" | "lane_binary_pointer"
            ) {
                match self.append(
                    &FactInput {
                        schema: SCHEMA_TRACKING.to_string(),
                        entity: format!("lane:{}", claim.subject),
                        attribute: claim.predicate.clone(),
                        value: claim.value.clone(),
                        generation: None,
                        provenance,
                        learned_at: claim.recorded_at.clone(),
                        content_label: claim.label.content_label,
                    },
                    recorded_epoch,
                )? {
                    Some(_) => counts.inserted += 1,
                    None => counts.duplicates += 1,
                }
            }
            self.index_text(
                "claim",
                &claim.id,
                &format!("{} {} {}", claim.subject, claim.predicate, claim.value),
            )?;
        }
        for claim in &claims {
            if let Some(target) = &claim.supersedes {
                if ambiguous_ids.contains(target) {
                    continue;
                }
                if let (Some(&new_seq), Some(&old_seq)) =
                    (seq_by_id.get(&claim.id), seq_by_id.get(target))
                {
                    if self.supersede(new_seq, old_seq, recorded_epoch)? {
                        counts.links_added += 1;
                    }
                }
            }
        }
        Ok((counts, refusals.len()))
    }

    /// Index a lane-records repo's record files into full-text
    /// search (kind `lane_record`, ref = absolute path). Files
    /// over the text bound or not valid UTF-8 are skipped and
    /// counted. Returns (indexed, skipped).
    pub fn ingest_lane_record_files(&self, records_root: &Path) -> Result<(usize, usize), String> {
        let agents = records_root.join(".agents").join("memory");
        let home = if agents.is_dir() {
            agents
        } else {
            records_root.join(".ai").join("memory")
        };
        let mut files: Vec<PathBuf> = Vec::new();
        for entry in walkdir::WalkDir::new(&home).follow_links(false) {
            let entry = entry.map_err(|e| corrupt(&format!("walk records: {e}")))?;
            if entry.file_type().is_file() && entry.path().extension().is_some_and(|x| x == "md") {
                files.push(entry.path().to_path_buf());
            }
            if files.len() > RECORD_FILES_MAX {
                return Err(invalid(&format!(
                    "lane-record files exceed the {RECORD_FILES_MAX} bound"
                )));
            }
        }
        files.sort();
        let mut indexed = 0usize;
        let mut skipped = 0usize;
        for path in files {
            let meta = std::fs::metadata(&path)
                .map_err(|e| corrupt(&format!("stat {}: {e}", path.display())))?;
            if meta.len() as usize > RECORD_TEXT_MAX_BYTES {
                skipped += 1;
                continue;
            }
            let bytes = std::fs::read(&path)
                .map_err(|e| corrupt(&format!("read {}: {e}", path.display())))?;
            let Ok(text) = String::from_utf8(bytes) else {
                skipped += 1;
                continue;
            };
            self.index_text("lane_record", &path.to_string_lossy(), &text)?;
            indexed += 1;
        }
        Ok((indexed, skipped))
    }

    /// Ingest ONE SCIP index generation from the content-
    /// addressed store: the repo artefact registration (from the
    /// generation's manifest), the generation's commit/index
    /// facts, and one `defines` fact per distinct symbol the
    /// generation's index defines (raw SCIP symbol strings —
    /// unique per definition — so an independent probe can
    /// reconcile counts 1:1). The protobuf payload is read for
    /// extraction only; it is never stored.
    pub fn ingest_scip_generation(
        &self,
        store_root: &Path,
        owner: &str,
        repo: &str,
        tree_hash: &str,
        recorded_epoch: i64,
    ) -> Result<IngestCounts, String> {
        let gen_dir = store_root.join(owner).join(repo).join(tree_hash);
        let manifest_path = gen_dir.join("manifest.json");
        let manifest_text = std::fs::read_to_string(&manifest_path)
            .map_err(|e| invalid(&format!("read {}: {e}", manifest_path.display())))?;
        let manifest: serde_json::Value = serde_json::from_str(&manifest_text)
            .map_err(|e| invalid(&format!("parse {}: {e}", manifest_path.display())))?;
        let field = |key: &str| -> Option<String> {
            manifest
                .get(key)
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        };
        let mirror_path = field("mirror_path")
            .ok_or_else(|| invalid(&format!("{} names no mirror_path", manifest_path.display())))?;
        let commit_hash = field("commit_hash");
        let index_sha256 = field("index_sha256");
        let primary = field("primary_index_file").unwrap_or_else(|| "index.scip".to_string());
        let generated_at = manifest
            .get("generated_at_unix")
            .and_then(|v| v.as_i64())
            .map(crate::roadmap::iso8601_utc);
        let index_path = gen_dir.join(&primary);
        let data = std::fs::read(&index_path)
            .map_err(|e| invalid(&format!("read {}: {e}", index_path.display())))?;
        let index: scip::types::Index = protobuf::Message::parse_from_bytes(&data)
            .map_err(|e| invalid(&format!("parse {}: {e}", index_path.display())))?;
        let mut symbols: BTreeSet<String> = BTreeSet::new();
        for document in &index.documents {
            for occurrence in &document.occurrences {
                if occurrence.symbol.is_empty() {
                    continue;
                }
                if (occurrence.symbol_roles & scip::types::SymbolRole::Definition as i32) != 0 {
                    symbols.insert(occurrence.symbol.clone());
                }
            }
        }
        let origin = repo_lane(Path::new(&mirror_path));
        let stamp = decide_content_label(origin, None, "");
        let label = stamp.content_label;
        let provenance = format!("scip index store manifest {}", manifest_path.display());
        let mut counts = IngestCounts::default();
        let c = self.ingest_artefact(
            &ArtefactInput {
                name: repo.to_string(),
                aliases: Vec::new(),
                kind: "repo".to_string(),
                canonical_path: Some(mirror_path.clone()),
                machine: "primo".to_string(),
                state: "indexed".to_string(),
                anchor: index_sha256.clone(),
                anchor_kind: Some("sha256".to_string()),
                provenance: provenance.clone(),
                content_label: Some(label.as_str().to_string()),
                attributes: Vec::new(),
            },
            recorded_epoch,
        )?;
        counts.inserted += c.inserted;
        counts.duplicates += c.duplicates;
        counts.links_added += c.links_added;
        let entity = format!("repo:{owner}/{repo}");
        let mut set_gen = |attribute: &str, value: &str| -> Result<(), String> {
            self.set_attribute(
                &FactInput {
                    schema: SCHEMA_TRACKING.to_string(),
                    entity: entity.clone(),
                    attribute: attribute.to_string(),
                    value: value.to_string(),
                    generation: Some(tree_hash.to_string()),
                    provenance: provenance.clone(),
                    learned_at: generated_at.clone(),
                    content_label: label,
                },
                &mut counts,
                recorded_epoch,
            )
        };
        if let Some(commit) = &commit_hash {
            set_gen("commit", commit)?;
        }
        if let Some(sha) = &index_sha256 {
            set_gen("index_sha256", sha)?;
        }
        let symbol_provenance = format!(
            "scip index {} (sha256 {})",
            index_path.display(),
            index_sha256.as_deref().unwrap_or("unrecorded")
        );
        for symbol in &symbols {
            match self.append(
                &FactInput {
                    schema: SCHEMA_TRACKING.to_string(),
                    entity: entity.clone(),
                    attribute: "defines".to_string(),
                    value: symbol.clone(),
                    generation: Some(tree_hash.to_string()),
                    provenance: symbol_provenance.clone(),
                    learned_at: generated_at.clone(),
                    content_label: label,
                },
                recorded_epoch,
            )? {
                Some(_) => counts.inserted += 1,
                None => counts.duplicates += 1,
            }
        }
        Ok(counts)
    }
}

// ---------------------------------------------------------------------------
// Tasks: ONE family, three sources (Amendments 1 + 3) — lane/agent
// task progress (hatch lane-status registry + phlow lane-status
// store), scheduled work (crons/hooks), and tracked commitments.
// Every task fact carries its source in its provenance; the store
// is the queryable index over the sources, never a third silo.
// ---------------------------------------------------------------------------

/// One task registration, the common shape every task source
/// maps into.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskInput {
    /// Task/lane/job id (the source's own identifier).
    pub id: String,
    /// Title / commission / subject (may be empty when the
    /// source carries none — recorded as absent, never invented).
    #[serde(default)]
    pub title: String,
    /// Owner agent, when the source names one.
    #[serde(default)]
    pub owner: Option<String>,
    /// The source's own state word.
    pub state: String,
    /// Normalised state: commissioned | running | blocked |
    /// done | failed | scheduled (the dedup verdict reads this).
    pub state_norm: String,
    /// Started time (ISO), when known.
    #[serde(default)]
    pub started_at: Option<String>,
    /// Closed time (ISO), when known.
    #[serde(default)]
    pub closed_at: Option<String>,
    /// Canonical record path, when the source names one.
    #[serde(default)]
    pub record_path: Option<String>,
    /// The record's seal/anchor, when known.
    #[serde(default)]
    pub record_seal: Option<String>,
    /// Branch, when applicable.
    #[serde(default)]
    pub branch: Option<String>,
    /// Commit, when applicable.
    #[serde(default)]
    pub commit: Option<String>,
    /// Schedule (scheduled-work source), when applicable.
    #[serde(default)]
    pub schedule: Option<String>,
    /// Free note (e.g. a landing's verification outcome).
    #[serde(default)]
    pub note: Option<String>,
    /// Source of record for this task — required.
    pub provenance: String,
    /// Family-specific extra attributes.
    #[serde(default)]
    pub attributes: Vec<(String, String)>,
}

/// Normalise a lane state word (either source's vocabulary) to
/// the dedup vocabulary.
pub fn normalize_task_state(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "starting" | "queued" | "commissioned" | "pending" => "commissioned",
        "running" | "waiting-broker" | "waiting" | "in_progress" | "active" => "running",
        "gated" | "blocked" | "stalled" | "waiting_input" => "blocked",
        "done" | "closed" | "complete" | "completed" => "done",
        "failed" | "abandoned" => "failed",
        "scheduled" | "enabled" => "scheduled",
        _ => "blocked",
    }
}

impl FactStore {
    /// Ingest one task: single-valued attribute facts on the
    /// entity `task:<id>` (title/owner/state/state_norm/times/
    /// record/branch/commit/schedule/note + extras). Tasks are
    /// operational metadata of the estate's own registries and
    /// are stamped sfw; visibility law still applies per fact.
    pub fn ingest_task(
        &self,
        input: &TaskInput,
        recorded_epoch: i64,
    ) -> Result<IngestCounts, String> {
        if input.id.trim().is_empty() || input.id.chars().count() > 256 {
            return Err(invalid("task id must be 1..=256 characters"));
        }
        if input.provenance.trim().is_empty() {
            return Err(invalid("task provenance must not be empty"));
        }
        let entity = format!("task:{}", input.id);
        let mut counts = IngestCounts::default();
        let mut set = |attribute: &str, value: &str| -> Result<(), String> {
            self.set_attribute(
                &FactInput {
                    schema: SCHEMA_TRACKING.to_string(),
                    entity: entity.clone(),
                    attribute: attribute.to_string(),
                    value: value.to_string(),
                    generation: None,
                    provenance: input.provenance.clone(),
                    learned_at: input.started_at.clone(),
                    content_label: ContentLabel::Sfw,
                },
                &mut counts,
                recorded_epoch,
            )
        };
        if !input.title.trim().is_empty() {
            set("title", &input.title)?;
        }
        if let Some(v) = &input.owner {
            set("owner", v)?;
        }
        set("state", &input.state)?;
        set("state_norm", &input.state_norm)?;
        if let Some(v) = &input.started_at {
            set("started_at", v)?;
        }
        if let Some(v) = &input.closed_at {
            set("closed_at", v)?;
        }
        if let Some(v) = &input.record_path {
            set("record_path", v)?;
        }
        if let Some(v) = &input.record_seal {
            set("record_seal", v)?;
        }
        if let Some(v) = &input.branch {
            set("branch", v)?;
        }
        if let Some(v) = &input.commit {
            set("commit", v)?;
        }
        if let Some(v) = &input.schedule {
            set("schedule", v)?;
        }
        if let Some(v) = &input.note {
            set("note", v)?;
        }
        set("provenance", &input.provenance)?;
        for (attribute, value) in &input.attributes {
            set(attribute, value)?;
        }
        Ok(counts)
    }

    /// Ingest a batch of tasks.
    pub fn ingest_tasks(
        &self,
        inputs: &[TaskInput],
        recorded_epoch: i64,
    ) -> Result<IngestCounts, String> {
        let mut total = IngestCounts::default();
        for input in inputs {
            let c = self.ingest_task(input, recorded_epoch)?;
            total.inserted += c.inserted;
            total.duplicates += c.duplicates;
            total.links_added += c.links_added;
        }
        Ok(total)
    }
}

fn json_str(v: &serde_json::Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

/// Read the hatch lane-status registry (one JSON per lane,
/// schema of record `~/workspace/lane-status/SCHEMA.md`) into
/// task inputs. Corrupt entries are refused by name — the
/// registry's own law is that corrupt evidence is never a
/// silent skip.
pub fn task_inputs_from_hatch_registry(dir: &Path) -> Result<Vec<TaskInput>, String> {
    let mut paths: Vec<PathBuf> = Vec::new();
    let entries = std::fs::read_dir(dir)
        .map_err(|e| invalid(&format!("read registry {}: {e}", dir.display())))?;
    for entry in entries {
        let entry = entry.map_err(|e| invalid(&format!("registry entry: {e}")))?;
        let path = entry.path();
        if path.extension().is_some_and(|x| x == "json")
            && !path
                .file_name()
                .map(|n| n.to_string_lossy().starts_with('.'))
                .unwrap_or(false)
        {
            paths.push(path);
        }
    }
    paths.sort();
    let mut out = Vec::new();
    for path in paths {
        let text = std::fs::read_to_string(&path)
            .map_err(|e| invalid(&format!("read {}: {e}", path.display())))?;
        let v: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| invalid(&format!("parse {}: {e}", path.display())))?;
        let id = json_str(&v, "lane_id")
            .ok_or_else(|| invalid(&format!("{} names no lane_id", path.display())))?;
        let state = json_str(&v, "state").unwrap_or_else(|| "unknown".to_string());
        let mut attributes = Vec::new();
        if let Some(phase) = json_str(&v, "phase") {
            attributes.push(("phase".to_string(), phase));
        }
        if let Some(seat) = json_str(&v, "seat_path") {
            attributes.push(("seat_path".to_string(), seat));
        }
        if let Some(tracker) = json_str(&v, "tracker_id") {
            attributes.push(("tracker_id".to_string(), tracker));
        }
        if let Some(beat) = json_str(&v, "last_beat") {
            attributes.push(("last_beat".to_string(), beat));
        }
        out.push(TaskInput {
            id,
            title: json_str(&v, "task").unwrap_or_default(),
            owner: None,
            state_norm: normalize_task_state(&state).to_string(),
            state,
            started_at: json_str(&v, "started_at"),
            closed_at: None,
            record_path: json_str(&v, "terminal_report"),
            record_seal: None,
            branch: None,
            commit: None,
            schedule: None,
            note: json_str(&v, "last_action"),
            provenance: format!("hatch lane-status registry {}", path.display()),
            attributes,
        });
    }
    Ok(out)
}

/// Read a phlow lane-status store (one JSON per lane; schema of
/// record in phlow's `docs/LANE_STATUS.md`: lane_id, commission,
/// phase, step, started/heartbeat unix-ms, outcome on terminal
/// phases) into task inputs. A missing store directory is an
/// empty read, not an error — the store exists in code before
/// it exists in production, and the count is the caller's to
/// report.
pub fn task_inputs_from_phlow_store(dir: &Path) -> Result<Vec<TaskInput>, String> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut paths: Vec<PathBuf> = Vec::new();
    let entries = std::fs::read_dir(dir)
        .map_err(|e| invalid(&format!("read phlow store {}: {e}", dir.display())))?;
    for entry in entries {
        let entry = entry.map_err(|e| invalid(&format!("phlow store entry: {e}")))?;
        let path = entry.path();
        if path.extension().is_some_and(|x| x == "json") {
            paths.push(path);
        }
    }
    paths.sort();
    let mut out = Vec::new();
    for path in paths {
        let text = std::fs::read_to_string(&path)
            .map_err(|e| invalid(&format!("read {}: {e}", path.display())))?;
        let v: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| invalid(&format!("parse {}: {e}", path.display())))?;
        let id = json_str(&v, "lane_id")
            .ok_or_else(|| invalid(&format!("{} names no lane_id", path.display())))?;
        let state = json_str(&v, "phase").unwrap_or_else(|| "unknown".to_string());
        let ms_iso = |key: &str| -> Option<String> {
            v.get(key)
                .and_then(|x| x.as_i64())
                .map(|ms| crate::roadmap::iso8601_utc(ms / 1000))
        };
        let mut attributes = Vec::new();
        if let Some(step) = json_str(&v, "step") {
            attributes.push(("step".to_string(), step));
        }
        if let Some(beat) = ms_iso("heartbeat") {
            attributes.push(("last_beat".to_string(), beat));
        }
        let terminal = matches!(state.as_str(), "done" | "failed");
        out.push(TaskInput {
            id,
            title: json_str(&v, "commission").unwrap_or_default(),
            owner: None,
            state_norm: normalize_task_state(&state).to_string(),
            state,
            started_at: ms_iso("started"),
            closed_at: if terminal { ms_iso("heartbeat") } else { None },
            record_path: None,
            record_seal: None,
            branch: None,
            commit: None,
            schedule: None,
            note: None,
            provenance: format!("phlow lane-status store {}", path.display()),
            attributes,
        });
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Dedup: the mechanical stop on duplicated work (Amendment 1).
// One query over tasks + artefacts + claims answers: has this
// been done, is it in flight, by whom, when, in what state, and
// where is the canonical record.
// ---------------------------------------------------------------------------

/// One dedup match.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DedupMatch {
    /// Family: `task` | `artefact` | `claim`.
    pub kind: String,
    /// The matched name / id / subject.
    pub name: String,
    /// Match strength: `strong` (token containment) or
    /// `candidate` (partial token overlap).
    pub strength: String,
    /// State of record (normalised for tasks).
    pub state: Option<String>,
    /// Owner agent, when recorded.
    pub owner: Option<String>,
    /// When it started / was recorded, when known.
    pub when: Option<String>,
    /// Canonical record path, when recorded.
    pub record_path: Option<String>,
    /// Record seal / anchor, when recorded.
    pub anchor: Option<String>,
    /// Provenance of the match's facts.
    pub provenance: String,
}

/// The dedup answer. `verdict` is computed over STRONG matches
/// only: `done` > `in_flight` > `blocked` (a failed or blocked
/// strong match) > `exists` (a strong artefact hit — the
/// skill/tool/cell for this already exists) > `possible_match`
/// (candidates only) > `no_match`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DedupAnswer {
    /// The proposed work, as asked.
    pub subject: String,
    /// The verdict (see the type docs).
    pub verdict: String,
    /// All matches, strong first.
    pub matches: Vec<DedupMatch>,
}

fn token_set(key: &str) -> HashSet<&str> {
    key.split('-').filter(|t| !t.is_empty()).collect()
}

/// Strong = token containment either direction. Candidate =
/// a real partial overlap: at least two shared tokens, or one
/// shared token when one side is a single token (a one-word
/// subject against a longer name is a lead worth surfacing).
/// A single shared token between two longer names is NOT a
/// match — the first gate run showed why: "zydeco accordion
/// restoration" candidate-matched an unrelated "file
/// restoration" task on the one word, a false positive on a
/// genuinely new subject.
fn match_strength(subject_key: &str, name_key_: &str) -> Option<&'static str> {
    let a = token_set(subject_key);
    let b = token_set(name_key_);
    if a.is_empty() || b.is_empty() {
        return None;
    }
    let overlap = a.intersection(&b).count();
    if overlap == 0 {
        return None;
    }
    if overlap == a.len() || overlap == b.len() {
        Some("strong")
    } else if overlap >= 2 || a.len() == 1 || b.len() == 1 {
        Some("candidate")
    } else {
        None
    }
}

impl FactStore {
    /// The current single-valued attribute map of any entity.
    fn entity_fields(&self, entity: &str) -> Result<HashMap<String, String>, String> {
        let rows = self.query_facts(
            &FactFilter {
                schema: None,
                entity: Some(entity.to_string()),
                attribute: None,
                generation: None,
            },
            true,
            true,
            QUERY_LIMIT_MAX,
        )?;
        let mut fields = HashMap::new();
        for row in rows {
            fields.insert(row.attribute, row.value);
        }
        Ok(fields)
    }

    fn distinct_entities(&self, prefix: &str) -> Result<Vec<String>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT DISTINCT entity FROM current_facts WHERE entity LIKE ?1 \
                 ORDER BY entity",
            )
            .map_err(|e| corrupt(&format!("entity census prepare: {e}")))?;
        let rows = stmt
            .query_map(params![format!("{prefix}%")], |row| row.get::<_, String>(0))
            .map_err(|e| corrupt(&format!("entity census query: {e}")))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| corrupt(&format!("entity census row: {e}")))?);
        }
        Ok(out)
    }

    /// The dedup verb: has this work been done / is it in
    /// flight / by whom / when / in what state / where is the
    /// record — over tasks, artefacts, and memory claims, in
    /// one call.
    pub fn dedup(&self, subject: &str, clearance_all: bool) -> Result<DedupAnswer, String> {
        if subject.trim().is_empty() || subject.chars().count() > NAME_MAX_CHARS {
            return Err(invalid(&format!(
                "subject must be 1..={NAME_MAX_CHARS} characters"
            )));
        }
        let key = name_key(subject);
        let mut matches: Vec<DedupMatch> = Vec::new();
        // Tasks: id and title both participate.
        for entity in self.distinct_entities("task:")? {
            let fields = self.entity_fields(&entity)?;
            let id = entity.trim_start_matches("task:").to_string();
            let title = fields.get("title").cloned().unwrap_or_default();
            // Best strength across id and title: an id-level
            // candidate must never shadow a title-level strong
            // match (the first gate run's System4 miss: the id
            // `fathom-system4-landing-20261215` only partially
            // overlaps the subject, the title contains it).
            let strength = [
                match_strength(&key, &name_key(&id)),
                match_strength(&key, &name_key(&title)),
            ]
            .into_iter()
            .flatten()
            .max_by_key(|s| if *s == "strong" { 1 } else { 0 });
            if let Some(strength) = strength {
                matches.push(DedupMatch {
                    kind: "task".to_string(),
                    name: if title.is_empty() { id } else { title },
                    strength: strength.to_string(),
                    state: fields.get("state_norm").cloned(),
                    owner: fields.get("owner").cloned(),
                    when: fields.get("started_at").cloned(),
                    record_path: fields.get("record_path").cloned(),
                    anchor: fields.get("record_seal").cloned(),
                    provenance: fields
                        .get("provenance")
                        .cloned()
                        .unwrap_or_else(|| "task facts".to_string()),
                });
            }
        }
        // Artefacts: the resolution machinery, plus alias hits.
        let resolved = self.resolve(subject, clearance_all)?;
        if resolved.status == "resolved" || resolved.status == "absent" {
            matches.push(DedupMatch {
                kind: "artefact".to_string(),
                name: resolved.artefact_name.clone().unwrap_or_default(),
                strength: "strong".to_string(),
                state: resolved.state.clone(),
                owner: None,
                when: None,
                record_path: resolved.canonical_path.clone(),
                anchor: resolved.anchor.clone(),
                provenance: resolved
                    .provenance
                    .clone()
                    .unwrap_or_else(|| "artefact registry".to_string()),
            });
        }
        for candidate in &resolved.candidates {
            if let Some(strength) = match_strength(&key, &name_key(&candidate.name)) {
                if strength == "candidate" {
                    matches.push(DedupMatch {
                        kind: "artefact".to_string(),
                        name: candidate.name.clone(),
                        strength: strength.to_string(),
                        state: None,
                        owner: None,
                        when: None,
                        record_path: candidate.canonical_path.clone(),
                        anchor: None,
                        provenance: "artefact registry (name overlap)".to_string(),
                    });
                }
            }
        }
        // Claims: memory-schema subjects.
        let mut stmt = self
            .conn
            .prepare(
                "SELECT DISTINCT entity FROM current_facts WHERE schema = 'memory' \
                 AND (?1 OR content_label = 'sfw') ORDER BY entity LIMIT 5000",
            )
            .map_err(|e| corrupt(&format!("dedup claims prepare: {e}")))?;
        let claim_subjects = stmt
            .query_map(params![clearance_all], |row| row.get::<_, String>(0))
            .map_err(|e| corrupt(&format!("dedup claims query: {e}")))?;
        let mut subjects = Vec::new();
        for row in claim_subjects {
            subjects.push(row.map_err(|e| corrupt(&format!("dedup claims row: {e}")))?);
        }
        for claim_subject in subjects {
            if let Some(strength) = match_strength(&key, &name_key(&claim_subject)) {
                let rows = self.query_facts(
                    &FactFilter {
                        schema: Some(SCHEMA_MEMORY.to_string()),
                        entity: Some(claim_subject.clone()),
                        attribute: None,
                        generation: None,
                    },
                    true,
                    clearance_all,
                    1,
                )?;
                matches.push(DedupMatch {
                    kind: "claim".to_string(),
                    name: claim_subject,
                    strength: strength.to_string(),
                    state: Some("recorded".to_string()),
                    owner: None,
                    when: rows.first().and_then(|r| r.learned_at.clone()),
                    record_path: None,
                    anchor: None,
                    provenance: rows
                        .first()
                        .map(|r| r.provenance.clone())
                        .unwrap_or_else(|| "memory claims".to_string()),
                });
            }
        }
        matches.sort_by(|a, b| {
            let rank = |s: &str| if s == "strong" { 0 } else { 1 };
            rank(&a.strength)
                .cmp(&rank(&b.strength))
                .then_with(|| a.name.cmp(&b.name))
        });
        matches.truncate(50);
        let strong_states: Vec<&str> = matches
            .iter()
            .filter(|m| m.strength == "strong")
            .filter_map(|m| m.state.as_deref())
            .collect();
        let strong_artefact = matches
            .iter()
            .any(|m| m.strength == "strong" && m.kind == "artefact");
        let verdict = if strong_states.contains(&"done") {
            "done"
        } else if strong_states
            .iter()
            .any(|s| *s == "running" || *s == "scheduled")
        {
            "in_flight"
        } else if strong_states
            .iter()
            .any(|s| matches!(s, &"blocked" | &"failed" | &"commissioned"))
        {
            "blocked"
        } else if strong_artefact {
            // The Amendment-2 question shape — "does a skill /
            // tool / cell for X already exist" — answered
            // plainly: it exists, here is its record.
            "exists"
        } else if matches.iter().any(|m| m.strength == "strong") || !matches.is_empty() {
            "possible_match"
        } else {
            "no_match"
        };
        Ok(DedupAnswer {
            subject: subject.to_string(),
            verdict: verdict.to_string(),
            matches,
        })
    }
}

// ---------------------------------------------------------------------------
// Family censuses (Amendments 2 + 3): skills, fleet tools, wannier
// cells, boudoir link-records — each a pure function from the
// source of record to artefact registrations in the one shape.
// ---------------------------------------------------------------------------

/// One skill from the hatch authoring extract (custom-skills +
/// bundled): the staged JSON the hatch side produces, since the
/// store lives on primo and the authoring set lives on hatch.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SkillExtract {
    /// Skill name (directory / frontmatter name).
    pub name: String,
    /// Hatch-side home path.
    pub hatch_path: Option<String>,
    /// Version the skill pins for its external artefact, when
    /// the skill declares one.
    pub pin: Option<String>,
    /// Installed version of that artefact, when known.
    pub installed: Option<String>,
}

/// Census the skills family: the hatch extract joined with the
/// primo skills home by name. Sync state (synced / hatch_only /
/// primo_only) is a computed fact of the join; a declared pin
/// that disagrees with the installed version lands as
/// `version_state = drift` — the D4 diagnosis's model-gate case
/// (skill pins v1.4, v1.6 installed) as a queryable fact, not an
/// anecdote.
pub fn census_skills(
    extract: &[SkillExtract],
    primo_home: &Path,
    provenance: &str,
) -> Result<Vec<ArtefactInput>, String> {
    let mut primo: std::collections::BTreeMap<String, PathBuf> = std::collections::BTreeMap::new();
    if primo_home.is_dir() {
        let entries = std::fs::read_dir(primo_home)
            .map_err(|e| invalid(&format!("read skills home {}: {e}", primo_home.display())))?;
        for entry in entries {
            let entry = entry.map_err(|e| invalid(&format!("skills home entry: {e}")))?;
            let path = entry.path();
            if path.is_dir() && path.join("SKILL.md").is_file() {
                let name = entry.file_name().to_string_lossy().to_string();
                primo.insert(name_key(&name), path);
            }
        }
    }
    let mut by_key: std::collections::BTreeMap<String, ArtefactInput> =
        std::collections::BTreeMap::new();
    for skill in extract {
        let key = name_key(&skill.name);
        let primo_path = primo.remove(&key);
        let mut attributes: Vec<(String, String)> = Vec::new();
        if let Some(p) = &skill.hatch_path {
            attributes.push(("home_hatch".to_string(), p.clone()));
        }
        if let Some(p) = &primo_path {
            attributes.push(("home_primo".to_string(), p.to_string_lossy().to_string()));
        }
        if let Some(pin) = &skill.pin {
            attributes.push(("pin_version".to_string(), pin.clone()));
        }
        if let Some(installed) = &skill.installed {
            attributes.push(("installed_version".to_string(), installed.clone()));
        }
        let version_state = match (&skill.pin, &skill.installed) {
            (Some(pin), Some(installed)) if pin != installed => "drift",
            (Some(_), Some(_)) => "ok",
            (Some(_), None) => "pinned_unverified",
            _ => "unpinned",
        };
        attributes.push(("version_state".to_string(), version_state.to_string()));
        by_key.insert(
            key,
            ArtefactInput {
                name: skill.name.clone(),
                aliases: Vec::new(),
                kind: "skill".to_string(),
                canonical_path: primo_path
                    .as_ref()
                    .map(|p| p.to_string_lossy().to_string())
                    .or_else(|| skill.hatch_path.clone()),
                machine: if primo_path.is_some() {
                    "primo".to_string()
                } else {
                    "hatch".to_string()
                },
                state: if primo_path.is_some() {
                    "synced".to_string()
                } else {
                    "hatch_only".to_string()
                },
                anchor: None,
                anchor_kind: None,
                provenance: provenance.to_string(),
                content_label: None,
                attributes,
            },
        );
    }
    for (key, path) in primo {
        by_key.entry(key).or_insert_with(|| ArtefactInput {
            name: path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            aliases: Vec::new(),
            kind: "skill".to_string(),
            canonical_path: Some(path.to_string_lossy().to_string()),
            machine: "primo".to_string(),
            state: "primo_only".to_string(),
            anchor: None,
            anchor_kind: None,
            provenance: provenance.to_string(),
            content_label: None,
            attributes: vec![("home_primo".to_string(), path.to_string_lossy().to_string())],
        });
    }
    Ok(by_key.into_values().collect())
}

/// SHA-256 of a file's bytes, streamed (fleet binaries are
/// large; nothing is held whole).
pub fn sha256_file(path: &Path) -> Result<String, String> {
    use sha2::Digest as _;
    let mut file =
        std::fs::File::open(path).map_err(|e| invalid(&format!("open {}: {e}", path.display())))?;
    let mut hasher = sha2::Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = std::io::Read::read(&mut file, &mut buf)
            .map_err(|e| invalid(&format!("read {}: {e}", path.display())))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    Ok(out)
}

/// Census the fleet tools family: every /opt member carrying a
/// gunsmith specs pair, with binary path + sha256 (computed at
/// census time), card state, presence in the two client configs
/// of record, and the shadow-binary condition (same name,
/// different bytes in ~/.cargo/bin or ~/.local/bin vs /opt) as
/// first-class facts — the config-tooling watch's recurring
/// finding, made queryable.
pub fn census_fleet_tools(
    opt_root: &Path,
    claude_config: &Path,
    codex_config: &Path,
    provenance: &str,
) -> Result<Vec<ArtefactInput>, String> {
    let mut claude_names: HashSet<String> = HashSet::new();
    if let Ok(text) = std::fs::read_to_string(claude_config) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(servers) = v.get("mcpServers").and_then(|s| s.as_object()) {
                claude_names = servers.keys().cloned().collect();
            }
        }
    }
    let mut codex_names: HashSet<String> = HashSet::new();
    if let Ok(text) = std::fs::read_to_string(codex_config) {
        for line in text.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("[mcp_servers.") {
                let name = rest.trim_end_matches(']').split('.').next().unwrap_or("");
                if !name.is_empty() {
                    codex_names.insert(name.to_string());
                }
            }
        }
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut out = Vec::new();
    let entries = std::fs::read_dir(opt_root)
        .map_err(|e| invalid(&format!("read /opt root {}: {e}", opt_root.display())))?;
    let mut members: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join("specs").join("server.json").is_file())
        .collect();
    members.sort();
    for member_dir in members {
        let member = member_dir
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let server_text = std::fs::read_to_string(member_dir.join("specs").join("server.json"))
            .map_err(|e| invalid(&format!("read server.json for {member}: {e}")))?;
        let server: serde_json::Value = serde_json::from_str(&server_text)
            .map_err(|e| invalid(&format!("parse server.json for {member}: {e}")))?;
        let registry_name = json_str(&server, "name");
        let short = registry_name
            .as_deref()
            .and_then(|n| n.rsplit('/').next())
            .unwrap_or(&member)
            .to_string();
        let bin_dir = member_dir.join("bin");
        let binary = {
            let named = bin_dir.join(&member);
            if named.is_file() {
                Some(named)
            } else if bin_dir.is_dir() {
                let mut files: Vec<PathBuf> = std::fs::read_dir(&bin_dir)
                    .map_err(|e| invalid(&format!("read bin dir for {member}: {e}")))?
                    .filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| p.is_file())
                    .collect();
                files.sort();
                files.into_iter().next()
            } else {
                None
            }
        };
        let mut attributes: Vec<(String, String)> = Vec::new();
        if let Some(rn) = &registry_name {
            attributes.push(("registry_name".to_string(), rn.clone()));
        }
        if let Some(version) = json_str(&server, "version") {
            attributes.push(("version".to_string(), version));
        }
        let card_present = member_dir.join("specs").join("agent-card.json").is_file();
        attributes.push((
            "card_state".to_string(),
            if card_present { "present" } else { "missing" }.to_string(),
        ));
        let in_config =
            |names: &HashSet<String>| -> bool { names.contains(&member) || names.contains(&short) };
        attributes.push((
            "config_claude".to_string(),
            if in_config(&claude_names) {
                "present"
            } else {
                "absent"
            }
            .to_string(),
        ));
        attributes.push((
            "config_codex".to_string(),
            if in_config(&codex_names) {
                "present"
            } else {
                "absent"
            }
            .to_string(),
        ));
        let (anchor, canonical_path) = match &binary {
            Some(path) => (
                Some(sha256_file(path)?),
                Some(path.to_string_lossy().to_string()),
            ),
            None => (None, None),
        };
        // Shadow binaries: the same name resting in a user bin
        // dir with different bytes than the /opt install.
        let mut shadow_state = "none".to_string();
        if let (Some(home), Some(bin_path)) = (&home, &binary) {
            let bin_name = bin_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            for (attr, dir) in [
                ("shadow_cargo_bin", home.join(".cargo").join("bin")),
                ("shadow_local_bin", home.join(".local").join("bin")),
            ] {
                let candidate = dir.join(&bin_name);
                if candidate.is_file() {
                    let same = sha256_file(&candidate).ok() == anchor;
                    attributes.push((
                        attr.to_string(),
                        if same {
                            "same_bytes"
                        } else {
                            "different_bytes"
                        }
                        .to_string(),
                    ));
                    if !same {
                        shadow_state = "different_bytes".to_string();
                    } else if shadow_state == "none" {
                        shadow_state = "same_bytes".to_string();
                    }
                }
            }
        }
        attributes.push(("shadow_state".to_string(), shadow_state));
        out.push(ArtefactInput {
            name: member.clone(),
            aliases: if short != member {
                vec![short]
            } else {
                Vec::new()
            },
            kind: "mcp_server".to_string(),
            canonical_path,
            machine: "primo".to_string(),
            state: "installed".to_string(),
            anchor,
            anchor_kind: Some("sha256".to_string()),
            provenance: provenance.to_string(),
            content_label: None,
            attributes,
        });
    }
    Ok(out)
}

/// Census the wannier catalogue of record (the specs/catalogue
/// directory): cells/templates as extension facts with their
/// enrolment state.
pub fn census_wannier(
    catalogue_dir: &Path,
    provenance: &str,
) -> Result<Vec<ArtefactInput>, String> {
    let mut out = Vec::new();
    // The catalogue of record is catalogue.yml (folded template
    // repos, 2026-11-30): a `cells:` list of path/ref/source/
    // family/freeze entries. Parsed as the flat subset it is —
    // any entry missing its path is refused by name, never
    // silently skipped.
    let catalogue_yml = catalogue_dir.join("catalogue.yml");
    if catalogue_yml.is_file() {
        let text = std::fs::read_to_string(&catalogue_yml)
            .map_err(|e| invalid(&format!("read {}: {e}", catalogue_yml.display())))?;
        let mut current: Vec<(String, String)> = Vec::new();
        let mut entries: Vec<Vec<(String, String)>> = Vec::new();
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("- path:") {
                if !current.is_empty() {
                    entries.push(std::mem::take(&mut current));
                }
                current.push(("path".to_string(), rest.trim().to_string()));
            } else if !current.is_empty() {
                if let Some((key, value)) = trimmed.split_once(':') {
                    let key = key.trim();
                    if matches!(key, "ref" | "source" | "family" | "freeze") {
                        current.push((key.to_string(), value.trim().to_string()));
                    }
                }
            }
        }
        if !current.is_empty() {
            entries.push(current);
        }
        for entry in entries {
            let get = |k: &str| {
                entry
                    .iter()
                    .find(|(key, _)| key == k)
                    .map(|(_, v)| v.clone())
            };
            let path = get("path").ok_or_else(|| {
                invalid(&format!(
                    "catalogue.yml entry without a path in {}",
                    catalogue_yml.display()
                ))
            })?;
            let name = Path::new(&path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if name.is_empty() {
                return Err(invalid(&format!(
                    "catalogue.yml entry '{path}' has no cell name"
                )));
            }
            let mut attributes = Vec::new();
            for key in ["ref", "source", "family"] {
                if let Some(value) = get(key) {
                    attributes.push((key.to_string(), value));
                }
            }
            out.push(ArtefactInput {
                name,
                aliases: Vec::new(),
                kind: "wannier_cell".to_string(),
                canonical_path: Some(catalogue_dir.join(&path).to_string_lossy().to_string()),
                machine: "primo".to_string(),
                state: "enrolled".to_string(),
                anchor: get("freeze"),
                anchor_kind: Some("freeze-sha256".to_string()),
                provenance: provenance.to_string(),
                content_label: None,
                attributes,
            });
        }
        return Ok(out);
    }
    let catalogue_json = catalogue_dir.join("catalogue.json");
    if catalogue_json.is_file() {
        let text = std::fs::read_to_string(&catalogue_json)
            .map_err(|e| invalid(&format!("read {}: {e}", catalogue_json.display())))?;
        let v: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| invalid(&format!("parse {}: {e}", catalogue_json.display())))?;
        let entries = v
            .get("entries")
            .and_then(|e| e.as_array())
            .cloned()
            .or_else(|| v.as_array().cloned())
            .unwrap_or_default();
        for entry in &entries {
            let name = json_str(entry, "name")
                .or_else(|| json_str(entry, "id"))
                .unwrap_or_default();
            if name.is_empty() {
                continue;
            }
            let mut attributes = Vec::new();
            for key in ["family", "format", "kind"] {
                if let Some(value) = json_str(entry, key) {
                    attributes.push((key.to_string(), value));
                }
            }
            out.push(ArtefactInput {
                name,
                aliases: Vec::new(),
                kind: "wannier_cell".to_string(),
                canonical_path: json_str(entry, "path").map(|p| {
                    if Path::new(&p).is_absolute() {
                        p
                    } else {
                        catalogue_dir.join(&p).to_string_lossy().to_string()
                    }
                }),
                machine: "primo".to_string(),
                state: json_str(entry, "status")
                    .or_else(|| json_str(entry, "state"))
                    .unwrap_or_else(|| "enrolled".to_string()),
                anchor: json_str(entry, "cell_sha256").or_else(|| json_str(entry, "sha256")),
                anchor_kind: Some("sha256".to_string()),
                provenance: provenance.to_string(),
                content_label: None,
                attributes,
            });
        }
        return Ok(out);
    }
    let entries = std::fs::read_dir(catalogue_dir)
        .map_err(|e| invalid(&format!("read catalogue {}: {e}", catalogue_dir.display())))?;
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir() || p.extension().is_some_and(|x| x == "json" || x == "toml"))
        .collect();
    paths.sort();
    for path in paths {
        let name = if path.is_dir() {
            path.file_name().map(|n| n.to_string_lossy().to_string())
        } else {
            path.file_stem().map(|n| n.to_string_lossy().to_string())
        }
        .unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        out.push(ArtefactInput {
            name,
            aliases: Vec::new(),
            kind: "wannier_cell".to_string(),
            canonical_path: Some(path.to_string_lossy().to_string()),
            machine: "primo".to_string(),
            state: "enrolled".to_string(),
            anchor: None,
            anchor_kind: None,
            provenance: provenance.to_string(),
            content_label: None,
            attributes: Vec::new(),
        });
    }
    Ok(out)
}

/// Census the boudoir catalogue of record: its entries as
/// extension facts. An entry that references a wannier cell is
/// a link-record (kind `boudoir_link_record`, with the target as
/// an attribute); the rest are boudoir's own entries. Boudoir's
/// source labels (`nsfw-pure` and kin) map into bloch's closed
/// label set for the fact, with the verbatim source label kept
/// as an attribute.
pub fn census_boudoir(
    catalogue_json: &Path,
    provenance: &str,
) -> Result<Vec<ArtefactInput>, String> {
    let text = std::fs::read_to_string(catalogue_json)
        .map_err(|e| invalid(&format!("read {}: {e}", catalogue_json.display())))?;
    let v: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| invalid(&format!("parse {}: {e}", catalogue_json.display())))?;
    let entries = v
        .get("entries")
        .and_then(|e| e.as_array())
        .cloned()
        .unwrap_or_default();
    let base = catalogue_json.parent().map(|p| p.to_path_buf());
    let mut out = Vec::new();
    for entry in &entries {
        let name = json_str(entry, "id")
            .or_else(|| json_str(entry, "name"))
            .unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let mut attributes = Vec::new();
        for key in ["family", "format"] {
            if let Some(value) = json_str(entry, key) {
                attributes.push((key.to_string(), value));
            }
        }
        let source_label = json_str(entry, "content_label");
        if let Some(label) = &source_label {
            attributes.push(("source_label".to_string(), label.clone()));
        }
        let link_target = ["cell", "target", "wannier_cell", "link"]
            .iter()
            .find_map(|k| json_str(entry, k));
        if let Some(target) = &link_target {
            attributes.push(("link_target".to_string(), target.clone()));
        }
        out.push(ArtefactInput {
            name,
            aliases: Vec::new(),
            kind: if link_target.is_some() {
                "boudoir_link_record".to_string()
            } else {
                "boudoir_entry".to_string()
            },
            canonical_path: json_str(entry, "path").map(|p| match &base {
                Some(b) if !Path::new(&p).is_absolute() => b.join(&p).to_string_lossy().to_string(),
                _ => p,
            }),
            machine: "primo".to_string(),
            state: json_str(entry, "status").unwrap_or_else(|| "enrolled".to_string()),
            anchor: json_str(entry, "sha256"),
            anchor_kind: Some("sha256".to_string()),
            provenance: provenance.to_string(),
            content_label: match &source_label {
                Some(l) if l.starts_with("nsfw") => Some("nsfw".to_string()),
                _ => Some("nsfw".to_string()),
            },
            attributes,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn tmp_store(name: &str) -> (PathBuf, FactStore) {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("bloch-facts-{}-{n}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = FactStore::open(&dir.join("facts.sqlite")).unwrap();
        (dir, store)
    }

    fn fact(entity: &str, attribute: &str, value: &str) -> FactInput {
        FactInput {
            schema: SCHEMA_TRACKING.to_string(),
            entity: entity.to_string(),
            attribute: attribute.to_string(),
            value: value.to_string(),
            generation: None,
            provenance: "unit test".to_string(),
            learned_at: None,
            content_label: ContentLabel::Sfw,
        }
    }

    #[test]
    fn name_key_normalises() {
        assert_eq!(
            name_key("Hypnosis Knight-Princess"),
            "hypnosis-knight-princess"
        );
        assert_eq!(
            name_key("hypnosis_knight  princess"),
            "hypnosis-knight-princess"
        );
        assert_eq!(name_key("PURE-ONYX"), "pure-onyx");
        assert_eq!(name_key("  --x--  "), "x");
    }

    #[test]
    fn append_is_idempotent_and_supersession_moves_current() {
        let (_dir, store) = tmp_store("idem");
        let a = fact("task:x", "state", "running");
        assert!(store.append(&a, 100).unwrap().is_some());
        assert!(
            store.append(&a, 101).unwrap().is_none(),
            "dedupe: no second row"
        );
        let old_seq = store.seq_of(&a).unwrap().unwrap();
        let b = fact("task:x", "state", "done");
        let new_seq = store.append(&b, 102).unwrap().unwrap();
        assert!(store.supersede(new_seq, old_seq, 102).unwrap());
        let current = store
            .query_facts(
                &FactFilter {
                    entity: Some("task:x".to_string()),
                    ..Default::default()
                },
                true,
                false,
                10,
            )
            .unwrap();
        assert_eq!(current.len(), 1);
        assert_eq!(current[0].value, "done");
        let history = store
            .query_facts(
                &FactFilter {
                    entity: Some("task:x".to_string()),
                    ..Default::default()
                },
                false,
                false,
                10,
            )
            .unwrap();
        assert_eq!(history.len(), 2);
        assert!(history.iter().any(|f| f.superseded));
    }

    #[test]
    fn resolve_distinguishes_absent_from_not_indexed() {
        let (_dir, store) = tmp_store("resolve");
        store
            .ingest_artefact(
                &ArtefactInput {
                    name: "Pure Onyx".to_string(),
                    aliases: vec!["PURE-ONYX".to_string()],
                    kind: "tracker_row".to_string(),
                    canonical_path: None,
                    machine: "primo".to_string(),
                    state: "absent".to_string(),
                    anchor: None,
                    anchor_kind: None,
                    provenance: "checked: no tracker row".to_string(),
                    content_label: None,
                    attributes: Vec::new(),
                },
                100,
            )
            .unwrap();
        let absent = store.resolve("pure onyx", false).unwrap();
        assert_eq!(absent.status, "absent");
        let missing = store.resolve("never heard of it", false).unwrap();
        assert_eq!(missing.status, "not_indexed");
    }

    #[test]
    fn dedup_verdicts() {
        let (_dir, store) = tmp_store("dedup");
        store
            .ingest_task(
                &TaskInput {
                    id: "system4-rung-landing-20261215".to_string(),
                    title: "System4 rung landing".to_string(),
                    owner: None,
                    state: "done".to_string(),
                    state_norm: "done".to_string(),
                    started_at: None,
                    closed_at: None,
                    record_path: Some("/records/system4/RECORD.md".to_string()),
                    record_seal: Some("717b7872".to_string()),
                    branch: None,
                    commit: None,
                    schedule: None,
                    note: None,
                    provenance: "unit test".to_string(),
                    attributes: Vec::new(),
                },
                100,
            )
            .unwrap();
        let hit = store.dedup("System4 rung", false).unwrap();
        assert_eq!(hit.verdict, "done");
        assert!(hit.matches.iter().any(|m| m.kind == "task"));
        let miss = store
            .dedup("underwater basket weaving calibration", false)
            .unwrap();
        assert_eq!(miss.verdict, "no_match");
        assert!(miss.matches.is_empty());
    }

    #[test]
    fn dedup_title_strong_beats_id_candidate() {
        // Regression (gate run 1, 2026-12-15): the task id only
        // partially overlapped the subject while the title
        // contained it; taking the first strength found (the
        // id's candidate) hid the strong title match and the
        // verdict came back possible_match instead of done.
        let (_dir, store) = tmp_store("dedup2");
        store
            .ingest_task(
                &TaskInput {
                    id: "fathom-system4-landing-20261215".to_string(),
                    title: "System4 rung landing (fathom)".to_string(),
                    owner: None,
                    state: "done".to_string(),
                    state_norm: "done".to_string(),
                    started_at: None,
                    closed_at: None,
                    record_path: Some("/records/system4/RECORD.md".to_string()),
                    record_seal: None,
                    branch: None,
                    commit: Some("cdb9aa7".to_string()),
                    schedule: None,
                    note: None,
                    provenance: "unit test".to_string(),
                    attributes: Vec::new(),
                },
                100,
            )
            .unwrap();
        let hit = store.dedup("System4 rung landing", false).unwrap();
        assert_eq!(hit.verdict, "done");
        assert!(hit
            .matches
            .iter()
            .any(|m| m.strength == "strong" && m.kind == "task"));
    }

    #[test]
    fn dedup_single_token_overlap_is_not_a_match() {
        // Regression (gate run 1, 2026-12-15): one shared token
        // between two longer names produced a candidate — a
        // false positive on a genuinely new subject.
        assert_eq!(
            match_strength("zydeco-accordion-restoration", "diver-wip-file-restoration"),
            None
        );
        assert_eq!(
            match_strength("system4-rung-landing", "system4-rung-landing-fathom"),
            Some("strong")
        );
        assert_eq!(
            match_strength("boudoir", "boudoir-catalogue-build"),
            Some("strong"),
            "a one-token subject fully contained in a name is strong"
        );
        assert_eq!(
            match_strength("boudoir-catalogue-build", "boudoir-catalogue-templates"),
            Some("candidate"),
            "two shared tokens short of containment is a candidate"
        );
        assert_eq!(
            match_strength("boudoir-catalogue", "boudoir-templates-build"),
            None,
            "one shared token between two longer names is not a match"
        );
    }

    #[test]
    fn fts_round_trip() {
        let (_dir, store) = tmp_store("fts");
        store
            .index_text("lane_record", "/r/a.md", "the quick brown fox")
            .unwrap();
        let hits = store.search_text("quick fox", 10).unwrap();
        assert_eq!(
            hits,
            vec![("lane_record".to_string(), "/r/a.md".to_string())]
        );
    }

    #[test]
    fn generation_diff_arithmetic() {
        let (_dir, store) = tmp_store("diff");
        for (gen, syms) in [
            ("g1", vec!["a", "b", "c"]),
            ("g2", vec!["b", "c", "d", "e"]),
        ] {
            for sym in syms {
                let mut f = fact("repo:o/r", "defines", sym);
                f.generation = Some(gen.to_string());
                store.append(&f, 100).unwrap();
            }
        }
        let diff = store.diff_generations("repo:o/r", "g1", "g2").unwrap();
        assert_eq!(diff.total_from, 3);
        assert_eq!(diff.total_to, 4);
        assert_eq!(diff.only_from, 1);
        assert_eq!(diff.only_to, 2);
        assert_eq!(diff.both, 2);
        assert_eq!(diff.only_from + diff.both, diff.total_from);
        assert_eq!(diff.only_to + diff.both, diff.total_to);
    }
}

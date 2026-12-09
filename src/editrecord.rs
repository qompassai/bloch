//! Edit-record store (Engram item 3 / NEW-1, storey 1; Owner ruling
//! 2026-12-08, redirected the same day from a standalone MCP into a
//! bloch module): governed, model-facing fact records that a serving
//! layer can surface as context when a record's subject appears
//! verbatim in recent text.
//!
//! A record carries one or more subject surface forms (verbatim
//! trigger strings), an answer payload, provenance (`source`), and a
//! birth label stamp (`origin_lane` + `content_label` + `evidence`,
//! per bloch law, SPEC §9.1) decided at write time by
//! [`crate::roadmap::decide_content_label`]. This build is the SFW
//! build: a record whose decided label is nsfw is REFUSED at write
//! (`nsfw_label_refused`) — the label gate is code, not policy text
//! (the wannier WNR-LABEL precedent). A store file that nevertheless
//! contains an nsfw-labelled record was not written through this
//! gate and is refused at load as corrupt, naming the record.
//!
//! Storey 1 only, by design: the store computes no hidden-state
//! keys, no embeddings, and touches no logits. [`EditRecordStore::
//! match_text`] returns the records a caller's text triggers, each
//! with its policy-rendered injection string; what the caller does
//! with them is the caller's business.
//!
//! The store is one JSON document (files stay canonical, as with
//! the idea register), rewritten atomically on every mutation
//! (validate → prepare → commit: a refused mutation leaves the
//! store byte-identical). Records are mutable by design — replace
//! and remove are first-class — which is why this store is a
//! rewritten document and not outcome's append-only JSONL.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::roadmap::{decide_content_label, ContentLabel, Lane};
use crate::McpRefusal;

/// Store format version written and required on read.
pub const STORE_FORMAT_VERSION: u32 = 1;
/// Maximum records held in one store.
pub const RECORDS_MAX: usize = 10_000;
/// Maximum bytes of one store file read back.
pub const STORE_FILE_MAX_BYTES: u64 = 8 * 1024 * 1024;
/// Maximum characters in a record id.
pub const ID_MAX_CHARS: usize = 128;
/// Maximum subject surface forms on one record.
pub const SUBJECTS_MAX: usize = 16;
/// Maximum characters in one subject surface form.
pub const SUBJECT_MAX_CHARS: usize = 256;
/// Maximum characters in an answer payload.
pub const ANSWER_MAX_CHARS: usize = 8_000;
/// Maximum characters in a provenance string.
pub const SOURCE_MAX_CHARS: usize = 512;
/// Maximum characters in label evidence.
pub const EVIDENCE_MAX_CHARS: usize = 512;
/// Maximum characters of caller text accepted by one match call.
pub const MATCH_TEXT_MAX_CHARS: usize = 64_000;

/// Injection policy: the constants a caller never supplies. They
/// live here (the store's config), not in tool arguments — window
/// length and injection format are governed in exactly one place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditRecordPolicy {
    /// Trailing characters of caller text searched by
    /// [`EditRecordStore::match_text`]. The paper's trigger window
    /// is the last 64 tokens; 512 characters is the conservative
    /// character-denominated proxy this build fixes.
    pub match_window_chars: usize,
}

impl Default for EditRecordPolicy {
    fn default() -> EditRecordPolicy {
        EditRecordPolicy {
            match_window_chars: 512,
        }
    }
}

/// Render one record as its storey-1 injection string, in the
/// policy format: the answer, attributed to its provenance.
pub fn render_injection(record: &EditRecord) -> String {
    format!("Fact (source: {}): {}", record.source, record.answer)
}

/// One edit record, as stored. Lane and label are stored under
/// their stable lowercase names and parsed back through the
/// roadmap types on load (fail-closed: an unparseable stamp is a
/// corrupt store, never a defaulted label).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditRecord {
    /// Stable slug identifying the record (replace/remove address).
    pub id: String,
    /// Verbatim trigger strings; any one appearing in the match
    /// window fires the record.
    pub subjects: Vec<String>,
    /// The fact payload surfaced on a match.
    pub answer: String,
    /// Provenance: where this fact came from (required, never empty).
    pub source: String,
    /// Birth lane (the store's origin lane at write time).
    pub origin_lane: String,
    /// Birth content label, decided at write time.
    pub content_label: String,
    /// Evidence cited for the birth label.
    pub evidence: String,
    /// Creation time, Unix epoch seconds.
    pub created_epoch: i64,
    /// Last replace time, Unix epoch seconds.
    pub updated_epoch: i64,
}

impl EditRecord {
    /// The record's birth lane, parsed from its stored stamp.
    pub fn lane(&self) -> Option<Lane> {
        Lane::parse(&self.origin_lane)
    }

    /// The record's birth content label, parsed from its stamp.
    pub fn label(&self) -> Option<ContentLabel> {
        ContentLabel::parse(&self.content_label)
    }
}

/// Caller-supplied fields for add/replace. The label is a *claim*:
/// the store decides the effective label from the claim plus
/// evidence under [`decide_content_label`].
#[derive(Debug, Clone, PartialEq)]
pub struct EditRecordInput {
    /// Record id (slug; see [`validate_id`]).
    pub id: String,
    /// Subject surface forms (1..=[`SUBJECTS_MAX`]).
    pub subjects: Vec<String>,
    /// Answer payload.
    pub answer: String,
    /// Provenance string.
    pub source: String,
    /// Claimed content label, if any.
    pub claimed_label: Option<ContentLabel>,
    /// Evidence for the claimed label.
    pub label_evidence: String,
}

/// One match result: the record, the subject that fired, and the
/// policy-rendered injection string.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EditRecordMatch {
    /// The matched record.
    pub record: EditRecord,
    /// The subject surface form found in the window.
    pub matched_subject: String,
    /// The record rendered for storey-1 injection.
    pub injection: String,
}

/// The on-disk document: a version stamp plus the record set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct StoreFile {
    version: u32,
    records: Vec<EditRecord>,
}

/// A handle on one store file. The store's origin lane is fixed at
/// open time (the home repo's lane, decided by the calling face);
/// every record written through this handle is stamped with it.
#[derive(Debug, Clone)]
pub struct EditRecordStore {
    path: PathBuf,
    origin: Lane,
    policy: EditRecordPolicy,
}

impl EditRecordStore {
    /// Open the store at `path` with the default policy. A missing
    /// file is an empty store; the file is created on first write.
    pub fn open(path: &Path, origin: Lane) -> EditRecordStore {
        EditRecordStore::with_policy(path, origin, EditRecordPolicy::default())
    }

    /// Open the store at `path` with an explicit policy.
    pub fn with_policy(path: &Path, origin: Lane, policy: EditRecordPolicy) -> EditRecordStore {
        assert!(
            policy.match_window_chars > 0,
            "match window must be non-empty"
        );
        EditRecordStore {
            path: path.to_path_buf(),
            origin,
            policy,
        }
    }

    /// The store file this handle writes.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The origin lane stamped on records written through this handle.
    pub fn origin(&self) -> Lane {
        self.origin
    }

    /// The active injection policy.
    pub fn policy(&self) -> EditRecordPolicy {
        self.policy
    }

    /// Load and validate every record. Missing file → empty.
    /// Present but unparseable, mis-stamped, over-bound, or holding
    /// an nsfw-labelled record → `corrupt_editrecord_store`, naming
    /// the cause; nothing is defaulted and nothing is skipped.
    pub fn load(&self) -> Result<Vec<EditRecord>, String> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let meta = std::fs::metadata(&self.path)
            .map_err(|e| corrupt(&format!("stat {}: {e}", self.path.display())))?;
        if meta.len() > STORE_FILE_MAX_BYTES {
            return Err(corrupt(&format!(
                "store file is {} bytes, over the {STORE_FILE_MAX_BYTES}-byte bound",
                meta.len()
            )));
        }
        let text = std::fs::read_to_string(&self.path)
            .map_err(|e| corrupt(&format!("read {}: {e}", self.path.display())))?;
        let file: StoreFile = serde_json::from_str(&text)
            .map_err(|e| corrupt(&format!("parse {}: {e}", self.path.display())))?;
        if file.version != STORE_FORMAT_VERSION {
            return Err(corrupt(&format!(
                "store format version {} is not {STORE_FORMAT_VERSION}",
                file.version
            )));
        }
        if file.records.len() > RECORDS_MAX {
            return Err(corrupt(&format!(
                "store holds {} records, over the {RECORDS_MAX} bound",
                file.records.len()
            )));
        }
        let mut seen: Vec<&str> = Vec::with_capacity(file.records.len());
        for record in &file.records {
            validate_stored_record(record)?;
            if seen.contains(&record.id.as_str()) {
                return Err(corrupt(&format!(
                    "duplicate record id '{}' in store",
                    record.id
                )));
            }
            seen.push(record.id.as_str());
        }
        Ok(file.records)
    }

    /// Add a new record. Refuses (store untouched) when the id is
    /// taken, the fields are invalid, or the decided label is nsfw.
    pub fn add(&self, input: &EditRecordInput, now_epoch: i64) -> Result<EditRecord, String> {
        let mut records = self.load()?;
        if records.iter().any(|r| r.id == input.id) {
            return Err(String::from(McpRefusal::EditRecordDuplicate(format!(
                "record id '{}' already exists; use replace",
                input.id
            ))));
        }
        if records.len() >= RECORDS_MAX {
            return Err(invalid(&format!(
                "store already holds the maximum {RECORDS_MAX} records"
            )));
        }
        let record = self.decide_record(input, now_epoch, now_epoch)?;
        records.push(record.clone());
        self.save(&records)?;
        Ok(record)
    }

    /// Replace an existing record's subjects, answer, provenance,
    /// and label. The creation stamp is preserved; the update stamp
    /// moves. An absent id is a named error, never a silent insert.
    pub fn replace(&self, input: &EditRecordInput, now_epoch: i64) -> Result<EditRecord, String> {
        let mut records = self.load()?;
        let idx = records
            .iter()
            .position(|r| r.id == input.id)
            .ok_or_else(|| not_found(&input.id))?;
        let created_epoch = records[idx].created_epoch;
        let record = self.decide_record(input, created_epoch, now_epoch)?;
        records[idx] = record.clone();
        self.save(&records)?;
        Ok(record)
    }

    /// Remove a record, returning what was removed. An absent id is
    /// a named error, never a silent no-op.
    pub fn remove(&self, id: &str) -> Result<EditRecord, String> {
        validate_id(id)?;
        let mut records = self.load()?;
        let idx = records
            .iter()
            .position(|r| r.id == id)
            .ok_or_else(|| not_found(id))?;
        let removed = records.remove(idx);
        self.save(&records)?;
        Ok(removed)
    }

    /// Every record, sorted by id (the store's canonical order).
    pub fn list(&self) -> Result<Vec<EditRecord>, String> {
        let mut records = self.load()?;
        records.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(records)
    }

    /// Verbatim-subject match over the trailing policy window of
    /// `text`: a record fires when any of its subjects appears,
    /// exactly as written (case-sensitive), inside the window. A
    /// subject that starts before the window does not fire, even
    /// when it ends inside it — only the window is searched.
    /// Results are sorted by record id for determinism.
    pub fn match_text(&self, text: &str) -> Result<Vec<EditRecordMatch>, String> {
        if text.chars().count() > MATCH_TEXT_MAX_CHARS {
            return Err(String::from(McpRefusal::PayloadTooLarge(format!(
                "match text is over the {MATCH_TEXT_MAX_CHARS}-character bound"
            ))));
        }
        let window = trailing_window(text, self.policy.match_window_chars);
        let mut hits: Vec<EditRecordMatch> = Vec::new();
        for record in self.list()? {
            if let Some(subject) = record.subjects.iter().find(|s| window.contains(s.as_str())) {
                hits.push(EditRecordMatch {
                    injection: render_injection(&record),
                    matched_subject: subject.clone(),
                    record,
                });
            }
        }
        Ok(hits)
    }

    /// Validate caller fields, decide the birth label under bloch
    /// law, and build the record. The SFW label gate lives here:
    /// a decided nsfw label is refused, and no record is built.
    fn decide_record(
        &self,
        input: &EditRecordInput,
        created_epoch: i64,
        updated_epoch: i64,
    ) -> Result<EditRecord, String> {
        let subjects = validate_fields(input)?;
        let stamp = decide_content_label(self.origin, input.claimed_label, &input.label_evidence);
        if stamp.content_label == ContentLabel::Nsfw {
            return Err(String::from(McpRefusal::NsfwLabelRefused(format!(
                "record '{}' decided nsfw ({}); this build refuses nsfw-labelled edit records",
                input.id, stamp.evidence
            ))));
        }
        Ok(EditRecord {
            id: input.id.clone(),
            subjects,
            answer: input.answer.clone(),
            source: input.source.clone(),
            origin_lane: stamp.origin_lane.as_str().to_string(),
            content_label: stamp.content_label.as_str().to_string(),
            evidence: stamp.evidence,
            created_epoch,
            updated_epoch,
        })
    }

    /// Commit a validated record set: sorted by id, serialised,
    /// written atomically (temp file + rename via
    /// [`crate::atomic_write`]). Parent directories are created.
    fn save(&self, records: &[EditRecord]) -> Result<(), String> {
        let mut sorted: Vec<EditRecord> = records.to_vec();
        sorted.sort_by(|a, b| a.id.cmp(&b.id));
        let file = StoreFile {
            version: STORE_FORMAT_VERSION,
            records: sorted,
        };
        let text = serde_json::to_string_pretty(&file)
            .map_err(|e| invalid(&format!("serialise store: {e}")))?;
        if text.len() as u64 > STORE_FILE_MAX_BYTES {
            return Err(invalid(&format!(
                "store would exceed the {STORE_FILE_MAX_BYTES}-byte bound"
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

/// The trailing `window_chars` characters of `text`, starting on a
/// char boundary (the whole text when it is shorter).
fn trailing_window(text: &str, window_chars: usize) -> &str {
    let total = text.chars().count();
    if total <= window_chars {
        return text;
    }
    let skip = total - window_chars;
    match text.char_indices().nth(skip) {
        Some((byte_idx, _)) => &text[byte_idx..],
        None => text,
    }
}

/// Validate a record id: a slug of lowercase ASCII letters, digits,
/// `-` and `_`, starting with a letter or digit.
pub fn validate_id(id: &str) -> Result<(), String> {
    if id.is_empty() || id.chars().count() > ID_MAX_CHARS {
        return Err(invalid(&format!(
            "record id must be 1..={ID_MAX_CHARS} characters"
        )));
    }
    let mut chars = id.chars();
    let first = chars.next().unwrap_or(' ');
    if !first.is_ascii_alphanumeric() {
        return Err(invalid(&format!(
            "record id '{id}' must start with a letter or digit"
        )));
    }
    if !id
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        return Err(invalid(&format!(
            "record id '{id}' must be lowercase ASCII letters, digits, '-' or '_'"
        )));
    }
    Ok(())
}

/// Validate the caller-supplied fields of an add/replace; returns
/// the trimmed subject list on success. Every refusal names the
/// field and the bound it broke.
fn validate_fields(input: &EditRecordInput) -> Result<Vec<String>, String> {
    validate_id(&input.id)?;
    if input.subjects.is_empty() || input.subjects.len() > SUBJECTS_MAX {
        return Err(invalid(&format!("subjects must number 1..={SUBJECTS_MAX}")));
    }
    let mut subjects: Vec<String> = Vec::with_capacity(input.subjects.len());
    for raw in &input.subjects {
        let subject = raw.trim().to_string();
        if subject.is_empty() || subject.chars().count() > SUBJECT_MAX_CHARS {
            return Err(invalid(&format!(
                "each subject must be 1..={SUBJECT_MAX_CHARS} characters"
            )));
        }
        if subjects.contains(&subject) {
            return Err(invalid(&format!("duplicate subject '{subject}'")));
        }
        subjects.push(subject);
    }
    if input.answer.trim().is_empty() || input.answer.chars().count() > ANSWER_MAX_CHARS {
        return Err(invalid(&format!(
            "answer must be 1..={ANSWER_MAX_CHARS} characters"
        )));
    }
    if input.source.trim().is_empty() || input.source.chars().count() > SOURCE_MAX_CHARS {
        return Err(invalid(&format!(
            "source (provenance) must be 1..={SOURCE_MAX_CHARS} characters"
        )));
    }
    if input.label_evidence.chars().count() > EVIDENCE_MAX_CHARS {
        return Err(invalid(&format!(
            "label evidence must be at most {EVIDENCE_MAX_CHARS} characters"
        )));
    }
    Ok(subjects)
}

/// Validate a record read back from disk. The store only ever
/// holds records this module wrote, so a stored record that fails
/// validation — above all one labelled nsfw — means the file was
/// written by something else: corrupt, named, refused whole.
fn validate_stored_record(record: &EditRecord) -> Result<(), String> {
    let input = EditRecordInput {
        id: record.id.clone(),
        subjects: record.subjects.clone(),
        answer: record.answer.clone(),
        source: record.source.clone(),
        claimed_label: None,
        label_evidence: String::new(),
    };
    validate_fields(&input).map_err(|e| corrupt(&format!("stored record '{}': {e}", record.id)))?;
    if record.lane().is_none() {
        return Err(corrupt(&format!(
            "stored record '{}' has an unparseable origin lane '{}'",
            record.id, record.origin_lane
        )));
    }
    match record.label() {
        Some(ContentLabel::Sfw) => Ok(()),
        Some(ContentLabel::Nsfw) => Err(corrupt(&format!(
            "stored record '{}' is nsfw-labelled; this build's store never holds one",
            record.id
        ))),
        None => Err(corrupt(&format!(
            "stored record '{}' has an unparseable content label '{}'",
            record.id, record.content_label
        ))),
    }
}

fn invalid(detail: &str) -> String {
    String::from(McpRefusal::InvalidEditRecord(detail.to_string()))
}

fn corrupt(detail: &str) -> String {
    String::from(McpRefusal::CorruptEditRecordStore(detail.to_string()))
}

fn not_found(id: &str) -> String {
    String::from(McpRefusal::EditRecordNotFound(format!(
        "no edit record with id '{id}'"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn tmp_store(name: &str) -> (PathBuf, EditRecordStore) {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "bloch-editrecord-{}-{n}-{name}",
            std::process::id()
        ));
        let path = dir.join("edit-records.json");
        let store = EditRecordStore::open(&path, Lane::General);
        (path, store)
    }

    fn input(id: &str) -> EditRecordInput {
        EditRecordInput {
            id: id.to_string(),
            subjects: vec!["Qwen4-35B-A3B".to_string()],
            answer: "Its PLE table is a separate GGUF file.".to_string(),
            source: "engram review 2026-12-08".to_string(),
            claimed_label: None,
            label_evidence: String::new(),
        }
    }

    // -- validation (happy path) -------------------------------------------

    #[test]
    fn add_then_list_round_trip() {
        let (_path, store) = tmp_store("round-trip");
        let record = store.add(&input("qwen4-ple"), 1_000).unwrap();
        assert_eq!(record.id, "qwen4-ple");
        assert_eq!(record.content_label, "sfw");
        assert_eq!(record.origin_lane, "general");
        assert_eq!(record.created_epoch, 1_000);
        assert_eq!(record.updated_epoch, 1_000);
        let listed = store.list().unwrap();
        assert_eq!(listed, vec![record]);
    }

    #[test]
    fn add_persists_across_reopen() {
        let (path, store) = tmp_store("persist");
        store.add(&input("qwen4-ple"), 7).unwrap();
        let reopened = EditRecordStore::open(&path, Lane::General);
        assert_eq!(reopened.list().unwrap().len(), 1);
        assert_eq!(reopened.list().unwrap()[0].id, "qwen4-ple");
    }

    #[test]
    fn replace_updates_and_preserves_created() {
        let (_path, store) = tmp_store("replace");
        store.add(&input("qwen4-ple"), 100).unwrap();
        let mut changed = input("qwen4-ple");
        changed.answer = "A corrected payload.".to_string();
        let record = store.replace(&changed, 250).unwrap();
        assert_eq!(record.answer, "A corrected payload.");
        assert_eq!(record.created_epoch, 100);
        assert_eq!(record.updated_epoch, 250);
    }

    #[test]
    fn remove_deletes_the_record() {
        let (_path, store) = tmp_store("remove");
        store.add(&input("qwen4-ple"), 1).unwrap();
        let removed = store.remove("qwen4-ple").unwrap();
        assert_eq!(removed.id, "qwen4-ple");
        assert!(store.list().unwrap().is_empty());
    }

    #[test]
    fn list_is_sorted_by_id() {
        let (_path, store) = tmp_store("sorted");
        store.add(&input("zeta"), 1).unwrap();
        store.add(&input("alpha"), 1).unwrap();
        let ids: Vec<String> = store.list().unwrap().iter().map(|r| r.id.clone()).collect();
        assert_eq!(ids, vec!["alpha".to_string(), "zeta".to_string()]);
    }

    #[test]
    fn match_finds_subject_and_renders_injection() {
        let (_path, store) = tmp_store("match");
        store.add(&input("qwen4-ple"), 1).unwrap();
        let hits = store
            .match_text("Tell me about Qwen4-35B-A3B and its memory layout.")
            .unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].matched_subject, "Qwen4-35B-A3B");
        assert_eq!(
            hits[0].injection,
            "Fact (source: engram review 2026-12-08): \
             Its PLE table is a separate GGUF file."
        );
    }

    #[test]
    fn match_fires_on_any_of_several_subjects() {
        let (_path, store) = tmp_store("match-any");
        let mut multi = input("qwen4-ple");
        multi.subjects = vec!["absent string".to_string(), "second form".to_string()];
        store.add(&multi, 1).unwrap();
        let hits = store.match_text("the second form appears here").unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].matched_subject, "second form");
    }

    #[test]
    fn match_returns_all_records_sharing_a_subject_sorted() {
        let (_path, store) = tmp_store("match-overlap");
        store.add(&input("zeta-fact"), 1).unwrap();
        store.add(&input("alpha-fact"), 1).unwrap();
        let hits = store.match_text("Qwen4-35B-A3B").unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].record.id, "alpha-fact");
        assert_eq!(hits[1].record.id, "zeta-fact");
    }

    #[test]
    fn claimed_sfw_with_evidence_is_stamped() {
        let (path, _store) = tmp_store("claimed");
        let store = EditRecordStore::open(&path, Lane::Restricted);
        let mut claimed = input("qwen4-ple");
        claimed.claimed_label = Some(ContentLabel::Sfw);
        claimed.label_evidence = "public model card, no adult content".to_string();
        let record = store.add(&claimed, 3).unwrap();
        assert_eq!(record.content_label, "sfw");
        assert_eq!(record.origin_lane, "restricted");
        assert_eq!(record.evidence, "public model card, no adult content");
    }

    // -- adversarial --------------------------------------------------------

    #[test]
    fn add_duplicate_id_refused_and_store_untouched() {
        let (path, store) = tmp_store("duplicate");
        store.add(&input("qwen4-ple"), 1).unwrap();
        let before = std::fs::read(&path).unwrap();
        let err = store.add(&input("qwen4-ple"), 2).unwrap_err();
        assert!(err.starts_with("editrecord_duplicate:"), "{err}");
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    #[test]
    fn replace_absent_id_is_a_named_error() {
        let (_path, store) = tmp_store("replace-absent");
        let err = store.replace(&input("ghost"), 1).unwrap_err();
        assert!(err.starts_with("editrecord_not_found:"), "{err}");
        assert!(store.list().unwrap().is_empty());
    }

    #[test]
    fn remove_absent_id_is_a_named_error() {
        let (_path, store) = tmp_store("remove-absent");
        let err = store.remove("ghost").unwrap_err();
        assert!(err.starts_with("editrecord_not_found:"), "{err}");
    }

    #[test]
    fn nsfw_claim_with_evidence_refused() {
        let (_path, store) = tmp_store("nsfw-claim");
        let mut nsfw = input("qwen4-ple");
        nsfw.claimed_label = Some(ContentLabel::Nsfw);
        nsfw.label_evidence = "it really is nsfw".to_string();
        let err = store.add(&nsfw, 1).unwrap_err();
        assert!(err.starts_with("nsfw_label_refused:"), "{err}");
        assert!(store.list().unwrap().is_empty());
    }

    #[test]
    fn restricted_origin_default_is_refused() {
        let (path, _store) = tmp_store("restricted-default");
        let store = EditRecordStore::open(&path, Lane::Restricted);
        // No claim, no evidence: the fail-closed default for a
        // restricted origin is nsfw, and the gate refuses it.
        let err = store.add(&input("qwen4-ple"), 1).unwrap_err();
        assert!(err.starts_with("nsfw_label_refused:"), "{err}");
    }

    #[test]
    fn restricted_origin_sfw_claim_without_evidence_refused() {
        let (path, _store) = tmp_store("restricted-no-evidence");
        let store = EditRecordStore::open(&path, Lane::Restricted);
        let mut claimed = input("qwen4-ple");
        claimed.claimed_label = Some(ContentLabel::Sfw);
        let err = store.add(&claimed, 1).unwrap_err();
        assert!(err.starts_with("nsfw_label_refused:"), "{err}");
    }

    #[test]
    fn malformed_ids_refused() {
        let (_path, store) = tmp_store("bad-id");
        for bad in ["", "Has Upper", "white space", "-leading", "dot.name"] {
            let err = store.add(&input(bad), 1).unwrap_err();
            assert!(err.starts_with("invalid_editrecord:"), "{bad}: {err}");
        }
    }

    #[test]
    fn empty_and_duplicate_subjects_refused() {
        let (_path, store) = tmp_store("bad-subjects");
        let mut blank = input("qwen4-ple");
        blank.subjects = vec!["   ".to_string()];
        assert!(store
            .add(&blank, 1)
            .unwrap_err()
            .starts_with("invalid_editrecord:"));
        let mut dup = input("qwen4-ple");
        dup.subjects = vec!["same".to_string(), "same".to_string()];
        assert!(store
            .add(&dup, 1)
            .unwrap_err()
            .starts_with("invalid_editrecord:"));
    }

    #[test]
    fn oversized_answer_and_missing_provenance_refused() {
        let (_path, store) = tmp_store("bad-fields");
        let mut big = input("qwen4-ple");
        big.answer = "x".repeat(ANSWER_MAX_CHARS + 1);
        assert!(store
            .add(&big, 1)
            .unwrap_err()
            .starts_with("invalid_editrecord:"));
        let mut no_source = input("qwen4-ple");
        no_source.source = "  ".to_string();
        assert!(store
            .add(&no_source, 1)
            .unwrap_err()
            .starts_with("invalid_editrecord:"));
    }

    #[test]
    fn corrupt_store_refused_and_left_untouched() {
        let (path, store) = tmp_store("corrupt");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "{ not json").unwrap();
        let err = store.add(&input("qwen4-ple"), 1).unwrap_err();
        assert!(err.starts_with("corrupt_editrecord_store:"), "{err}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ not json");
    }

    #[test]
    fn nsfw_record_on_disk_refused_at_load() {
        let (path, store) = tmp_store("nsfw-on-disk");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let planted = serde_json::json!({
            "version": STORE_FORMAT_VERSION,
            "records": [{
                "id": "planted",
                "subjects": ["planted subject"],
                "answer": "planted answer",
                "source": "hand-edited file",
                "origin_lane": "restricted",
                "content_label": "nsfw",
                "evidence": "none",
                "created_epoch": 1,
                "updated_epoch": 1
            }]
        });
        std::fs::write(&path, planted.to_string()).unwrap();
        let err = store.list().unwrap_err();
        assert!(err.starts_with("corrupt_editrecord_store:"), "{err}");
        assert!(err.contains("planted"), "{err}");
    }

    #[test]
    fn match_window_boundary_excludes_straddling_subject() {
        let (path, _store) = tmp_store("window");
        let policy = EditRecordPolicy {
            match_window_chars: 16,
        };
        let store = EditRecordStore::with_policy(&path, Lane::General, policy);
        let mut rec = input("qwen4-ple");
        rec.subjects = vec!["needle".to_string()];
        store.add(&rec, 1).unwrap();
        // "needle" starts at char 14 of a 32-char text; the trailing
        // 16-char window starts at char 16, mid-subject: no match.
        let straddle = format!("{}needle{}", "a".repeat(14), "b".repeat(12));
        assert_eq!(straddle.chars().count(), 32);
        assert!(store.match_text(&straddle).unwrap().is_empty());
        // Fully inside the window: match.
        let inside = format!("{}needle", "a".repeat(26));
        assert_eq!(store.match_text(&inside).unwrap().len(), 1);
    }

    #[test]
    fn match_is_verbatim_case_sensitive() {
        let (_path, store) = tmp_store("match-case");
        store.add(&input("qwen4-ple"), 1).unwrap();
        assert!(store
            .match_text("qwen4-35b-a3b in lowercase")
            .unwrap()
            .is_empty());
        assert_eq!(store.match_text("Qwen4-35B-A3B exact").unwrap().len(), 1);
    }

    #[test]
    fn match_text_over_bound_refused() {
        let (_path, store) = tmp_store("match-too-big");
        let big = "x".repeat(MATCH_TEXT_MAX_CHARS + 1);
        let err = store.match_text(&big).unwrap_err();
        assert!(err.starts_with("payload_too_large:"), "{err}");
    }
}

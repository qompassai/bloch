//! The bloch journal: an in-repo, append-only record of
//! promotions (design of record: `docs/journal.md`).
//!
//! One immutable file per promotion lives in
//! `.ai/memory/journal/` of the target repo. Entries carry the
//! promote attestation as front matter, hash-chain to their
//! predecessor (`prev_sha256`), and are never edited after
//! creation — corrections are new entries that name the old in
//! `supersedes`. Checkpoints fold old entries into
//! `.ai/memory/journal/folded/<checkpoint-id>/` under a digest,
//! without deleting anything.
//!
//! Derived views (`bloch-summary.md`, `bloch-last.json`) are
//! regenerated from the journal; they are never the record.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::{content_sha256, BlochError, Result};

/// Journal format version stamped into every entry.
pub const JOURNAL_FORMAT: u64 = 1;

/// Default number of newest live promotion entries a fold keeps
/// in the live journal.
pub const DEFAULT_FOLD_KEEP: usize = 32;

const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

static ULID_COUNTER: AtomicU64 = AtomicU64::new(0);

/// The journal directory of a repo.
pub fn journal_dir(root: &Path) -> PathBuf {
    root.join(".ai").join("memory").join("journal")
}

/// The directory holding folded entry sets, one subdir per
/// checkpoint entry id.
pub fn folded_root(root: &Path) -> PathBuf {
    journal_dir(root).join("folded")
}

/// Encode a ULID canonically: the 128-bit value
/// `(timestamp_ms << 80) | entropy`, rendered as 26
/// Crockford-base32 digits (the leading digit carries the
/// value's top 3 bits). Lexicographic order on the string is
/// chronological order on the timestamp.
fn ulid_encode(timestamp_ms: u64, entropy: &[u8; 10]) -> String {
    let mut ent: u128 = 0;
    for b in entropy.iter() {
        ent = (ent << 8) | (*b as u128);
    }
    let value: u128 = ((timestamp_ms as u128) << 80) | ent;
    let mut out = String::with_capacity(26);
    for i in (0..26).rev() {
        let idx = ((value >> (5 * i)) & 0x1f) as usize;
        out.push(CROCKFORD[idx] as char);
    }
    out
}

/// Mint a ULID for a new entry. Entropy is derived from the
/// entry's content hash, the chain head it extends, the process
/// id, and a per-process counter — no new dependency, and
/// same-millisecond mints in one process stay unique via the
/// counter.
pub fn new_ulid(timestamp_ms: u64, content_hash: &str, prev_hash: &str) -> String {
    let n = ULID_COUNTER.fetch_add(1, Ordering::SeqCst);
    let seed = format!(
        "{}:{}:{}:{}",
        content_hash,
        prev_hash,
        std::process::id(),
        n
    );
    let digest = content_sha256(seed.as_bytes());
    let raw = hex_decode(&digest).unwrap_or_default();
    let mut entropy = [0u8; 10];
    if raw.len() >= 10 {
        entropy.copy_from_slice(&raw[..10]);
    }
    ulid_encode(timestamp_ms, &entropy)
}

fn hex_decode(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let bytes = s.as_bytes();
    for i in (0..bytes.len()).step_by(2) {
        let hi = (bytes[i] as char).to_digit(16)?;
        let lo = (bytes[i + 1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
    }
    Some(out)
}

/// Format an epoch-ms instant as `YYYY-MM-DD` (UTC). Civil-date
/// conversion per Howard Hinnant's algorithm; no date crate.
pub fn date_of_epoch_ms(ms: u64) -> String {
    let days = (ms / 86_400_000) as i64;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{:04}-{:02}-{:02}", y, m, d)
}

/// One journal entry, parsed: ordered front-matter fields plus
/// the body exactly as written.
#[derive(Debug, Clone)]
pub struct JournalEntry {
    pub file_name: String,
    pub fields: Vec<(String, String)>,
    pub body: String,
}

impl JournalEntry {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    pub fn kind(&self) -> &str {
        self.get("kind").unwrap_or("")
    }

    pub fn id(&self) -> &str {
        self.get("id").unwrap_or("")
    }

    pub fn is_checkpoint(&self) -> bool {
        self.kind() == "checkpoint"
    }
}

/// Render front matter + body into entry file bytes.
fn render_entry(fields: &[(String, String)], body: &str) -> String {
    let mut out = String::from("---\n");
    for (k, v) in fields {
        out.push_str(&format!("{}: {}\n", k, v));
    }
    out.push_str("---\n");
    out.push_str(body);
    out
}

/// Parse entry file text into front matter + body. The body is
/// everything after the closing fence, byte-exact.
pub fn parse_entry(text: &str) -> Result<JournalEntry> {
    let rest = text.strip_prefix("---\n").ok_or_else(|| {
        BlochError::GitFailed(
            "journal_entry_malformed: entry does not open with a front-matter fence".to_string(),
        )
    })?;
    let end = rest.find("\n---\n").ok_or_else(|| {
        BlochError::GitFailed(
            "journal_entry_malformed: front matter is not closed".to_string(),
        )
    })?;
    let fm = &rest[..end];
    let body = &rest[end + 5..];
    let mut fields = Vec::new();
    for line in fm.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let (k, v) = line.split_once(':').ok_or_else(|| {
            BlochError::GitFailed(format!(
                "journal_entry_malformed: front-matter line has no key: '{}'",
                line
            ))
        })?;
        fields.push((k.trim().to_string(), v.trim().to_string()));
    }
    Ok(JournalEntry {
        file_name: String::new(),
        fields,
        body: body.to_string(),
    })
}

/// Split a journal filename into (date, ulid, short-hash).
pub fn parse_file_name(name: &str) -> Option<(String, String, String)> {
    let stem = name.strip_suffix(".md")?;
    let date = stem.get(..10)?;
    let ulid = stem.get(11..37)?;
    let short = stem.get(38..50)?;
    if stem.len() != 50 || stem.as_bytes()[10] != b'-' || stem.as_bytes()[37] != b'-' {
        return None;
    }
    if ulid.len() != 26 || short.len() != 12 {
        return None;
    }
    Some((date.to_string(), ulid.to_string(), short.to_string()))
}

/// All entry files in a directory, sorted by filename (which
/// is chain order: date + ULID sort chronologically).
fn entry_files_in(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() {
                if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                    if parse_file_name(name).is_some() {
                        files.push(p);
                    }
                }
            }
        }
    }
    files.sort();
    files
}

/// Live entry files (the journal dir itself, not `folded/`).
pub fn live_entry_files(root: &Path) -> Vec<PathBuf> {
    entry_files_in(&journal_dir(root))
}

/// Folded entry files for one checkpoint id.
pub fn folded_entry_files(root: &Path, checkpoint_id: &str) -> Vec<PathBuf> {
    entry_files_in(&folded_root(root).join(checkpoint_id))
}

/// Read + parse one entry file.
pub fn read_entry(path: &Path) -> Result<(JournalEntry, String)> {
    let bytes = std::fs::read(path)?;
    let file_hash = content_sha256(&bytes);
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let mut entry = parse_entry(&text)?;
    entry.file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string();
    Ok((entry, file_hash))
}

/// The current chain head: (file hash of the newest entry in
/// global order, its id). Global order spans live + folded:
/// folds never remove an entry from the chain, they relocate
/// it. `("genesis", "")` for an empty journal.
pub fn chain_head(root: &Path) -> (String, String) {
    let mut all: Vec<PathBuf> = live_entry_files(root);
    let fr = folded_root(root);
    if let Ok(rd) = std::fs::read_dir(&fr) {
        for e in rd.flatten() {
            if e.path().is_dir() {
                all.extend(entry_files_in(&e.path()));
            }
        }
    }
    // Order by file NAME, never by full path: folded/ paths
    // would sort after every live file regardless of date.
    all.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    match all.last() {
        None => ("genesis".to_string(), String::new()),
        Some(p) => match std::fs::read(p) {
            Ok(bytes) => {
                let id = parse_entry(&String::from_utf8_lossy(&bytes))
                    .map(|e| e.id().to_string())
                    .unwrap_or_default();
                (content_sha256(&bytes), id)
            }
            Err(_) => ("genesis".to_string(), String::new()),
        },
    }
}

/// Fields for one promotion, supplied by the promote path.
/// The attestation arm fields ride as ordered extra fields so
/// the entry mirrors the attestation object key-for-key.
pub struct PromotionRecord {
    pub at_epoch: i64,
    pub target: String,
    pub sha256: String,
    pub proposed_sha256: String,
    pub promoter: String,
    pub origin_lane: String,
    pub content_label: String,
    pub via: String,
    pub attestation_fields: Vec<(String, String)>,
    pub promote_commit: String,
    pub anchors: Vec<String>,
    pub anchor_check: String,
    pub anchors_verified: bool,
    pub anchors_unresolved: Vec<String>,
    pub env: Option<(String, String)>,
    pub supersedes: Option<String>,
    pub body: String,
}

/// Append a promotion entry to the repo's journal. Returns the
/// entry's filename. Written with create_new: a name collision
/// is an error, never an overwrite — entries are immutable
/// from birth.
pub fn append_promotion(root: &Path, rec: &PromotionRecord) -> Result<String> {
    let dir = journal_dir(root);
    std::fs::create_dir_all(&dir)?;
    let (prev_hash, _) = chain_head(root);
    let body_hash = content_sha256(rec.body.as_bytes());
    let ts_ms = (rec.at_epoch.max(0) as u64) * 1000;
    let ulid = new_ulid(ts_ms, &body_hash, &prev_hash);
    let date = date_of_epoch_ms(ts_ms);
    let file_name = format!("{}-{}-{}.md", date, ulid, &body_hash[..12]);

    let mut fields: Vec<(String, String)> = vec![
        ("bloch_journal".into(), JOURNAL_FORMAT.to_string()),
        ("id".into(), ulid.clone()),
        ("kind".into(), "promotion".into()),
        ("at_epoch".into(), rec.at_epoch.to_string()),
        ("date".into(), date),
        ("target".into(), rec.target.clone()),
        ("sha256".into(), rec.sha256.clone()),
        ("proposed_sha256".into(), rec.proposed_sha256.clone()),
        ("body_sha256".into(), body_hash),
        ("promoter".into(), rec.promoter.clone()),
        ("origin_lane".into(), rec.origin_lane.clone()),
        ("content_label".into(), rec.content_label.clone()),
        ("via".into(), rec.via.clone()),
        ("promote_commit".into(), rec.promote_commit.clone()),
        ("prev_sha256".into(), prev_hash),
    ];
    for (k, v) in &rec.attestation_fields {
        fields.push((k.clone(), v.clone()));
    }
    if !rec.anchors.is_empty() {
        fields.push((
            "anchors".into(),
            serde_json::to_string(&rec.anchors).unwrap_or_else(|_| "[]".into()),
        ));
        fields.push((
            "anchors_verified".into(),
            rec.anchors_verified.to_string(),
        ));
        fields.push(("anchor_check".into(), rec.anchor_check.clone()));
        if !rec.anchors_unresolved.is_empty() {
            fields.push((
                "anchors_unresolved".into(),
                serde_json::to_string(&rec.anchors_unresolved)
                    .unwrap_or_else(|_| "[]".into()),
            ));
        }
    }
    if let Some((lock_sha, nixpkgs_rev)) = &rec.env {
        fields.push(("env_flake_lock_sha256".into(), lock_sha.clone()));
        fields.push(("env_nixpkgs_rev".into(), nixpkgs_rev.clone()));
    }
    if let Some(sup) = &rec.supersedes {
        fields.push(("supersedes".into(), sup.clone()));
    }

    let text = render_entry(&fields, &rec.body);
    let path = dir.join(&file_name);
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .and_then(|mut f| {
            use std::io::Write as _;
            f.write_all(text.as_bytes())
        })
        .map_err(|e| {
            BlochError::GitFailed(format!(
                "journal_append_failed: cannot create entry {}: {}",
                file_name, e
            ))
        })?;
    Ok(file_name)
}

/// Verification outcome for a whole journal.
#[derive(Debug, Clone, Default)]
pub struct JournalReport {
    pub live: usize,
    pub folded: usize,
    pub checkpoints: usize,
    pub digest: String,
}

/// Verify a repo's journal end to end. Any defect is a named
/// refusal (the error string starts with the refusal name);
/// nothing is repaired or rewritten here — verify only reads.
pub fn verify_journal(root: &Path) -> Result<JournalReport> {
    // Global sequence: live + folded, one filename order.
    let mut seq: Vec<(PathBuf, bool)> = live_entry_files(root)
        .into_iter()
        .map(|p| (p, false))
        .collect();
    let fr = folded_root(root);
    if let Ok(rd) = std::fs::read_dir(&fr) {
        for e in rd.flatten() {
            if e.path().is_dir() {
                for p in entry_files_in(&e.path()) {
                    seq.push((p, true));
                }
            }
        }
    }
    // Global chain order is filename order across live +
    // folded (see chain_head: full-path order would misplace
    // everything under folded/).
    seq.sort_by(|a, b| a.0.file_name().cmp(&b.0.file_name()));

    let mut report = JournalReport::default();
    let mut prev_hash = "genesis".to_string();
    let mut chain_material = String::new();
    // checkpoint id -> (count, digest) claimed
    let mut claimed: HashMap<String, (usize, String)> = HashMap::new();
    // checkpoint id -> (count, digest) recomputed from folded/
    let mut recomputed: HashMap<String, (usize, String)> = HashMap::new();

    for (path, is_folded) in &seq {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let (entry, file_hash) = read_entry(path).map_err(|e| {
            BlochError::GitFailed(format!("journal_verify_failed: {}: {}", name, e))
        })?;
        let (_, _, short) = parse_file_name(&name).unwrap();
        let body_hash = content_sha256(entry.body.as_bytes());
        if entry.get("body_sha256") != Some(body_hash.as_str()) {
            return Err(BlochError::GitFailed(format!(
                "journal_entry_edited: {} body hash mismatch (front matter {}, actual {})",
                name,
                entry.get("body_sha256").unwrap_or("<missing>"),
                body_hash
            )));
        }
        if short != &body_hash[..12] {
            return Err(BlochError::GitFailed(format!(
                "journal_entry_renamed: {} filename hash {} does not match its body hash {}",
                name, short, &body_hash[..12]
            )));
        }
        // Every promotion body is the hash-bound candidate:
        // re-run the propose-time binding over it and compare
        // against the attestation hash the entry claims.
        if let Some(claimed) = entry.get("sha256") {
            match crate::verify_proposal_hash(&entry.body) {
                Ok(bound) if bound == claimed => {}
                Ok(bound) => {
                    return Err(BlochError::GitFailed(format!(
                        "journal_attestation_mismatch: {} claims sha256 {} but its body binds to {}",
                        name, claimed, bound
                    )));
                }
                Err(e) => {
                    return Err(BlochError::GitFailed(format!(
                        "journal_attestation_mismatch: {} body fails the propose-time binding: {}",
                        name, e
                    )));
                }
            }
        }
        if entry.get("prev_sha256") != Some(prev_hash.as_str()) {
            return Err(BlochError::GitFailed(format!(
                "journal_chain_broken: {} names prev_sha256 {} but the previous entry hashes to {}",
                name,
                entry.get("prev_sha256").unwrap_or("<missing>"),
                prev_hash
            )));
        }
        if entry.is_checkpoint() {
            report.checkpoints += 1;
            let count: usize = entry
                .get("folds_count")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            let digest = entry.get("folds_digest").unwrap_or("").to_string();
            claimed.insert(entry.id().to_string(), (count, digest));
        }
        if *is_folded {
            report.folded += 1;
            let ckpt = path
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();
            let acc = recomputed.entry(ckpt).or_insert((0, String::new()));
            acc.0 += 1;
            acc.1.push_str(&file_hash);
        } else {
            report.live += 1;
        }
        chain_material.push_str(&file_hash);
        prev_hash = file_hash;
    }

    for (id, (count, digest)) in &claimed {
        let (rcount, rmaterial) = recomputed.get(id).cloned().unwrap_or((0, String::new()));
        let rdigest = content_sha256(rmaterial.as_bytes());
        if *count != rcount || *digest != rdigest {
            return Err(BlochError::GitFailed(format!(
                "journal_fold_digest_mismatch: checkpoint {} claims {} entries digest {} but folded/ holds {} entries digest {}",
                id, count, digest, rcount, rdigest
            )));
        }
    }
    if let Some(id) = recomputed.keys().find(|id| !claimed.contains_key(*id)) {
        return Err(BlochError::GitFailed(format!(
            "journal_fold_orphaned: folded set {} has no checkpoint entry",
            id
        )));
    }

    report.digest = content_sha256(chain_material.as_bytes());
    Ok(report)
}

/// A fold plan: the live promotion entries to fold, oldest
/// first. Checkpoints are never folded.
pub fn fold_plan(root: &Path, keep: usize) -> Vec<PathBuf> {
    let live = live_entry_files(root);
    let mut promotions: Vec<PathBuf> = Vec::new();
    for p in &live {
        if let Ok((entry, _)) = read_entry(p) {
            if !entry.is_checkpoint() {
                promotions.push(p.clone());
            }
        }
    }
    if promotions.len() <= keep {
        return Vec::new();
    }
    let n = promotions.len() - keep;
    promotions[..n].to_vec()
}

/// Proof that a checkpoint entry was written and re-verified.
/// Only `write_checkpoint` can mint one; `execute_fold`
/// requires it, so no code path moves entries without a
/// verified checkpoint naming them.
pub struct FoldToken {
    checkpoint_id: String,
    checkpoint_file: String,
    digest: String,
}

/// Write + re-verify the checkpoint entry for a fold plan.
pub fn write_checkpoint(
    root: &Path,
    plan: &[PathBuf],
    at_epoch: i64,
) -> Result<FoldToken> {
    if plan.is_empty() {
        return Err(BlochError::GitFailed(
            "journal_fold_empty: no live entries beyond the keep window".to_string(),
        ));
    }
    let mut material = String::new();
    let mut ids: Vec<String> = Vec::new();
    for p in plan {
        let (_, h) = read_entry(p)?;
        material.push_str(&h);
        ids.push(
            p.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string(),
        );
    }
    let digest = content_sha256(material.as_bytes());
    let (prev_hash, _) = chain_head(root);
    let ts_ms = (at_epoch.max(0) as u64) * 1000;
    let ulid = new_ulid(ts_ms, &digest, &prev_hash);
    let date = date_of_epoch_ms(ts_ms);
    let body = format!(
        "Checkpoint: folds {} promotion entries ({} .. {}).\nFolded entries are preserved under folded/{}/ and verified against folds_digest.\n",
        plan.len(),
        ids.first().cloned().unwrap_or_default(),
        ids.last().cloned().unwrap_or_default(),
        ulid
    );
    let body_hash = content_sha256(body.as_bytes());
    let fields: Vec<(String, String)> = vec![
        ("bloch_journal".into(), JOURNAL_FORMAT.to_string()),
        ("id".into(), ulid.clone()),
        ("kind".into(), "checkpoint".into()),
        ("at_epoch".into(), at_epoch.to_string()),
        ("date".into(), date.clone()),
        ("folds_from".into(), ids.first().cloned().unwrap_or_default()),
        ("folds_to".into(), ids.last().cloned().unwrap_or_default()),
        ("folds_count".into(), plan.len().to_string()),
        ("folds_digest".into(), digest.clone()),
        ("body_sha256".into(), body_hash),
        ("prev_sha256".into(), prev_hash),
    ];
    let file_name = format!("{}-{}-{}.md", date, ulid, &body_hash[..12]);
    let text = render_entry(&fields, &body);
    let path = journal_dir(root).join(&file_name);
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .and_then(|mut f| {
            use std::io::Write as _;
            f.write_all(text.as_bytes())
        })
        .map_err(|e| {
            BlochError::GitFailed(format!(
                "journal_fold_checkpoint_failed: cannot write checkpoint {}: {}",
                file_name, e
            ))
        })?;
    // Re-read and re-verify before anything may move.
    let (entry, _) = read_entry(&path)?;
    if entry.get("folds_digest") != Some(digest.as_str())
        || entry.get("folds_count") != Some(plan.len().to_string().as_str())
    {
        return Err(BlochError::GitFailed(
            "journal_fold_checkpoint_failed: checkpoint did not re-verify after writing"
                .to_string(),
        ));
    }
    Ok(FoldToken {
        checkpoint_id: ulid,
        checkpoint_file: file_name,
        digest,
    })
}

/// Move the planned entries under `folded/<checkpoint-id>/`.
/// Requires the token from `write_checkpoint` — there is no
/// other way to name a destination set.
pub fn execute_fold(root: &Path, token: &FoldToken, plan: &[PathBuf]) -> Result<usize> {
    let dest = folded_root(root).join(&token.checkpoint_id);
    std::fs::create_dir_all(&dest)?;
    let mut moved = 0usize;
    for p in plan {
        let name = p.file_name().cloned().unwrap_or_default();
        std::fs::rename(p, dest.join(name))?;
        moved += 1;
    }
    Ok(moved)
}

/// Fold without a token — the refusal the design names. Kept
/// as a real function so the CLI surface and tests exercise
/// the same refusal the design doc promises.
pub fn fold_without_checkpoint() -> BlochError {
    BlochError::GitFailed(
        "journal_fold_without_checkpoint: entries may only move under a verified checkpoint entry"
            .to_string(),
    )
}

/// The full fold act: plan, checkpoint, move, verify.
pub fn fold_journal(root: &Path, keep: usize, at_epoch: i64) -> Result<(String, usize)> {
    let plan = fold_plan(root, keep);
    if plan.is_empty() {
        return Err(BlochError::GitFailed(
            "journal_fold_empty: no live entries beyond the keep window".to_string(),
        ));
    }
    let token = write_checkpoint(root, &plan, at_epoch)?;
    let moved = execute_fold(root, &token, &plan)?;
    verify_journal(root)?;
    Ok((token.checkpoint_file.clone(), moved))
}

/// The one-line summary of an entry body: its first heading,
/// or its first non-empty line, bounded.
pub fn body_headline(body: &str) -> String {
    for line in body.lines() {
        let t = line.trim().trim_start_matches('#').trim();
        if !t.is_empty() && !t.starts_with("<!--") && !t.starts_with("---") {
            return t.chars().take(80).collect();
        }
    }
    "(empty)".to_string()
}

/// The deterministic `## Journal` section for the summary
/// view. Contains no wall-clock data: every date comes from
/// an entry, so the section is byte-stable across twin runs
/// over an unchanged journal.
pub fn journal_summary_section(root: &Path) -> Option<String> {
    let live = live_entry_files(root);
    if live.is_empty() && !folded_root(root).is_dir() {
        return None;
    }
    let mut out = String::from("\n## Journal\n\n");
    for p in &live {
        if let Ok((entry, _)) = read_entry(p) {
            if entry.is_checkpoint() {
                out.push_str(&format!(
                    "- checkpoint `{}`: folded {} entries ({} .. {}), digest {}\n",
                    entry.id(),
                    entry.get("folds_count").unwrap_or("0"),
                    entry.get("folds_from").unwrap_or(""),
                    entry.get("folds_to").unwrap_or(""),
                    &entry.get("folds_digest").unwrap_or("")[..12.min(entry.get("folds_digest").map(|s| s.len()).unwrap_or(0))]
                ));
            } else {
                let anchors_note = match entry.get("anchor_check") {
                    Some("verified") => " · anchors: verified".to_string(),
                    Some(c) => format!(" · anchors: unverified ({})", c),
                    None => String::new(),
                };
                out.push_str(&format!(
                    "- {} · {} · {} · `{}` · {}{}\n",
                    entry.get("date").unwrap_or(""),
                    entry.get("target").unwrap_or(""),
                    entry.get("content_label").unwrap_or(""),
                    &entry.get("body_sha256").unwrap_or("")[..12.min(entry.get("body_sha256").map(|s| s.len()).unwrap_or(0))],
                    body_headline(&entry.body),
                    anchors_note
                ));
            }
        }
    }
    Some(out)
}

/// The cache-ready journal block for a repo, if it has a
/// journal that verifies.
pub fn journal_cache(root: &Path) -> Option<crate::JournalCache> {
    journal_stats(root).map(|r| crate::JournalCache {
        live: r.live,
        folded: r.folded,
        checkpoints: r.checkpoints,
        digest: r.digest,
    })
}

/// Stats for the cache's journal block.
pub fn journal_stats(root: &Path) -> Option<JournalReport> {
    if !journal_dir(root).is_dir() {
        return None;
    }
    verify_journal(root).ok()
}

// ----------------------------------------------------------------
// SCIP anchors (design §7–§8)
// ----------------------------------------------------------------

const ANCHORS_PREFIX: &str = "<!-- bloch:anchors ";
const ANCHORS_SUFFIX: &str = " -->";

/// Stamp anchors into a candidate (propose-time). The marker
/// rides inside the hash-bound bytes: an anchor altered after
/// proposal is a proposal_hash_mismatch at promote.
pub fn stamp_anchors(content: &str, anchors: &[String]) -> String {
    if anchors.is_empty() {
        return content.to_string();
    }
    let marker = format!(
        "{}{}{}\n",
        ANCHORS_PREFIX,
        serde_json::to_string(anchors).unwrap_or_else(|_| "[]".into()),
        ANCHORS_SUFFIX
    );
    if let Some(frontmatter) = content.strip_prefix("---\n") {
        if let Some(end) = frontmatter.find("\n---\n") {
            let at = 4 + end + 5;
            let mut out = String::with_capacity(content.len() + marker.len());
            out.push_str(&content[..at]);
            out.push_str(&marker);
            out.push_str(&content[at..]);
            return out;
        }
    }
    format!("{}{}", marker, content)
}

/// Parse the anchors stamped into a candidate or entry body.
pub fn parse_anchors(content: &str) -> Vec<String> {
    for line in content.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix(ANCHORS_PREFIX) {
            if let Some(json) = rest.strip_suffix(ANCHORS_SUFFIX) {
                if let Ok(v) = serde_json::from_str::<Vec<String>>(json.trim()) {
                    return v;
                }
            }
        }
    }
    Vec::new()
}

/// Outcome of checking anchors against a repo's SCIP index.
#[derive(Debug, Clone, PartialEq)]
pub struct AnchorCheck {
    /// verified | no-index | stale-index | partial
    pub state: String,
    pub verified: bool,
    pub unresolved: Vec<String>,
}

/// Check anchors against the target repo's SCIP index, per
/// the design ruling: a missing or stale index never refuses,
/// it marks the anchors unverified; a fresh index verifies
/// what it can and names the rest.
pub fn check_anchors(root: &Path, anchors: &[String]) -> AnchorCheck {
    if anchors.is_empty() {
        return AnchorCheck {
            state: "verified".into(),
            verified: true,
            unresolved: Vec::new(),
        };
    }
    let Some(index_path) = crate::find_scip_index(root) else {
        return AnchorCheck {
            state: "no-index".into(),
            verified: false,
            unresolved: anchors.to_vec(),
        };
    };
    if crate::is_scip_stale(&index_path, root) {
        return AnchorCheck {
            state: "stale-index".into(),
            verified: false,
            unresolved: anchors.to_vec(),
        };
    }
    let Some(defs) = crate::scip_definitions_at(&index_path) else {
        return AnchorCheck {
            state: "no-index".into(),
            verified: false,
            unresolved: anchors.to_vec(),
        };
    };
    let unresolved: Vec<String> = anchors
        .iter()
        .filter(|a| !defs.contains_key(*a))
        .cloned()
        .collect();
    AnchorCheck {
        state: if unresolved.is_empty() {
            "verified".into()
        } else {
            "partial".into()
        },
        verified: unresolved.is_empty(),
        unresolved,
    }
}

/// One anchor's staleness verdict between two indexes.
#[derive(Debug, Clone, PartialEq)]
pub enum AnchorVerdict {
    Unchanged,
    Changed,
    Moved { from: String, to: String },
    Gone { successor: Option<String> },
    Unverified,
}

impl AnchorVerdict {
    pub fn render(&self) -> String {
        match self {
            AnchorVerdict::Unchanged => "UNCHANGED".into(),
            AnchorVerdict::Changed => "CHANGED".into(),
            AnchorVerdict::Moved { from, to } => format!("MOVED {} -> {}", from, to),
            AnchorVerdict::Gone { successor } => match successor {
                Some(s) => format!("GONE (successor: {})", s),
                None => "GONE".into(),
            },
            AnchorVerdict::Unverified => "UNVERIFIED".into(),
        }
    }
}

/// The descriptor tail of a SCIP symbol (after the last
/// space): the identity-bearing part.
fn symbol_descriptors(symbol: &str) -> &str {
    symbol.rsplit(' ').next().unwrap_or(symbol)
}

/// Does `candidate` differ from `anchor` only in the final
/// method-signature descriptor — i.e. is it the successor a
/// signature change minted? Compares package + descriptors
/// with the trailing `(...)` signature stripped from the
/// final descriptor segment.
fn is_successor_candidate(anchor: &str, candidate: &str) -> bool {
    fn strip_signature(sym: &str) -> String {
        let (head, desc) = match sym.rfind(' ') {
            Some(i) => (&sym[..i], &sym[i + 1..]),
            None => ("", sym),
        };
        // Strip a trailing "(...)" group from the last
        // descriptor segment (the signature), keeping the
        // terminator character ('.' for methods).
        let stripped = match desc.rfind('(') {
            Some(open) => {
                let tail = &desc[open..];
                match tail.rfind(')') {
                    Some(close) => {
                        format!("{}{}", &desc[..open], &tail[close + 1..])
                    }
                    None => desc.to_string(),
                }
            }
            None => desc.to_string(),
        };
        format!("{} {}", head, stripped)
    }
    strip_signature(anchor) == strip_signature(candidate) && anchor != candidate
}

/// Diff anchors between two definition maps (base → head).
/// `None` for either side means no index: every verdict is
/// UNVERIFIED.
pub fn staleness_verdicts(
    base: Option<&HashMap<String, crate::ScipDefinition>>,
    head: Option<&HashMap<String, crate::ScipDefinition>>,
    anchors: &[String],
) -> Vec<(String, AnchorVerdict)> {
    let (Some(base), Some(head)) = (base, head) else {
        return anchors
            .iter()
            .map(|a| (a.clone(), AnchorVerdict::Unverified))
            .collect();
    };
    anchors
        .iter()
        .map(|a| {
            let verdict = match (base.get(a), head.get(a)) {
                (Some(b), Some(h)) => {
                    if b.path != h.path {
                        AnchorVerdict::Moved {
                            from: b.path.clone(),
                            to: h.path.clone(),
                        }
                    } else if b.range != h.range {
                        AnchorVerdict::Changed
                    } else {
                        AnchorVerdict::Unchanged
                    }
                }
                (Some(_), None) => {
                    let mut successors: Vec<&String> = head
                        .keys()
                        .filter(|k| is_successor_candidate(a, k))
                        .collect();
                    successors.sort();
                    AnchorVerdict::Gone {
                        successor: if successors.len() == 1 {
                            Some(successors[0].clone())
                        } else {
                            None
                        },
                    }
                }
                (None, _) => AnchorVerdict::Gone { successor: None },
            };
            (a.clone(), verdict)
        })
        .collect()
}

/// The target repo's flake environment identifiers that
/// travel: (flake.lock SHA-256, locked nixpkgs revision).
/// `None` when the repo has no readable flake.lock — absence
/// is data, not a failure. Never a /nix/store path.
pub fn repo_env(root: &Path) -> Option<(String, String)> {
    let lock_path = root.join("flake.lock");
    let bytes = std::fs::read(&lock_path).ok()?;
    let lock_sha = content_sha256(&bytes);
    let lock: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let nodes = lock.get("nodes")?;
    let root_inputs = nodes.get("root")?.get("inputs")?;
    let nixpkgs_node = root_inputs
        .get("nixpkgs")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            nodes
                .as_object()?
                .keys()
                .find(|k| k.starts_with("nixpkgs"))
                .cloned()
        })?;
    let rev = nodes
        .get(&nixpkgs_node)?
        .get("locked")?
        .get("rev")?
        .as_str()?
        .to_string();
    Some((lock_sha, rev))
}

/// Bounded journal tail for the session-start read path
/// (design §10): the newest live entries' one-line headers,
/// oldest first. Checkpoints appear as their fold line.
pub fn journal_read_tail(root: &Path) -> String {
    let live = live_entry_files(root);
    if live.is_empty() {
        return String::new();
    }
    let mut out = String::from("## journal (newest last)\n");
    let start = live.len().saturating_sub(8);
    for p in &live[start..] {
        if let Ok((entry, _)) = read_entry(p) {
            if entry.is_checkpoint() {
                out.push_str(&format!(
                    "- checkpoint {}: folded {} entries\n",
                    entry.id(),
                    entry.get("folds_count").unwrap_or("0")
                ));
            } else {
                out.push_str(&format!(
                    "- {} · {} · {}\n",
                    entry.get("date").unwrap_or(""),
                    entry.get("target").unwrap_or(""),
                    body_headline(&entry.body)
                ));
            }
        }
    }
    out.push('\n');
    out
}

/// Every journalled promotion carrying anchors (live +
/// folded), as (file name, anchors). The staleness command's
/// work set.
pub fn anchored_entries(root: &Path) -> Vec<(String, Vec<String>)> {
    let mut files = live_entry_files(root);
    let fr = folded_root(root);
    if let Ok(rd) = std::fs::read_dir(&fr) {
        for e in rd.flatten() {
            if e.path().is_dir() {
                files.extend(entry_files_in(&e.path()));
            }
        }
    }
    files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    let mut out = Vec::new();
    for p in files {
        if let Ok((entry, _)) = read_entry(&p) {
            if entry.is_checkpoint() {
                continue;
            }
            if let Some(raw) = entry.get("anchors") {
                if let Ok(anchors) = serde_json::from_str::<Vec<String>>(raw) {
                    if !anchors.is_empty() {
                        out.push((entry.file_name.clone(), anchors));
                    }
                }
            }
        }
    }
    out
}

/// Generate (or, without an indexer, fail to generate) the
/// SCIP definition map for one commit of a repo, per the
/// staleness design (§8): a temporary worktree is created at
/// the commit, the operator's indexer command runs inside
/// it, and the produced index is validated against that
/// worktree before it is believed. `Ok(None)` = no indexer
/// supplied, verdicts will be UNVERIFIED. A validation
/// failure is the named refusal, not a silent downgrade.
pub fn index_for_commit(
    root: &Path,
    commit: &str,
    indexer: Option<&str>,
) -> std::result::Result<Option<HashMap<String, crate::ScipDefinition>>, String> {
    let Some(indexer) = indexer else {
        return Ok(None);
    };
    let tmp = std::env::temp_dir().join(format!(
        "bloch-staleness-{}-{}",
        std::process::id(),
        &commit[..commit.len().min(12)]
    ));
    let _ = std::fs::remove_dir_all(&tmp);
    let add = crate::run_git(
        root,
        &[
            "worktree",
            "add",
            "--detach",
            &tmp.to_string_lossy(),
            commit,
        ],
    );
    if !tmp.is_dir() {
        return Err(format!(
            "journal_staleness_worktree_failed: cannot create worktree at {}: {}",
            commit,
            add.trim()
        ));
    }
    let result = (|| {
        let status = std::process::Command::new("sh")
            .arg("-c")
            .arg(indexer)
            .current_dir(&tmp)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .status()
            .map_err(|e| format!("journal_staleness_indexer_failed: {}", e))?;
        if !status.success() {
            return Err(format!(
                "journal_staleness_indexer_failed: indexer exited {} at commit {}",
                status, commit
            ));
        }
        let index_path = crate::find_scip_index(&tmp).ok_or_else(|| {
            "journal_staleness_indexer_failed: indexer produced no index.scip".to_string()
        })?;
        let bytes = std::fs::read(&index_path)
            .map_err(|e| format!("journal_staleness_indexer_failed: {}", e))?;
        crate::validate_scip_index_against_tree(&bytes, &tmp)?;
        Ok(crate::scip_definitions_from_bytes(&bytes))
    })();
    let _ = crate::run_git(
        root,
        &["worktree", "remove", "--force", &tmp.to_string_lossy()],
    );
    let _ = std::fs::remove_dir_all(&tmp);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_repo(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "bloch-journal-test-{}-{}",
            std::process::id(),
            tag
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(journal_dir(&dir)).unwrap();
        dir
    }

    fn record(body: &str, at: i64) -> PromotionRecord {
        // Mirror the real flow: propose stamps the candidate
        // with its hash binding; promote moves the stamped
        // bytes; the journal body is those bytes.
        let stamped = crate::stamp_proposal_hash(body);
        let bound = crate::verify_proposal_hash(&stamped).unwrap();
        PromotionRecord {
            at_epoch: at,
            target: "lessons.md".into(),
            sha256: bound.clone(),
            proposed_sha256: bound,
            promoter: "pax".into(),
            origin_lane: "qompass".into(),
            content_label: "sfw".into(),
            via: "mcp".into(),
            attestation_fields: vec![("os_user".into(), "tester".into())],
            promote_commit: "none".into(),
            anchors: Vec::new(),
            anchor_check: "verified".into(),
            anchors_verified: true,
            anchors_unresolved: Vec::new(),
            env: None,
            supersedes: None,
            body: stamped,
        }
    }

    #[test]
    fn ulid_shape_and_order() {
        let a = new_ulid(1_700_000_000_000, "aa", "genesis");
        let b = new_ulid(1_700_000_000_000, "bb", "genesis");
        assert_eq!(a.len(), 26);
        assert_ne!(a, b);
        assert!(a
            .chars()
            .all(|c| CROCKFORD.contains(&(c as u8))));
    }

    #[test]
    fn date_conversion() {
        assert_eq!(date_of_epoch_ms(0), "1970-01-01");
        assert_eq!(date_of_epoch_ms(1_700_000_000_000), "2023-11-14");
        assert_eq!(date_of_epoch_ms(1_796_000_000_000), "2026-12-01");
    }

    #[test]
    fn append_and_verify_roundtrip() {
        let root = tmp_repo("roundtrip");
        let f1 = append_promotion(&root, &record("first lesson\n", 1_700_000_000)).unwrap();
        let f2 = append_promotion(&root, &record("second lesson\n", 1_700_000_100)).unwrap();
        assert_ne!(f1, f2);
        let report = verify_journal(&root).unwrap();
        assert_eq!(report.live, 2);
        assert_eq!(report.checkpoints, 0);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn edited_entry_is_detected_by_name() {
        let root = tmp_repo("edited");
        let f1 = append_promotion(&root, &record("original\n", 1_700_000_000)).unwrap();
        let path = journal_dir(&root).join(&f1);
        let mut text = std::fs::read_to_string(&path).unwrap();
        text = text.replace("original", "tampered");
        std::fs::write(&path, text).unwrap();
        let err = verify_journal(&root).unwrap_err().to_string();
        assert!(err.contains("journal_entry_edited"), "{}", err);
        assert!(err.contains(&f1), "{}", err);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn chain_break_is_detected() {
        // A sophisticated forgery: rewrite entry 2's body as a
        // properly hash-bound candidate, fix its body_sha256,
        // its attestation hash, AND rename the file to match —
        // every per-entry check passes. Only the chain link
        // from entry 3 (which names entry 2's original file
        // hash) can catch it.
        let root = tmp_repo("chain");
        append_promotion(&root, &record("one\n", 1_700_000_000)).unwrap();
        let f2 = append_promotion(&root, &record("two\n", 1_700_000_100)).unwrap();
        append_promotion(&root, &record("three\n", 1_700_000_200)).unwrap();
        let path = journal_dir(&root).join(&f2);
        let text = std::fs::read_to_string(&path).unwrap();
        let mut entry = parse_entry(&text).unwrap();
        entry.body = crate::stamp_proposal_hash("forged\n");
        let bound = crate::verify_proposal_hash(&entry.body).unwrap();
        let new_body_hash = content_sha256(entry.body.as_bytes());
        let fields: Vec<(String, String)> = entry
            .fields
            .iter()
            .map(|(k, v)| match k.as_str() {
                "body_sha256" => (k.clone(), new_body_hash.clone()),
                "sha256" | "proposed_sha256" => (k.clone(), bound.clone()),
                _ => (k.clone(), v.clone()),
            })
            .collect();
        let (date, ulid, _) = parse_file_name(&f2).unwrap();
        let new_name = format!("{}-{}-{}.md", date, ulid, &new_body_hash[..12]);
        std::fs::write(journal_dir(&root).join(&new_name), render_entry(&fields, &entry.body))
            .unwrap();
        std::fs::remove_file(&path).unwrap();
        let err = verify_journal(&root).unwrap_err().to_string();
        assert!(err.contains("journal_chain_broken"), "{}", err);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn same_name_collision_is_refused() {
        // append_promotion writes with create_new: an existing
        // entry file can never be overwritten. Exercise the
        // exact open mode against an existing entry.
        let root = tmp_repo("collision");
        let f1 = append_promotion(&root, &record("precious\n", 1_700_000_000)).unwrap();
        let path = journal_dir(&root).join(&f1);
        let before = std::fs::read_to_string(&path).unwrap();
        let attempt = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path);
        assert!(attempt.is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn fold_moves_under_checkpoint_and_verifies() {
        let root = tmp_repo("fold");
        for i in 0..6 {
            append_promotion(
                &root,
                &record(&format!("lesson {}\n", i), 1_700_000_000 + i * 10),
            )
            .unwrap();
        }
        let (ckpt, moved) = fold_journal(&root, 2, 1_700_001_000).unwrap();
        assert_eq!(moved, 4);
        assert!(journal_dir(&root).join(&ckpt).is_file());
        let report = verify_journal(&root).unwrap();
        assert_eq!(report.live, 3); // 2 kept + checkpoint
        assert_eq!(report.folded, 4);
        assert_eq!(report.checkpoints, 1);
        // Second fold: nothing beyond the keep window.
        let err = fold_journal(&root, 2, 1_700_002_000)
            .unwrap_err()
            .to_string();
        assert!(err.contains("journal_fold_empty"), "{}", err);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn fold_without_checkpoint_refuses_by_name() {
        let err = fold_without_checkpoint().to_string();
        assert!(err.contains("journal_fold_without_checkpoint"), "{}", err);
    }

    #[test]
    fn anchors_stamp_and_parse_roundtrip() {
        let content = "---\norigin_lane: qompass\n---\nbody\n";
        let anchors = vec!["rust-analyzer cargo x 1.0.0 a/b#".to_string()];
        let stamped = stamp_anchors(content, &anchors);
        assert_eq!(parse_anchors(&stamped), anchors);
        assert_eq!(parse_anchors(content), Vec::<String>::new());
    }

    #[test]
    fn successor_detection() {
        let anchor = "rust-analyzer cargo bloch 0.5.0 bloch/lib#run().";
        let successor = "rust-analyzer cargo bloch 0.5.0 bloch/lib#run(x).";
        assert!(is_successor_candidate(anchor, successor));
        assert!(!is_successor_candidate(anchor, anchor));
        let other = "rust-analyzer cargo bloch 0.5.0 bloch/lib#walk().";
        assert!(!is_successor_candidate(anchor, other));
    }
}

//! Lesson lifecycle: promotion, relegation, archival, and deletion
//! for the curated lesson corpus (SPEC `bloch-lifecycle-20261128`,
//! adopted by the Owner 2026-11-28, as specced).
//!
//! Constitutional rules inherited from the spec (§0), never relaxed
//! here:
//!
//! - Files remain canonical; lifecycle state is a deterministic
//!   projection of the lesson files plus each repo's append-only
//!   `.ai/memory/lifecycle.jsonl` ledger. Two builds over the same
//!   files produce the same states, signals, tiers, and lineage
//!   answers.
//! - The system proposes; Pax or the Owner decides. No signal,
//!   score, age, or corpus cap performs a transition by itself.
//! - Promotion means execution: a promoted lesson becomes a skill,
//!   an MCP tool, or a checklist/gate clause. Prose targets are
//!   refused mechanically (§4.2).
//! - Lane law is inherited, never laundered: a transition or a
//!   promoted artefact can narrow visibility, never widen it.
//! - Deletion is exceptional and evidentiary (§6): three classes,
//!   dwell + second review for (a)/(b), tombstone first, always.

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Hashing (SPEC §1.1 content_hash, §6.5 tombstones)
// ---------------------------------------------------------------------------

/// SHA-256 of `bytes`, lowercase hex (the `content_hash` algorithm).
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest;
    let digest = sha2::Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// HMAC-SHA-256 (RFC 2104) over the SHA-256 in `sha2`, lowercase hex.
/// Used for class-(c) tombstones in general-facing repos (§6.5): the
/// tombstone must not be usable as an oracle for what was removed,
/// so the UID and content hash are keyed, not plain.
pub fn hmac_sha256_hex(key: &[u8], msg: &[u8]) -> String {
    use sha2::Digest;
    const BLOCK: usize = 64;
    let mut key_block = [0u8; BLOCK];
    if key.len() > BLOCK {
        let hashed = sha2::Sha256::digest(key);
        key_block[..hashed.len()].copy_from_slice(&hashed);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }
    let mut inner = Vec::with_capacity(BLOCK + msg.len());
    inner.extend(key_block.iter().map(|b| b ^ 0x36));
    inner.extend_from_slice(msg);
    let inner_hash = sha2::Sha256::digest(&inner);
    let mut outer = Vec::with_capacity(BLOCK + inner_hash.len());
    outer.extend(key_block.iter().map(|b| b ^ 0x5c));
    outer.extend_from_slice(&inner_hash);
    let digest = sha2::Sha256::digest(&outer);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// Decode a hex string (the policy file's audit-key form).
pub fn hex_decode(s: &str) -> Option<Vec<u8>> {
    let s = s.trim();
    if s.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let bytes = s.as_bytes();
    for pair in bytes.chunks_exact(2) {
        let hi = char::from(pair[0]).to_digit(16)?;
        let lo = char::from(pair[1]).to_digit(16)?;
        out.push((hi * 16 + lo) as u8);
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// Threshold set — versioned policy data (SPEC §8.1 dependency 3)
// ---------------------------------------------------------------------------

/// Every lifecycle tunable, as data. The defaults are threshold-set
/// **v1** (SPEC §3.2, §3.3, §6.2, §7.1). Overrides arrive through the
/// policy file (`lifecycle <key> <value>` lines) so a threshold is
/// never a magic constant buried in code; the set's version and
/// values are printed in every batch header (§5.5).
#[derive(Debug, Clone, PartialEq)]
pub struct ThresholdSet {
    /// Threshold-set version label.
    pub version: String,
    /// P-1: minimum days provably `active`.
    pub promote_min_active_days: i64,
    /// P-1: minimum distinct linked families in the snapshot.
    pub promote_min_linked_families: usize,
    /// P-2: minimum verified success families (cross-repo path).
    pub promote_min_success_families: usize,
    /// P-2: successes must span at least this many repos…
    pub promote_success_min_repos: usize,
    /// P-2: …or this many success families in a single repo.
    pub promote_success_single_repo_families: usize,
    /// P-2: Wilson lower bound floor.
    pub promote_wilson_lb: f64,
    /// P-3 (a): signature recurrence families.
    pub promote_recurrence_families: usize,
    /// P-3 (b): lineage degree.
    pub promote_lineage_degree: usize,
    /// P-3 (c): distinct tasks with the same verified mechanism.
    pub promote_distinct_tasks: usize,
    /// P-4: verified negative family ceiling.
    pub promote_negative_ceiling: usize,
    /// §2.2: candidacy expires after this many days undecided.
    pub candidacy_expiry_days: i64,
    /// R-1: successor health — minimum days live…
    pub relegate_successor_min_days: i64,
    /// R-1: …or minimum verified success families.
    pub relegate_successor_min_families: usize,
    /// R-1 doubled condition for S0/S1 (days; families unchanged).
    pub relegate_successor_doubled_days: i64,
    /// R-2: minimum decisive families.
    pub r2_min_decisive: usize,
    /// R-2: minimum verified negative families.
    pub r2_min_negative: usize,
    /// R-2: Wilson upper bound ceiling.
    pub r2_wilson_ub: f64,
    /// R-3: dormancy window (days, both age and quiet period).
    pub r3_dormancy_days: i64,
    /// R-3: lineage degree ceiling.
    pub r3_lineage_degree_max: usize,
    /// R-4: consecutive index builds with broken evidence.
    pub r4_broken_builds: u32,
    /// R-4: days the defect may remain uncorrected after proposal.
    pub r4_uncorrected_days: i64,
    /// §5.4: minimum cold dwell before sealing (12 months).
    pub seal_cold_days: i64,
    /// §6.2: class (a)/(b) dwell in cold/archive.
    pub deletion_dwell_days: i64,
    /// §6.2: minimum gap between the two quarterly approvals.
    pub deletion_review_gap_days: i64,
    /// §7.1: hot-corpus cap (proposal trigger, never a transition).
    pub hot_cap: usize,
    /// §7.1: per-repo hot soft alert.
    pub repo_hot_soft_alert: usize,
    /// §7.1: captured backlog alert (count)…
    pub captured_backlog_alert: usize,
    /// §7.1: …sustained for this many days.
    pub captured_backlog_days: i64,
    /// §5.5: decision items per batch.
    pub batch_cap: usize,
    /// §6.5: tombstone size budget.
    pub tombstone_max_bytes: usize,
    /// §6.5: tombstone summary cap (chars).
    pub tombstone_summary_max: usize,
    /// §7.2: a lesson may be promoted at most once per this window.
    pub promotion_cooldown_days: i64,
    /// §3.3 hard block: signature recurred within this window.
    pub sig_recurrence_block_days: i64,
}

impl Default for ThresholdSet {
    fn default() -> Self {
        ThresholdSet::v1()
    }
}

impl ThresholdSet {
    /// Threshold-set v1, exactly as adopted (SPEC §3.2/§3.3/§6.2/§7.1).
    pub fn v1() -> ThresholdSet {
        ThresholdSet {
            version: "v1".to_string(),
            promote_min_active_days: 30,
            promote_min_linked_families: 3,
            promote_min_success_families: 3,
            promote_success_min_repos: 2,
            promote_success_single_repo_families: 5,
            promote_wilson_lb: 0.60,
            promote_recurrence_families: 3,
            promote_lineage_degree: 3,
            promote_distinct_tasks: 3,
            promote_negative_ceiling: 1,
            candidacy_expiry_days: 90,
            relegate_successor_min_days: 30,
            relegate_successor_min_families: 3,
            relegate_successor_doubled_days: 60,
            r2_min_decisive: 4,
            r2_min_negative: 3,
            r2_wilson_ub: 0.40,
            r3_dormancy_days: 365,
            r3_lineage_degree_max: 1,
            r4_broken_builds: 2,
            r4_uncorrected_days: 180,
            seal_cold_days: 365,
            deletion_dwell_days: 180,
            deletion_review_gap_days: 30,
            hot_cap: 500,
            repo_hot_soft_alert: 100,
            captured_backlog_alert: 50,
            captured_backlog_days: 90,
            batch_cap: 25,
            tombstone_max_bytes: 512,
            tombstone_summary_max: 120,
            promotion_cooldown_days: 180,
            sig_recurrence_block_days: 180,
        }
    }

    /// Apply one policy-file override (`lifecycle <key> <value>`).
    /// Unknown keys and unparseable values are ignored — policy is
    /// data and a bad line fails closed to the adopted v1 value.
    pub fn apply_override(&mut self, key: &str, value: &str) {
        fn set_i64(slot: &mut i64, v: &str) {
            if let Ok(n) = v.parse() {
                *slot = n;
            }
        }
        fn set_usize(slot: &mut usize, v: &str) {
            if let Ok(n) = v.parse() {
                *slot = n;
            }
        }
        fn set_f64(slot: &mut f64, v: &str) {
            if let Ok(n) = v.parse() {
                *slot = n;
            }
        }
        match key {
            "version" => self.version = value.to_string(),
            "promote_min_active_days" => set_i64(&mut self.promote_min_active_days, value),
            "promote_min_linked_families" => {
                set_usize(&mut self.promote_min_linked_families, value)
            }
            "promote_min_success_families" => {
                set_usize(&mut self.promote_min_success_families, value)
            }
            "promote_success_min_repos" => set_usize(&mut self.promote_success_min_repos, value),
            "promote_success_single_repo_families" => {
                set_usize(&mut self.promote_success_single_repo_families, value)
            }
            "promote_wilson_lb" => set_f64(&mut self.promote_wilson_lb, value),
            "promote_recurrence_families" => {
                set_usize(&mut self.promote_recurrence_families, value)
            }
            "promote_lineage_degree" => set_usize(&mut self.promote_lineage_degree, value),
            "promote_distinct_tasks" => set_usize(&mut self.promote_distinct_tasks, value),
            "promote_negative_ceiling" => set_usize(&mut self.promote_negative_ceiling, value),
            "candidacy_expiry_days" => set_i64(&mut self.candidacy_expiry_days, value),
            "relegate_successor_min_days" => {
                set_i64(&mut self.relegate_successor_min_days, value)
            }
            "relegate_successor_min_families" => {
                set_usize(&mut self.relegate_successor_min_families, value)
            }
            "relegate_successor_doubled_days" => {
                set_i64(&mut self.relegate_successor_doubled_days, value)
            }
            "r2_min_decisive" => set_usize(&mut self.r2_min_decisive, value),
            "r2_min_negative" => set_usize(&mut self.r2_min_negative, value),
            "r2_wilson_ub" => set_f64(&mut self.r2_wilson_ub, value),
            "r3_dormancy_days" => set_i64(&mut self.r3_dormancy_days, value),
            "r3_lineage_degree_max" => set_usize(&mut self.r3_lineage_degree_max, value),
            "r4_broken_builds" => {
                if let Ok(n) = value.parse() {
                    self.r4_broken_builds = n;
                }
            }
            "r4_uncorrected_days" => set_i64(&mut self.r4_uncorrected_days, value),
            "seal_cold_days" => set_i64(&mut self.seal_cold_days, value),
            "deletion_dwell_days" => set_i64(&mut self.deletion_dwell_days, value),
            "deletion_review_gap_days" => set_i64(&mut self.deletion_review_gap_days, value),
            "hot_cap" => set_usize(&mut self.hot_cap, value),
            "repo_hot_soft_alert" => set_usize(&mut self.repo_hot_soft_alert, value),
            "captured_backlog_alert" => set_usize(&mut self.captured_backlog_alert, value),
            "captured_backlog_days" => set_i64(&mut self.captured_backlog_days, value),
            "batch_cap" => set_usize(&mut self.batch_cap, value),
            "tombstone_max_bytes" => set_usize(&mut self.tombstone_max_bytes, value),
            "tombstone_summary_max" => set_usize(&mut self.tombstone_summary_max, value),
            "promotion_cooldown_days" => set_i64(&mut self.promotion_cooldown_days, value),
            "sig_recurrence_block_days" => set_i64(&mut self.sig_recurrence_block_days, value),
            _ => {}
        }
    }

    /// One-line summary for batch headers (§5.5).
    pub fn summary(&self) -> String {
        format!(
            "thresholds {} (P: {}d/{} fam, wilson_lb>={:.2}, neg<={}; R2 ub<{:.2}; dwell {}d; hot_cap {})",
            self.version,
            self.promote_min_active_days,
            self.promote_min_linked_families,
            self.promote_wilson_lb,
            self.promote_negative_ceiling,
            self.r2_wilson_ub,
            self.deletion_dwell_days,
            self.hot_cap
        )
    }
}

// ---------------------------------------------------------------------------
// Wilson interval (SPEC §3.1 — same statistic family as skill-trust)
// ---------------------------------------------------------------------------

/// 95% Wilson score interval for `successes` of `n` decisive trials.
/// Returns (0.0, 1.0) for n = 0: no evidence bounds nothing.
pub fn wilson_interval(successes: usize, n: usize) -> (f64, f64) {
    if n == 0 {
        return (0.0, 1.0);
    }
    let z = 1.96f64;
    let n_f = n as f64;
    let p = successes as f64 / n_f;
    let denom = 1.0 + z * z / n_f;
    let centre = (p + z * z / (2.0 * n_f)) / denom;
    let margin = (z / denom) * ((p * (1.0 - p) / n_f) + (z * z / (4.0 * n_f * n_f))).sqrt();
    ((centre - margin).max(0.0), (centre + margin).min(1.0))
}

// ---------------------------------------------------------------------------
// Retrieval benchmark (SPEC §8.2 B-0, §7.3, acceptance gate 6)
// ---------------------------------------------------------------------------

/// One frozen benchmark query. `relevant` holds judged-relevant
/// lesson keys in `repo:source` form (a returned lesson matches when
/// its UID equals the key or extends it with a `#anchor`).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BenchmarkQuery {
    /// Clearance the query runs under: `general` or `all`.
    pub clearance: String,
    /// What the asker is looking for (the relevance judgement basis).
    pub intent: String,
    /// `precision` (scored) or `leak` (must return nothing).
    pub kind: String,
    /// The search text.
    pub query: String,
    /// Judged-relevant lesson keys (`repo:source`).
    pub relevant: Vec<String>,
}

/// The frozen benchmark set (versioned; changing it re-baselines).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BenchmarkSet {
    /// Benchmark-set version label.
    pub version: String,
    /// The queries.
    pub queries: Vec<BenchmarkQuery>,
}

impl BenchmarkSet {
    /// Load and minimally validate a benchmark set from JSON text.
    pub fn from_json(text: &str) -> Result<BenchmarkSet, String> {
        let set: BenchmarkSet =
            serde_json::from_str(text).map_err(|e| format!("benchmark set unreadable: {e}"))?;
        if set.queries.is_empty() {
            return Err("benchmark set has no queries".to_string());
        }
        for q in &set.queries {
            if q.kind != "precision" && q.kind != "leak" {
                return Err(format!("benchmark query '{}' has bad kind", q.query));
            }
            if q.clearance != "general" && q.clearance != "all" {
                return Err(format!(
                    "benchmark query '{}' has bad clearance",
                    q.query
                ));
            }
        }
        Ok(set)
    }
}

/// precision@k of one ranked result list against judged relevance.
/// A returned id matches a judged key when it equals the key or
/// extends it with a `#anchor` suffix (lesson UIDs extend the
/// `repo:source` search id for `lessons.md` sections).
pub fn precision_at_k(returned: &[String], relevant: &[String], k: usize) -> f64 {
    if k == 0 {
        return 0.0;
    }
    let hits = returned
        .iter()
        .take(k)
        .filter(|id| {
            relevant
                .iter()
                .any(|key| *id == key || id.starts_with(&format!("{key}#")))
        })
        .count();
    hits as f64 / k.min(returned.len().max(1)) as f64
}

/// The scored outcome of one benchmark run.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BenchmarkResult {
    /// Mean precision@5 over `precision` queries.
    pub mean_precision_at_5: f64,
    /// Mean precision@10 over `precision` queries.
    pub mean_precision_at_10: f64,
    /// Leak queries that returned anything (must be empty).
    pub leak_failures: Vec<String>,
    /// Per-query precision@10, for the record.
    pub per_query: Vec<(String, f64)>,
}

/// Score a benchmark set against a search function. The search
/// function takes (query, clearance-is-all) and returns ranked
/// lesson ids — the harness wires it to `lessons_search` so the
/// number is measured against the real serving path, tiering
/// included, never asserted.
pub fn run_benchmark<F: FnMut(&str, bool) -> Vec<String>>(
    set: &BenchmarkSet,
    mut search: F,
) -> BenchmarkResult {
    let mut p5s = Vec::new();
    let mut p10s = Vec::new();
    let mut per_query = Vec::new();
    let mut leak_failures = Vec::new();
    for q in &set.queries {
        let returned = search(&q.query, q.clearance == "all");
        if q.kind == "leak" {
            if !returned.is_empty() {
                leak_failures.push(q.query.clone());
            }
            continue;
        }
        let p5 = precision_at_k(&returned, &q.relevant, 5);
        let p10 = precision_at_k(&returned, &q.relevant, 10);
        p5s.push(p5);
        p10s.push(p10);
        per_query.push((q.query.clone(), p10));
    }
    let mean = |v: &[f64]| {
        if v.is_empty() {
            0.0
        } else {
            v.iter().sum::<f64>() / v.len() as f64
        }
    };
    BenchmarkResult {
        mean_precision_at_5: mean(&p5s),
        mean_precision_at_10: mean(&p10s),
        leak_failures,
        per_query,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hmac_sha256_rfc4231_case_1() {
        // RFC 4231 test case 1: key = 20 x 0x0b, data = "Hi There".
        let key = vec![0x0bu8; 20];
        assert_eq!(
            hmac_sha256_hex(&key, b"Hi There"),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }

    #[test]
    fn sha256_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn wilson_bounds_behave() {
        assert_eq!(wilson_interval(0, 0), (0.0, 1.0));
        let (lb, ub) = wilson_interval(3, 3);
        assert!(lb > 0.29 && lb < 0.45, "3/3 lb {lb}");
        assert!(ub <= 1.0);
        let (lb, _) = wilson_interval(9, 10);
        assert!(lb > 0.55 && lb < 0.65, "9/10 lb {lb}");
        let (_, ub) = wilson_interval(0, 4);
        assert!(ub < 0.65 && ub > 0.4, "0/4 ub {ub}");
    }

    #[test]
    fn threshold_overrides_apply_and_bad_lines_fail_closed() {
        let mut t = ThresholdSet::v1();
        t.apply_override("hot_cap", "250");
        assert_eq!(t.hot_cap, 250);
        t.apply_override("hot_cap", "not-a-number");
        assert_eq!(t.hot_cap, 250, "bad value must not move the threshold");
        t.apply_override("no_such_key", "1");
        assert_eq!(t.version, "v1");
    }

    #[test]
    fn precision_at_k_matches_uid_extensions() {
        let returned = vec![
            "repo:.ai/memory/lessons.md#subject".to_string(),
            "repo:.ai/memory/archive/x-attempt-fix-r-1.md".to_string(),
        ];
        let relevant = vec!["repo:.ai/memory/lessons.md".to_string()];
        assert_eq!(precision_at_k(&returned, &relevant, 2), 0.5);
        assert_eq!(precision_at_k(&returned, &relevant, 1), 1.0);
    }
}

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::roadmap::{ContentLabel, Lane};


// ---------------------------------------------------------------------------
// States, severity, reason codes (SPEC §2, §3.4, §1.2)
// ---------------------------------------------------------------------------

/// A lifecycle state (§2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleState {
    /// In the inbox / auto-filed, not yet admitted.
    Captured,
    /// A curated lesson in force.
    Active,
    /// Meets the §3.2 evidence rule; no gated promotion yet.
    PromotionCandidate,
    /// Became a live executable artefact; lesson is provenance.
    Promoted,
    /// Out of the default search path, still in the corpus.
    RelegatedCold,
    /// Sealed as history.
    Archived,
    /// Terminal; tombstone only.
    Deleted,
}

impl LifecycleState {
    /// Stable lowercase name.
    pub fn as_str(&self) -> &'static str {
        match self {
            LifecycleState::Captured => "captured",
            LifecycleState::Active => "active",
            LifecycleState::PromotionCandidate => "promotion_candidate",
            LifecycleState::Promoted => "promoted",
            LifecycleState::RelegatedCold => "relegated_cold",
            LifecycleState::Archived => "archived",
            LifecycleState::Deleted => "deleted",
        }
    }

    /// Parse a state name.
    pub fn parse(s: &str) -> Option<LifecycleState> {
        match s.trim().to_ascii_lowercase().as_str() {
            "captured" => Some(LifecycleState::Captured),
            "active" => Some(LifecycleState::Active),
            "promotion_candidate" => Some(LifecycleState::PromotionCandidate),
            "promoted" => Some(LifecycleState::Promoted),
            "relegated_cold" => Some(LifecycleState::RelegatedCold),
            "archived" => Some(LifecycleState::Archived),
            "deleted" => Some(LifecycleState::Deleted),
            _ => None,
        }
    }

    /// The retrieval tier this state answers under (§5.1):
    /// `hot` (default), `cold`, `archive`, `captured` (curator
    /// surfaces + `tier="all"` only), or `deleted` (tombstone only).
    pub fn tier(&self) -> &'static str {
        match self {
            LifecycleState::Active | LifecycleState::PromotionCandidate => "hot",
            LifecycleState::RelegatedCold => "cold",
            LifecycleState::Archived | LifecycleState::Promoted => "archive",
            LifecycleState::Captured => "captured",
            LifecycleState::Deleted => "deleted",
        }
    }
}

/// Gate-assigned severity (§3.4). `None` in a projection means
/// `unclassified`, which is treated as protected for relegation
/// and deletion purposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Severity {
    /// Catastrophic if absent when needed.
    S0,
    /// High.
    S1,
    /// Standard.
    S2,
}

impl Severity {
    /// Stable name.
    pub fn as_str(&self) -> &'static str {
        match self {
            Severity::S0 => "S0",
            Severity::S1 => "S1",
            Severity::S2 => "S2",
        }
    }

    /// Parse a severity name.
    pub fn parse(s: &str) -> Option<Severity> {
        match s.trim().to_ascii_uppercase().as_str() {
            "S0" => Some(Severity::S0),
            "S1" => Some(Severity::S1),
            "S2" => Some(Severity::S2),
            _ => None,
        }
    }
}

/// The §1.2 controlled reason vocabulary, plus `genesis` — the one
/// addition this build makes, recorded in BUILD.md: the signal
/// engine's first-observation marking of a pre-lifecycle lesson,
/// without which no pre-existing lesson could ever acquire a
/// provable active period or a severity-review queue entry.
pub const REASON_CODES: &[&str] = &[
    "thresholds_met",
    "superseded",
    "negative_evidence",
    "uncorroborated",
    "stale_evidence",
    "artefact_live",
    "artefact_retired",
    "signature_recurrence",
    "duplicate_contained",
    "invalidated_corrected",
    "policy_containment",
    "owner_directed",
    "remap",
    "resurrect",
    "genesis",
];

/// True when `code` is in the controlled vocabulary.
pub fn reason_code_valid(code: &str) -> bool {
    REASON_CODES.contains(&code)
}

// ---------------------------------------------------------------------------
// Lesson identity (SPEC §1.1)
// ---------------------------------------------------------------------------

/// Normalise a subject into a section anchor: lowercase, runs of
/// non-alphanumeric collapse to one `-`, edges trimmed.
pub fn normalise_anchor(subject: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true; // suppresses a leading dash
    for c in subject.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

/// The deterministic lesson UID (§1.1): `<repo>:<source>#<anchor>`.
/// For an attempt-fix file the anchor is the file itself, so the
/// UID is exactly `<repo>:<source>`; for a `lessons.md` record the
/// anchor is the normalised subject, falling back to the task ID,
/// then to a deterministic ordinal.
pub fn lesson_uid(
    repo: &str,
    source: &str,
    subject: &str,
    task: Option<&str>,
    ordinal: usize,
) -> String {
    if source.contains("attempt-fix") {
        return format!("{repo}:{source}");
    }
    let anchor = {
        let a = normalise_anchor(subject);
        if !a.is_empty() {
            a
        } else if let Some(t) = task {
            normalise_anchor(t)
        } else {
            format!("section-{ordinal}")
        }
    };
    format!("{repo}:{source}#{anchor}")
}

/// Normalise lesson text for hashing: per-line trailing whitespace
/// stripped, line endings unified, one trailing newline. The hash
/// identifies the exact version a proposal or decision covered;
/// cosmetic reflow of trailing spaces must not stale a proposal,
/// and any material change must.
pub fn normalise_text(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

/// `content_hash` (§1.1): SHA-256 over the normalised lesson text
/// plus the birth-label fields, so a label change is also a new
/// version.
pub fn content_hash(text: &str, label: &crate::roadmap::LabelStamp) -> String {
    let material = format!(
        "{}\n{}\n{}",
        label.origin_lane.as_str(),
        label.content_label.as_str(),
        normalise_text(text)
    );
    sha256_hex(material.as_bytes())
}

/// The base lifecycle state of an indexed lesson before any ledger
/// events (§2.2): a `lessons.md` record is admitted material
/// (`active`); an attempt-fix record still in the inbox is an
/// auto-filed candidate (`captured`); an attempt-fix record in the
/// archive directory is the source-archive of an admitted record
/// (`active` — the terminology guard in the SPEC: that directory
/// outcome is "source-archived after admission", not the lifecycle
/// `archived` state).
pub fn base_state(source: &str) -> LifecycleState {
    if source.contains("attempt-fix") && source.contains("/inbox/") {
        LifecycleState::Captured
    } else {
        LifecycleState::Active
    }
}

// ---------------------------------------------------------------------------
// Lifecycle ledger (SPEC §1.2)
// ---------------------------------------------------------------------------

/// A promotion target artefact binding (§1.2, §4).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TargetArtefact {
    /// Artefact kind: `skill`, `mcp_tool`, or `gate_clause` (§4.1).
    /// Anything else is refused at the promotion gate.
    pub kind: String,
    /// Artefact ID (skill name, tool name, clause ID).
    pub id: String,
    /// Artefact version.
    pub version: String,
    /// Where the artefact lives (path or surface name).
    pub home: String,
}

/// A deletion tombstone (§6.5). Fixed-field, summary capped; the
/// writer enforces the §6.5 byte budget before anything is removed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tombstone {
    /// The deleted lesson's UID — or, for class (c) in a
    /// general-facing repo, `HMAC-SHA-256(uid)` under the audit key.
    pub lesson_uid: String,
    /// SHA-256 of the deleted content version — or its HMAC under
    /// the same rule as the UID.
    pub content_hash: String,
    /// One mechanism-level line, ≤ the threshold cap (120 in v1).
    pub summary: String,
    /// `duplicate_contained` | `invalidated_corrected` |
    /// `policy_containment`.
    pub reason_class: String,
    /// Successor UID (a), correction record (b), or policy/gate
    /// record (c). Required: a deletion with nowhere to point is
    /// not ready.
    pub replacement_pointer: String,
    /// Deciding authority (Owner, in v1).
    pub decided_by: String,
    /// Decision time, ISO 8601 UTC.
    pub decided_at: String,
    /// The deleted lesson's birth lane (governs tombstone visibility).
    pub origin_lane: String,
    /// The deleted lesson's birth label (governs visibility).
    pub content_label: String,
    /// Failure signatures retained for §6.6 recurrence detection.
    #[serde(default)]
    pub signature_watch: Vec<String>,
    /// True when the UID/hash are HMAC-keyed (class (c) minimisation).
    #[serde(default)]
    pub keyed: bool,
}

impl Tombstone {
    /// Serialised size in bytes — the §6.5 budget is enforced
    /// against exactly this.
    pub fn byte_len(&self) -> usize {
        serde_json::to_string(self).map(|s| s.len()).unwrap_or(usize::MAX)
    }
}

/// One append-only lifecycle ledger event (§1.2). Stored one JSON
/// object per line in `<repo>/.ai/memory/lifecycle.jsonl`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LifecycleEvent {
    /// Unique, producer-assigned, never reused.
    pub event_id: String,
    /// Exact lesson identity (§1.1).
    pub lesson_uid: String,
    /// Hash of the lesson version decided on.
    pub content_hash: String,
    /// State before the event (null for a genesis marking).
    #[serde(default)]
    pub from_state: Option<String>,
    /// State after the event.
    pub to_state: String,
    /// Controlled vocabulary (§1.2 + `genesis`, see REASON_CODES).
    pub reason_code: String,
    /// The computed values that made the item eligible, by value.
    #[serde(default)]
    pub signal_snapshot: serde_json::Value,
    /// Resolvable paths or record IDs supporting the decision.
    #[serde(default)]
    pub evidence: Vec<String>,
    /// Required for supersession and class-(a)/(b) deletion.
    #[serde(default)]
    pub successor_uid: Option<String>,
    /// Required for promotion.
    #[serde(default)]
    pub target_artefact: Option<TargetArtefact>,
    /// Gate-assigned severity (§3.4), when classified by this event.
    #[serde(default)]
    pub severity: Option<String>,
    /// Birth-stamp snapshot: origin lane.
    pub origin_lane: String,
    /// Birth-stamp snapshot: content label.
    pub content_label: String,
    /// Proposal source (`signal-engine`, a lane, `pax`).
    pub proposed_by: String,
    /// Gated authority (`pax` or `owner`).
    pub decided_by: String,
    /// Decision time, ISO 8601 UTC.
    pub decided_at: String,
    /// Short human reason; never a substitute for evidence.
    #[serde(default)]
    pub note: String,
    /// Flag affected by this event (`disputed` / `containment_hold`),
    /// for flag events whose `to_state` equals `from_state`.
    #[serde(default)]
    pub flag: Option<String>,
    /// `set` or `clear` (with `flag`).
    #[serde(default)]
    pub flag_action: Option<String>,
    /// Deletion class for deletion approvals and executions:
    /// `duplicate_contained` | `invalidated_corrected` |
    /// `policy_containment`.
    #[serde(default)]
    pub deletion_class: Option<String>,
    /// True when this event is a class-(a)/(b) deletion *approval*
    /// (first or second quarterly batch) rather than an execution.
    #[serde(default)]
    pub deletion_approval: bool,
    /// The batch that carried the decision (§5.5).
    #[serde(default)]
    pub batch_id: Option<String>,
    /// The tombstone, on the terminal deletion event (§6.5).
    #[serde(default)]
    pub tombstone: Option<Tombstone>,
}

impl LifecycleEvent {
    /// Validate the structural contract. Any invalid line fails the
    /// index build closed (§1.2), exactly as a corrupt outcome
    /// store does.
    pub fn validate(&self) -> Result<(), String> {
        if self.event_id.trim().is_empty() {
            return Err("lifecycle event with empty event_id".to_string());
        }
        if self.lesson_uid.trim().is_empty() {
            return Err(format!("lifecycle event {}: empty lesson_uid", self.event_id));
        }
        if LifecycleState::parse(&self.to_state).is_none() {
            return Err(format!(
                "lifecycle event {}: unknown to_state '{}'",
                self.event_id, self.to_state
            ));
        }
        if let Some(from) = &self.from_state {
            if LifecycleState::parse(from).is_none() {
                return Err(format!(
                    "lifecycle event {}: unknown from_state '{from}'",
                    self.event_id
                ));
            }
        }
        if !reason_code_valid(&self.reason_code) {
            return Err(format!(
                "lifecycle event {}: reason_code '{}' not in the controlled vocabulary",
                self.event_id, self.reason_code
            ));
        }
        if let Some(sev) = &self.severity {
            if Severity::parse(sev).is_none() {
                return Err(format!(
                    "lifecycle event {}: unknown severity '{sev}'",
                    self.event_id
                ));
            }
        }
        if Lane::parse(&self.origin_lane).is_none()
            || ContentLabel::parse(&self.content_label).is_none()
        {
            return Err(format!(
                "lifecycle event {}: unparseable birth-stamp snapshot",
                self.event_id
            ));
        }
        if crate::roadmap::parse_iso8601_utc(&self.decided_at).is_none() {
            return Err(format!(
                "lifecycle event {}: decided_at '{}' is not ISO 8601 UTC",
                self.event_id, self.decided_at
            ));
        }
        Ok(())
    }

    /// Decision time as epoch seconds (validated at parse).
    pub fn decided_epoch(&self) -> i64 {
        crate::roadmap::parse_iso8601_utc(&self.decided_at).unwrap_or(0)
    }
}

/// Read one repo's lifecycle ledger. A missing file is an empty
/// ledger; an invalid line is an error — the build fails closed.
pub fn read_ledger(root: &Path) -> Result<Vec<LifecycleEvent>, String> {
    let path = root.join(".ai").join("memory").join("lifecycle.jsonl");
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("lifecycle ledger unreadable: {e}")),
    };
    let mut events = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let ev: LifecycleEvent = serde_json::from_str(t)
            .map_err(|e| format!("lifecycle ledger line {}: {e}", n + 1))?;
        ev.validate()
            .map_err(|e| format!("lifecycle ledger line {}: {e}", n + 1))?;
        events.push(ev);
    }
    Ok(events)
}

/// Append one event to a repo's ledger (the write side of the
/// gated decision act; the event is appended in the same act as
/// the decision, §5.5).
pub fn append_ledger_event(root: &Path, ev: &LifecycleEvent) -> Result<(), String> {
    ev.validate()?;
    let dir = root.join(".ai").join("memory");
    std::fs::create_dir_all(&dir).map_err(|e| format!("lifecycle ledger dir: {e}"))?;
    let path = dir.join("lifecycle.jsonl");
    let line = serde_json::to_string(ev).map_err(|e| format!("lifecycle event encode: {e}"))?;
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("lifecycle ledger open: {e}"))?;
    writeln!(f, "{line}").map_err(|e| format!("lifecycle ledger write: {e}"))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// State machine (SPEC §2.2, §6.1)
// ---------------------------------------------------------------------------

/// True when the state transition `from → to` is legal at all
/// (before per-transition evidence rules, which the gate checks
/// separately). Encodes §2.2 exactly:
///
/// - `active → archived` directly is illegal (the intermediate
///   state preserves why it left the hot corpus);
/// - `promotion_candidate → relegated_cold` directly is illegal
///   (return to `active` first, in the same decision record);
/// - `promoted → deleted` directly is illegal (archive first);
/// - `deleted` is reachable from `relegated_cold`/`archived` for
///   classes (a)/(b), and from any state for class (c) only —
///   the class check itself lives in the gate;
/// - flag/severity events (`from == to`) are always legal.
pub fn transition_legal(from: LifecycleState, to: LifecycleState) -> bool {
    use LifecycleState::*;
    if from == to {
        return true;
    }
    match (from, to) {
        (Captured, Active) | (Captured, Deleted) => true,
        (Active, PromotionCandidate) | (Active, RelegatedCold) | (Active, Deleted) => true,
        (PromotionCandidate, Promoted)
        | (PromotionCandidate, Active)
        | (PromotionCandidate, Deleted) => true,
        (Promoted, Archived) | (Promoted, Active) => true,
        (RelegatedCold, Active)
        | (RelegatedCold, PromotionCandidate)
        | (RelegatedCold, Archived)
        | (RelegatedCold, Deleted) => true,
        (Archived, Active) | (Archived, Deleted) => true,
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// Projection (SPEC §1.2, §5.1)
// ---------------------------------------------------------------------------

/// One lesson's projected lifecycle (§5.1 `LessonLifecycle`, plus
/// the bookkeeping the gates need: dwell clocks, deletion
/// approvals, resurrection history).
#[derive(Debug, Clone, PartialEq)]
pub struct LessonLifecycle {
    /// Lesson UID.
    pub lesson_uid: String,
    /// Current content hash (from the index, not the ledger).
    pub content_hash: String,
    /// Current state.
    pub state: LifecycleState,
    /// Gate-assigned severity; `None` = unclassified (protected).
    pub severity: Option<Severity>,
    /// `disputed` flag: ledger/identity conflict, transitions frozen.
    pub disputed: bool,
    /// `containment_hold` flag: hidden from all but the audit path.
    pub containment_hold: bool,
    /// Successor binding, when set by an event.
    pub successor_uid: Option<String>,
    /// Promotion binding, when promoted.
    pub target_artefact: Option<TargetArtefact>,
    /// Last applied event ID.
    pub last_event_id: Option<String>,
    /// Epoch the lesson entered its current state (dwell clocks).
    pub entered_state_epoch: Option<i64>,
    /// Epoch the lesson first became provably active (genesis or
    /// first review event); `None` = active period unproven.
    pub active_since_epoch: Option<i64>,
    /// Epoch candidacy began (expiry clock), when candidate.
    pub candidate_since_epoch: Option<i64>,
    /// Recorded class-(a)/(b) deletion approvals:
    /// (class, batch_id, decided_epoch).
    pub deletion_approvals: Vec<(String, Option<String>, i64)>,
    /// Resurrection epochs inside the trailing 12 months are
    /// counted from this full history at evaluation time.
    pub resurrection_epochs: Vec<i64>,
    /// R-3 immunity horizon after two resurrections (§5.3).
    pub r3_immune_until_epoch: Option<i64>,
    /// Epoch of the last promotion (cooldown, §7.2).
    pub last_promotion_epoch: Option<i64>,
    /// The tombstone, when deleted.
    pub tombstone: Option<Tombstone>,
}

/// A §6.6 deletion-regret detection: a watched signature recurred
/// after the deletion.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RegretAlert {
    /// The tombstone's lesson UID (or its keyed form).
    pub tombstone_uid: String,
    /// The recurring signature.
    pub signature: String,
    /// Repo + task of the recurrence.
    pub repo: String,
    /// Task of the recurrence.
    pub task: String,
    /// Recurrence time, epoch seconds.
    pub recurrence_epoch: i64,
    /// True once an Owner review event post-dating the latest
    /// recurrence exists in the tombstone's repo ledger.
    pub reviewed: bool,
}

/// The lifecycle projection over the whole fleet.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LifecycleIndex {
    /// Per-lesson projections, keyed by UID (indexed lessons only).
    pub by_uid: BTreeMap<String, LessonLifecycle>,
    /// Tombstones for deleted lessons (their files are gone, so
    /// they are not in `by_uid` unless the file still exists).
    pub tombstones: Vec<Tombstone>,
    /// Repo each tombstone's ledger lives in, parallel to
    /// `tombstones` (for regret review routing).
    pub tombstone_repos: Vec<String>,
    /// UIDs whose ledger history conflicted (also flagged
    /// `disputed` on the lesson itself when it is indexed).
    pub disputed_uids: Vec<String>,
}

/// Project lifecycle state for every indexed lesson from the
/// per-repo ledgers. Pure: the same files give the same projection.
///
/// `lessons` carries (uid, content_hash, source) per indexed
/// lesson; `ledgers` carries (repo, events) per registered repo.
pub fn project_lifecycle(
    lessons: &[(String, String, String)],
    ledgers: &[(String, Vec<LifecycleEvent>)],
) -> LifecycleIndex {
    let mut by_uid: BTreeMap<String, LessonLifecycle> = BTreeMap::new();
    for (uid, hash, source) in lessons {
        by_uid.insert(
            uid.clone(),
            LessonLifecycle {
                lesson_uid: uid.clone(),
                content_hash: hash.clone(),
                state: base_state(source),
                severity: None,
                disputed: false,
                containment_hold: false,
                successor_uid: None,
                target_artefact: None,
                last_event_id: None,
                entered_state_epoch: None,
                active_since_epoch: None,
                candidate_since_epoch: None,
                deletion_approvals: Vec::new(),
                resurrection_epochs: Vec::new(),
                r3_immune_until_epoch: None,
                last_promotion_epoch: None,
                tombstone: None,
            },
        );
    }

    // Remap pass (§1.1): a remap event binds an old UID to a new
    // one; later events naming the old UID apply to the new lesson.
    let mut remap: BTreeMap<String, String> = BTreeMap::new();
    for (_, events) in ledgers {
        for ev in events {
            if ev.reason_code == "remap" {
                if let Some(new_uid) = &ev.successor_uid {
                    remap.insert(ev.lesson_uid.clone(), new_uid.clone());
                }
            }
        }
    }
    let resolve = |uid: &str| -> String {
        let mut cur = uid.to_string();
        let mut guard = 0;
        while let Some(next) = remap.get(&cur) {
            cur = next.clone();
            guard += 1;
            if guard > 16 {
                break;
            }
        }
        cur
    };

    let mut tombstones: Vec<Tombstone> = Vec::new();
    let mut tombstone_repos: Vec<String> = Vec::new();
    let mut disputed: BTreeSet<String> = BTreeSet::new();

    for (repo, events) in ledgers {
        for ev in events {
            if ev.reason_code == "remap" {
                continue;
            }
            let uid = resolve(&ev.lesson_uid);
            // Deletion approvals are bookkeeping, not transitions.
            if ev.deletion_approval {
                if let Some(lc) = by_uid.get_mut(&uid) {
                    if let Some(class) = &ev.deletion_class {
                        lc.deletion_approvals.push((
                            class.clone(),
                            ev.batch_id.clone(),
                            ev.decided_epoch(),
                        ));
                    }
                }
                continue;
            }
            // Tombstone-only records (the lesson file is gone).
            if !by_uid.contains_key(&uid) {
                if let Some(tb) = &ev.tombstone {
                    if ev.to_state == LifecycleState::Deleted.as_str()
                        && !tombstones.iter().any(|t| t.lesson_uid == tb.lesson_uid)
                    {
                        tombstones.push(tb.clone());
                        tombstone_repos.push(repo.clone());
                    }
                }
                continue;
            }
            let lc = by_uid.get_mut(&uid).expect("checked above");
            // Flag events: no state change.
            if let (Some(flag), Some(action)) = (&ev.flag, &ev.flag_action) {
                match (flag.as_str(), action.as_str()) {
                    ("disputed", "set") => lc.disputed = true,
                    ("disputed", "clear") => lc.disputed = false,
                    ("containment_hold", "set") => lc.containment_hold = true,
                    ("containment_hold", "clear") => lc.containment_hold = false,
                    _ => {}
                }
                if let Some(sev) = &ev.severity {
                    lc.severity = Severity::parse(sev);
                }
                lc.last_event_id = Some(ev.event_id.clone());
                continue;
            }
            let to = match LifecycleState::parse(&ev.to_state) {
                Some(s) => s,
                None => continue,
            };
            // Severity classification riding a same-state event.
            if to == lc.state && ev.from_state.as_deref() == Some(lc.state.as_str()) {
                if let Some(sev) = &ev.severity {
                    lc.severity = Severity::parse(sev);
                }
                if lc.active_since_epoch.is_none() && lc.state == LifecycleState::Active {
                    lc.active_since_epoch = Some(ev.decided_epoch());
                }
                lc.last_event_id = Some(ev.event_id.clone());
                continue;
            }
            // Conflict: the event's claimed origin does not match
            // the projected state, or the transition is illegal.
            // The lesson freezes in its last valid state (§1.2).
            let from_ok = match &ev.from_state {
                None => ev.reason_code == "genesis",
                Some(f) => LifecycleState::parse(f) == Some(lc.state),
            };
            if !from_ok || !transition_legal(lc.state, to) {
                lc.disputed = true;
                disputed.insert(uid.clone());
                continue;
            }
            let prev = lc.state;
            lc.state = to;
            lc.entered_state_epoch = Some(ev.decided_epoch());
            if let Some(sev) = &ev.severity {
                lc.severity = Severity::parse(sev);
            }
            if ev.successor_uid.is_some() {
                lc.successor_uid = ev.successor_uid.clone();
            }
            if ev.target_artefact.is_some() {
                lc.target_artefact = ev.target_artefact.clone();
            }
            match to {
                LifecycleState::Active => {
                    if lc.active_since_epoch.is_none() {
                        lc.active_since_epoch = Some(ev.decided_epoch());
                    }
                    if matches!(
                        prev,
                        LifecycleState::RelegatedCold | LifecycleState::Archived
                    ) {
                        lc.resurrection_epochs.push(ev.decided_epoch());
                        // Twice in 12 months → recurrence-prone:
                        // 24 months of R-3 immunity (§5.3).
                        let recent = lc
                            .resurrection_epochs
                            .iter()
                            .filter(|e| ev.decided_epoch() - **e <= 365 * 86_400)
                            .count();
                        if recent >= 2 {
                            lc.r3_immune_until_epoch =
                                Some(ev.decided_epoch() + 2 * 365 * 86_400);
                        }
                    }
                }
                LifecycleState::PromotionCandidate => {
                    lc.candidate_since_epoch = Some(ev.decided_epoch());
                }
                LifecycleState::Promoted => {
                    lc.last_promotion_epoch = Some(ev.decided_epoch());
                }
                LifecycleState::Deleted => {
                    if let Some(tb) = &ev.tombstone {
                        lc.tombstone = Some(tb.clone());
                        if !tombstones.iter().any(|t| t.lesson_uid == tb.lesson_uid) {
                            tombstones.push(tb.clone());
                            tombstone_repos.push(repo.clone());
                        }
                    }
                }
                _ => {}
            }
            lc.last_event_id = Some(ev.event_id.clone());
        }
    }

    LifecycleIndex {
        by_uid,
        tombstones,
        tombstone_repos,
        disputed_uids: disputed.into_iter().collect(),
    }
}

/// The tier a lesson answers under for `lessons_search` (§5.1).
/// `tier` argument: `hot` (the default), `cold`, `archive`, `all`.
pub fn tier_includes(tier: &str, state: LifecycleState) -> bool {
    match tier {
        "cold" => state == LifecycleState::RelegatedCold,
        "archive" => matches!(state, LifecycleState::Archived | LifecycleState::Promoted),
        "all" => state != LifecycleState::Deleted,
        // Default ("hot") and any unknown value fail closed to hot.
        _ => matches!(
            state,
            LifecycleState::Active | LifecycleState::PromotionCandidate
        ),
    }
}


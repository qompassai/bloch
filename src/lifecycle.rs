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
use crate::server::FleetIndex;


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
    /// Every ledger event, (repo, event) in repo order — the
    /// signal engine's citation source and the batch generator's
    /// carry-over memory.
    pub events: Vec<(String, LifecycleEvent)>,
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

    let mut all_events: Vec<(String, LifecycleEvent)> = Vec::new();
    for (repo, events) in ledgers {
        for ev in events {
            all_events.push((repo.clone(), ev.clone()));
        }
    }
    LifecycleIndex {
        by_uid,
        tombstones,
        tombstone_repos,
        disputed_uids: disputed.into_iter().collect(),
        events: all_events,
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


// ---------------------------------------------------------------------------
// Signal engine (SPEC §3.1, §3.2, §3.3)
// ---------------------------------------------------------------------------

/// Whether an outcome record counts as *verified* for lifecycle
/// signals. §3.1 requires "reviewer or independent verification"
/// and states that self-reported and unverified records are
/// bookkeeping only (the D-1068 counting rule). In the outcome
/// store's ladder that is `independently_cross_checked` (a separate
/// checker re-derived the result) or `owner_judged` (the Owner
/// judged it personally). `tool_checked` — a gate the producing run
/// itself passed — and `self_reported` move nothing here; this is
/// deliberately stricter than `OutcomeRecord::lesson_eligible`.
pub fn outcome_verified(rec: &crate::outcome::OutcomeRecord) -> bool {
    matches!(
        rec.verification,
        crate::outcome::VerificationStrength::IndependentlyCrossChecked
            | crate::outcome::VerificationStrength::OwnerJudged
    )
}

/// The §3.1 signals for one lesson, computed from the index at a
/// stated `now` (the computation is a pure function of the index +
/// now, so tests and rebuilds agree). Signals are corroboration,
/// never causation (§7.2), and are labelled as such in reports.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LessonSignals {
    /// Days provably active (genesis / first review → now);
    /// `None` = active period unproven (no lifecycle event yet).
    pub active_days: Option<i64>,
    /// Distinct linked application families (§3.1).
    pub linked_families: usize,
    /// Distinct repos among linked families.
    pub linked_repos: usize,
    /// Distinct linked families with a verified green outcome.
    pub verified_success_families: usize,
    /// Distinct repos among verified success families.
    pub success_repos: usize,
    /// Largest verified-success family count in any one repo.
    pub success_single_repo_max: usize,
    /// Distinct linked families with a verified negative outcome.
    pub verified_negative_families: usize,
    /// Success + negative verified families.
    pub decisive_families: usize,
    /// Wilson lower bound over verified decisive families.
    pub wilson_lb: f64,
    /// Wilson upper bound over verified decisive families.
    pub wilson_ub: f64,
    /// Distinct later families where a joined signature recurred.
    pub signature_recurrence_families: usize,
    /// Epoch of the most recent recurrence (any joined signature).
    pub last_recurrence_epoch: Option<i64>,
    /// Distinct structural neighbours (tasks, signatures, joining
    /// outcomes, derived lessons); duplicates do not inflate.
    pub lineage_degree: usize,
    /// Distinct tasks among verified success families.
    pub distinct_success_tasks: usize,
    /// Resolvable gate/artefact/lifecycle references naming the UID.
    pub explicit_citations: usize,
    /// Latest verified success, citation, or recurrence epoch.
    pub last_corroborated_epoch: Option<i64>,
    /// Every path-shaped evidence reference still resolves.
    pub evidence_resolves: bool,
    /// True when nothing corroborates the lesson (the honest
    /// label — never "unused": bloch keeps no retrieval log, §3.1).
    pub uncorroborated: bool,
    /// Epoch of the latest ledger event for this lesson (the
    /// recorded-review proxy for "last material correction" —
    /// content edits emit no ledger events by the §0.7 no-capture-
    /// burden rule, and the batch surfaces this proxy by name).
    pub last_review_epoch: Option<i64>,
    /// Verified negative families recorded after `last_review_epoch`.
    pub negatives_after_review: usize,
    /// Verified success families recorded after `last_review_epoch`.
    pub successes_after_review: usize,
    /// The actor contributing the largest share of this lesson's
    /// counted families, with its share (§7.2 gaming audit: a
    /// single actor over 20% is flagged in the batch).
    pub top_contributor: Option<(String, usize, usize)>,
}

impl LessonSignals {
    /// The signal snapshot as stored in ledger events / batches —
    /// by value, never by reference to a mutable report (§1.2).
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }
}

/// Compute the §3.1 signals for the lesson at `lesson_idx`.
pub fn compute_signals(index: &FleetIndex, lesson_idx: usize, now_epoch: i64) -> LessonSignals {
    let lesson = &index.lessons[lesson_idx];
    let lc = index.lifecycle.by_uid.get(&lesson.uid);
    let lineage = &index.lineage;

    let tasks: BTreeSet<String> = lineage
        .lesson_tasks
        .iter()
        .filter(|(i, _)| *i == lesson_idx)
        .map(|(_, t)| t.clone())
        .collect();
    let signatures: BTreeSet<String> = lineage
        .lesson_signatures
        .iter()
        .filter(|(i, _, _)| *i == lesson_idx)
        .map(|(_, s, _)| s.clone())
        .collect();

    // Joined outcomes: outcome→task joins a lesson task (the
    // round-2 join; an outcome without the task field is unjoined
    // by construction and contributes nothing).
    let joined_outcomes: Vec<usize> = lineage
        .outcome_tasks
        .iter()
        .filter(|(_, t)| tasks.contains(t))
        .map(|(i, _)| *i)
        .collect();

    // Families: outcome families keyed by outcome id (repo
    // attributed to the joined lesson's repo — the application
    // context the store records), signature families keyed by
    // (repo, task), and the lesson's own attempt family.
    let mut family_keys: BTreeSet<String> = BTreeSet::new();
    let mut family_repos: BTreeSet<String> = BTreeSet::new();
    for oi in &joined_outcomes {
        family_keys.insert(format!("outcome:{}", index.outcomes[*oi].outcome_id));
        family_repos.insert(lesson.repo.clone());
    }
    let sig_families: BTreeSet<(String, String)> = index
        .attempt_fails
        .iter()
        .filter(|f| signatures.contains(&f.signature))
        .map(|f| (f.repo.clone(), f.task.clone()))
        .collect();
    for (repo, task) in &sig_families {
        family_keys.insert(format!("sig:{repo}:{task}"));
        family_repos.insert(repo.clone());
    }
    if !tasks.is_empty()
        && index
            .attempt_fails
            .iter()
            .any(|f| f.repo == lesson.repo && tasks.contains(&f.task))
    {
        family_keys.insert(format!("attempts:{}:{}", lesson.repo, lesson.task_key()));
        family_repos.insert(lesson.repo.clone());
    }

    // Verified outcome families.
    let last_review_epoch = lc.and_then(|l| {
        index
            .lifecycle
            .events
            .iter()
            .filter(|(_, e)| e.lesson_uid == lesson.uid)
            .map(|(_, e)| e.decided_epoch())
            .max()
    });
    let mut success_outcomes: Vec<usize> = Vec::new();
    let mut negative_outcomes: Vec<usize> = Vec::new();
    for oi in &joined_outcomes {
        let rec = &index.outcomes[*oi];
        if !outcome_verified(rec) {
            continue;
        }
        match rec.result {
            crate::outcome::OutcomeResult::Ok => success_outcomes.push(*oi),
            crate::outcome::OutcomeResult::Failed
            | crate::outcome::OutcomeResult::Abandoned => negative_outcomes.push(*oi),
        }
    }
    // A verified outcome on task T also credits signature families
    // (R, T) joined to this lesson: the same mechanism succeeding
    // in another repo is the cross-repo evidence P-2 wants.
    let success_tasks: BTreeSet<String> = success_outcomes
        .iter()
        .filter_map(|oi| index.outcomes[*oi].task.clone())
        .collect();
    let mut success_family_keys: BTreeSet<String> = BTreeSet::new();
    let mut success_repos_set: BTreeSet<String> = BTreeSet::new();
    let mut per_repo_success: BTreeMap<String, usize> = BTreeMap::new();
    for oi in &success_outcomes {
        success_family_keys.insert(format!("outcome:{}", index.outcomes[*oi].outcome_id));
        success_repos_set.insert(lesson.repo.clone());
        *per_repo_success.entry(lesson.repo.clone()).or_default() += 1;
    }
    for (repo, task) in &sig_families {
        if success_tasks.contains(task) {
            success_family_keys.insert(format!("sig:{repo}:{task}"));
            success_repos_set.insert(repo.clone());
            *per_repo_success.entry(repo.clone()).or_default() += 1;
        }
    }
    let verified_success_families = success_family_keys.len();
    let verified_negative_families = negative_outcomes.len();
    let decisive = verified_success_families + verified_negative_families;
    let (wilson_lb, wilson_ub) = wilson_interval(verified_success_families, decisive);

    // Recurrence: distinct signature families after the earliest
    // one (the originating incident is not a recurrence).
    let mut recurrence_families = 0usize;
    let mut last_recurrence_epoch: Option<i64> = None;
    if !sig_families.is_empty() {
        let origin = index
            .attempt_fails
            .iter()
            .filter(|f| signatures.contains(&f.signature))
            .map(|f| (f.ts_epoch, f.repo.clone(), f.task.clone()))
            .min();
        for (repo, task) in &sig_families {
            let fam_ts = index
                .attempt_fails
                .iter()
                .filter(|f| {
                    signatures.contains(&f.signature) && &f.repo == repo && &f.task == task
                })
                .map(|f| f.ts_epoch)
                .max()
                .unwrap_or(0);
            last_recurrence_epoch = Some(match last_recurrence_epoch {
                Some(e) => e.max(fam_ts),
                None => fam_ts,
            });
            match &origin {
                Some((_, orepo, otask)) if orepo == repo && otask == task => {}
                _ => recurrence_families += 1,
            }
        }
    }

    // Lineage degree: distinct structural neighbours.
    let mut neighbours: BTreeSet<String> = BTreeSet::new();
    for t in &tasks {
        neighbours.insert(format!("task:{t}"));
    }
    for s in &signatures {
        neighbours.insert(format!("sig:{s}"));
    }
    for oi in &joined_outcomes {
        neighbours.insert(format!("outcome:{}", index.outcomes[*oi].outcome_id));
    }
    for (i, t) in &lineage.lesson_tasks {
        if *i != lesson_idx && tasks.contains(t) {
            neighbours.insert(format!("lesson:{}", index.lessons[*i].uid));
        }
    }
    for (i, s, _) in &lineage.lesson_signatures {
        if *i != lesson_idx && signatures.contains(s) {
            neighbours.insert(format!("lesson:{}", index.lessons[*i].uid));
        }
    }

    // Citations: gate decisions naming this UID (signal-engine
    // markings are not citations) + successor references to it.
    let mut explicit_citations = 0usize;
    let mut citation_epoch: Option<i64> = None;
    for (_, ev) in &index.lifecycle.events {
        let cites = (ev.lesson_uid == lesson.uid && ev.decided_by != "signal-engine")
            || ev.successor_uid.as_deref() == Some(lesson.uid.as_str());
        if cites {
            explicit_citations += 1;
            citation_epoch = Some(match citation_epoch {
                Some(e) => e.max(ev.decided_epoch()),
                None => ev.decided_epoch(),
            });
        }
    }

    let success_epoch = success_outcomes
        .iter()
        .map(|oi| index.outcomes[*oi].recorded_at_epoch)
        .max();
    let last_corroborated_epoch = [success_epoch, citation_epoch, last_recurrence_epoch]
        .into_iter()
        .flatten()
        .max();

    let negatives_after_review = negative_outcomes
        .iter()
        .filter(|oi| {
            last_review_epoch
                .map(|r| index.outcomes[**oi].recorded_at_epoch > r)
                .unwrap_or(true)
        })
        .count();
    let successes_after_review = success_outcomes
        .iter()
        .filter(|oi| {
            last_review_epoch
                .map(|r| index.outcomes[**oi].recorded_at_epoch > r)
                .unwrap_or(false)
        })
        .count();

    // Gaming audit (§7.2): the largest single contributor of
    // counted (verified decisive) families, by outcome server.
    let mut by_server: BTreeMap<String, usize> = BTreeMap::new();
    for oi in success_outcomes.iter().chain(negative_outcomes.iter()) {
        *by_server.entry(index.outcomes[*oi].server.clone()).or_default() += 1;
    }
    let top_contributor = by_server
        .into_iter()
        .max_by_key(|(_, n)| *n)
        .map(|(server, n)| (server, n, decisive));

    LessonSignals {
        active_days: lc
            .and_then(|l| l.active_since_epoch)
            .map(|since| (now_epoch - since) / 86_400),
        linked_families: family_keys.len(),
        linked_repos: family_repos.len(),
        verified_success_families,
        success_repos: success_repos_set.len(),
        success_single_repo_max: per_repo_success.values().copied().max().unwrap_or(0),
        verified_negative_families,
        decisive_families: decisive,
        wilson_lb,
        wilson_ub,
        signature_recurrence_families: recurrence_families,
        last_recurrence_epoch,
        lineage_degree: neighbours.len(),
        distinct_success_tasks: success_tasks.len(),
        explicit_citations,
        last_corroborated_epoch,
        evidence_resolves: evidence_resolves(index, lesson_idx),
        uncorroborated: last_corroborated_epoch.is_none(),
        last_review_epoch,
        negatives_after_review,
        successes_after_review,
        top_contributor,
    }
}

/// Whether every path-shaped reference in the lesson's evidence
/// still resolves (§3.1 `evidence_resolves`). Evidence here is the
/// birth-label evidence string; tokens that look like repo-relative
/// paths (contain `/`, no scheme) are checked against the repo
/// root. Non-path evidence (a review's name and date) has nothing
/// to resolve and does not fail the check.
pub fn evidence_resolves(index: &FleetIndex, lesson_idx: usize) -> bool {
    let lesson = &index.lessons[lesson_idx];
    let root = match index.repo(&lesson.repo) {
        Some(r) => r.root.clone(),
        None => return false,
    };
    for tok in lesson.label.evidence.split_whitespace() {
        let t = tok.trim_matches(|c: char| ",;()[]{}\"'".contains(c));
        if t.contains('/') && !t.contains("://") && !t.starts_with('/') {
            if !root.join(t).exists() {
                return false;
            }
        }
    }
    true
}

/// One conjunct's verdict in an eligibility evaluation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Conjunct {
    /// Rule ID (`P-1`…`P-6`, `R-1`…).
    pub id: String,
    /// Whether the conjunct is met.
    pub met: bool,
    /// The measured values behind the verdict.
    pub detail: String,
}

/// The mechanical promotion conjuncts P-1…P-4 (§3.2). P-5
/// (executable generality) and P-6 (target readiness) are human /
/// decision-time acts: they are returned unmet with the detail
/// naming what the decider must supply, so a caller can never
/// mistake mechanical eligibility for candidacy.
pub fn promotion_conjuncts(signals: &LessonSignals, th: &ThresholdSet) -> Vec<Conjunct> {
    let p1 = match signals.active_days {
        Some(days) => Conjunct {
            id: "P-1".to_string(),
            met: days >= th.promote_min_active_days
                && signals.linked_families >= th.promote_min_linked_families,
            detail: format!(
                "active {days}d (need {}d), linked families {} (need {})",
                th.promote_min_active_days,
                signals.linked_families,
                th.promote_min_linked_families
            ),
        },
        None => Conjunct {
            id: "P-1".to_string(),
            met: false,
            detail: "active period unproven: no genesis or review event in the ledger"
                .to_string(),
        },
    };
    let cross_repo = signals.verified_success_families >= th.promote_min_success_families
        && signals.success_repos >= th.promote_success_min_repos;
    let single_repo = signals.success_single_repo_max >= th.promote_success_single_repo_families;
    let p2 = Conjunct {
        id: "P-2".to_string(),
        met: (cross_repo || single_repo) && signals.wilson_lb >= th.promote_wilson_lb,
        detail: format!(
            "verified success families {} across {} repos (need {} in {} repos, or {} in one); wilson_lb {:.3} (need {:.2})",
            signals.verified_success_families,
            signals.success_repos,
            th.promote_min_success_families,
            th.promote_success_min_repos,
            th.promote_success_single_repo_families,
            signals.wilson_lb,
            th.promote_wilson_lb
        ),
    };
    let p3 = Conjunct {
        id: "P-3".to_string(),
        met: signals.signature_recurrence_families >= th.promote_recurrence_families
            || signals.lineage_degree >= th.promote_lineage_degree
            || signals.distinct_success_tasks >= th.promote_distinct_tasks,
        detail: format!(
            "recurrence families {} (need {}), lineage degree {} (need {}), distinct success tasks {} (need {})",
            signals.signature_recurrence_families,
            th.promote_recurrence_families,
            signals.lineage_degree,
            th.promote_lineage_degree,
            signals.distinct_success_tasks,
            th.promote_distinct_tasks
        ),
    };
    let p4 = Conjunct {
        id: "P-4".to_string(),
        met: signals.verified_negative_families <= th.promote_negative_ceiling
            && signals.negatives_after_review == 0,
        detail: format!(
            "verified negative families {} (ceiling {}), {} after the last recorded review",
            signals.verified_negative_families,
            th.promote_negative_ceiling,
            signals.negatives_after_review
        ),
    };
    let p5 = Conjunct {
        id: "P-5".to_string(),
        met: false,
        detail: "executable generality is a gate-reviewer confirmation, supplied at decision time".to_string(),
    };
    let p6 = Conjunct {
        id: "P-6".to_string(),
        met: false,
        detail: "a §4 target class must be named at decision time".to_string(),
    };
    vec![p1, p2, p3, p4, p5, p6]
}

/// True when the mechanical promotion conjuncts (P-1…P-4) all hold.
pub fn promotion_mechanically_eligible(signals: &LessonSignals, th: &ThresholdSet) -> bool {
    promotion_conjuncts(signals, th)[..4].iter().all(|c| c.met)
}

/// The relegation grounds R-1…R-4 (§3.3) as mechanical verdicts.
/// R-5 (duplicate cluster) is a reviewer judgement with no
/// mechanical form in v1 and is never emitted here.
pub fn relegation_grounds(
    index: &FleetIndex,
    lesson_idx: usize,
    signals: &LessonSignals,
    th: &ThresholdSet,
    now_epoch: i64,
) -> Vec<Conjunct> {
    let lesson = &index.lessons[lesson_idx];
    let lc = index.lifecycle.by_uid.get(&lesson.uid);
    let mut out = Vec::new();

    // R-1 supersession: a named successor that is healthy. The
    // claim-by-claim coverage attestation is a decision-time act;
    // the ground reports eligibility pending that attestation.
    let r1 = match lc.and_then(|l| l.successor_uid.clone()) {
        Some(succ_uid) => {
            match index.lessons.iter().position(|l| l.uid == succ_uid) {
                Some(si) => {
                    let succ_lc = index.lifecycle.by_uid.get(&succ_uid);
                    let succ_signals = compute_signals(index, si, now_epoch);
                    let live_days = succ_lc
                        .and_then(|l| l.active_since_epoch)
                        .map(|s| (now_epoch - s) / 86_400)
                        .unwrap_or(0);
                    let doubled = matches!(
                        lc.and_then(|l| l.severity),
                        Some(Severity::S0) | Some(Severity::S1)
                    );
                    let (need_days, health) = if doubled {
                        (
                            th.relegate_successor_doubled_days,
                            live_days >= th.relegate_successor_doubled_days
                                && succ_signals.verified_success_families
                                    >= th.relegate_successor_min_families,
                        )
                    } else {
                        (
                            th.relegate_successor_min_days,
                            live_days >= th.relegate_successor_min_days
                                || succ_signals.verified_success_families
                                    >= th.relegate_successor_min_families,
                        )
                    };
                    Conjunct {
                        id: "R-1".to_string(),
                        met: health,
                        detail: format!(
                            "successor {succ_uid} live {live_days}d (need {need_days}d{}) with {} verified success families (need {}); claim-by-claim coverage attested at decision time",
                            if doubled { " and" } else { " or" },
                            succ_signals.verified_success_families,
                            th.relegate_successor_min_families
                        ),
                    }
                }
                None => Conjunct {
                    id: "R-1".to_string(),
                    met: false,
                    detail: format!("successor {succ_uid} is not an indexed lesson"),
                },
            }
        }
        None => Conjunct {
            id: "R-1".to_string(),
            met: false,
            detail: "no successor named".to_string(),
        },
    };
    out.push(r1);

    // R-2 negative accumulation.
    out.push(Conjunct {
        id: "R-2".to_string(),
        met: signals.decisive_families >= th.r2_min_decisive
            && signals.verified_negative_families >= th.r2_min_negative
            && signals.successes_after_review == 0
            && signals.wilson_ub < th.r2_wilson_ub,
        detail: format!(
            "decisive {} (need {}), verified negatives {} (need {}), successes since review {}, wilson_ub {:.3} (need < {:.2})",
            signals.decisive_families,
            th.r2_min_decisive,
            signals.verified_negative_families,
            th.r2_min_negative,
            signals.successes_after_review,
            signals.wilson_ub,
            th.r2_wilson_ub
        ),
    });

    // R-3 uncorroborated dormancy (relegation-only, forever barred
    // as a deletion ground, §6.4).
    let quiet = signals
        .last_corroborated_epoch
        .map(|e| now_epoch - e >= th.r3_dormancy_days * 86_400)
        .unwrap_or(true);
    let sole = sole_coverage(index, lesson_idx);
    out.push(Conjunct {
        id: "R-3".to_string(),
        met: signals.active_days.map(|d| d >= th.r3_dormancy_days).unwrap_or(false)
            && quiet
            && signals.lineage_degree <= th.r3_lineage_degree_max
            && !sole,
        detail: format!(
            "active {:?}d (need {}d), corroboration quiet {quiet}, lineage degree {} (max {}), sole coverage {sole}; label is 'uncorroborated', never 'unused'",
            signals.active_days,
            th.r3_dormancy_days,
            signals.lineage_degree,
            th.r3_lineage_degree_max
        ),
    });

    // R-4 stale or broken evidence. The two-consecutive-builds and
    // 180-day conditions are enforced at decision time from the
    // proposal history; the ground fires on broken evidence now.
    out.push(Conjunct {
        id: "R-4".to_string(),
        met: !signals.evidence_resolves,
        detail: "evidence references do not all resolve (2-build + 180-day conditions checked at decision time)".to_string(),
    });

    out
}

/// True when no other lesson shares any task or signature with
/// this one (sole standing coverage, §3.3 hard block input).
pub fn sole_coverage(index: &FleetIndex, lesson_idx: usize) -> bool {
    let lineage = &index.lineage;
    let tasks: BTreeSet<&String> = lineage
        .lesson_tasks
        .iter()
        .filter(|(i, _)| *i == lesson_idx)
        .map(|(_, t)| t)
        .collect();
    let sigs: BTreeSet<&String> = lineage
        .lesson_signatures
        .iter()
        .filter(|(i, _, _)| *i == lesson_idx)
        .map(|(_, s, _)| s)
        .collect();
    if tasks.is_empty() && sigs.is_empty() {
        return false; // covers nothing structurally: not sole coverage of anything
    }
    let shared_task = lineage
        .lesson_tasks
        .iter()
        .any(|(i, t)| *i != lesson_idx && tasks.contains(t));
    let shared_sig = lineage
        .lesson_signatures
        .iter()
        .any(|(i, s, _)| *i != lesson_idx && sigs.contains(s));
    !shared_task && !shared_sig
}

/// The §3.3 hard blocks to relegation, as named strings (empty =
/// no block). Severity and authority consequences are the gate's
/// to apply; the blocks themselves are mechanical.
pub fn relegation_blocks(
    index: &FleetIndex,
    lesson_idx: usize,
    signals: &LessonSignals,
    th: &ThresholdSet,
    now_epoch: i64,
) -> Vec<String> {
    let lesson = &index.lessons[lesson_idx];
    let lc = match index.lifecycle.by_uid.get(&lesson.uid) {
        Some(l) => l,
        None => return vec!["no lifecycle projection".to_string()],
    };
    let mut blocks = Vec::new();
    if lc.disputed {
        blocks.push("lesson is disputed (open contradiction review)".to_string());
    }
    if lc.state == LifecycleState::Promoted {
        blocks.push("lesson is the provenance of a live promoted artefact".to_string());
    }
    if lc.severity.is_none() {
        blocks.push("severity unclassified: classification is required before relegation".to_string());
    }
    if matches!(lc.severity, Some(Severity::S0))
        && sole_coverage(index, lesson_idx)
    {
        blocks.push("S0 lesson with sole signature coverage".to_string());
    }
    if let Some(last) = signals.last_recurrence_epoch {
        if now_epoch - last < th.sig_recurrence_block_days * 86_400 {
            blocks.push("signature recurred within the last 180 days".to_string());
        }
    }
    if let Some(until) = lc.r3_immune_until_epoch {
        if now_epoch < until {
            blocks.push("recurrence-prone: R-3 immunity in force (§5.3)".to_string());
        }
    }
    blocks
}

// ---------------------------------------------------------------------------
// Containment (SPEC §6.3(a)) — shared by the batch pre-check and
// the deletion gate
// ---------------------------------------------------------------------------

/// The verdict of a class-(a) containment check between a lesson
/// proposed for deletion and the retained item.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum ContainmentVerdict {
    /// The deleted lesson's normalised text survives verbatim in
    /// the retained item (equal, or a strict subset with no
    /// additional operative claim — the subset test is textual,
    /// and the claim-level mapping is the proposer's evidence).
    Contained,
    /// Similar but not contained: a merge/supersession matter
    /// under R-1/R-5, never a class-(a) deletion (§6.3).
    NearDuplicate {
        /// Token Jaccard overlap of the two normalised texts.
        overlap: f64,
    },
    /// Neither contained nor similar: containment not demonstrated.
    NotContained,
}

/// Compare two lesson texts for §6.3(a) containment.
pub fn containment_check(deleted_text: &str, retained_text: &str) -> ContainmentVerdict {
    let d = normalise_text(deleted_text);
    let r = normalise_text(retained_text);
    let d_trim = d.trim();
    if !d_trim.is_empty() && r.trim() == d_trim || r.contains(d_trim) && !d_trim.is_empty() {
        return ContainmentVerdict::Contained;
    }
    let dtoks: BTreeSet<String> = d
        .split_whitespace()
        .map(|t| t.to_ascii_lowercase())
        .collect();
    let rtoks: BTreeSet<String> = r
        .split_whitespace()
        .map(|t| t.to_ascii_lowercase())
        .collect();
    let inter = dtoks.intersection(&rtoks).count() as f64;
    let union = dtoks.union(&rtoks).count() as f64;
    let overlap = if union > 0.0 { inter / union } else { 0.0 };
    if overlap >= 0.5 {
        ContainmentVerdict::NearDuplicate { overlap }
    } else {
        ContainmentVerdict::NotContained
    }
}

// ---------------------------------------------------------------------------
// Proposal batch (SPEC §5.5)
// ---------------------------------------------------------------------------

/// One decision item in a proposal batch (the §5.5 shape).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatchItem {
    /// Lesson UID.
    pub lesson_uid: String,
    /// State at batch generation.
    pub current_state: String,
    /// Proposed state (`deleted` items are quarterly review items).
    pub proposed_state: String,
    /// Severity name, when classified.
    pub severity: Option<String>,
    /// Birth lane snapshot.
    pub origin_lane: String,
    /// Birth label snapshot.
    pub content_label: String,
    /// Content hash the proposal binds to (§1.1 staleness rule).
    pub content_hash: String,
    /// Grounds with their measured values.
    pub ground: Vec<Conjunct>,
    /// Resolvable evidence references.
    pub evidence: Vec<String>,
    /// Successor UID or target description, when applicable.
    pub successor_or_target: Option<String>,
    /// One line: the risk if decided wrongly.
    pub risk: String,
    /// approve / reject / defer, with reason.
    pub recommendation: String,
    /// True when this item was carried over undecided (§5.5).
    #[serde(default)]
    pub carried_over: bool,
}

impl BatchItem {
    /// Attach nothing — signals ride in the ledger event at
    /// decision time, not in the batch item (kept as a no-op seam
    /// so item construction stays uniform).
    fn with_signals(self, _signals: &LessonSignals) -> BatchItem {
        self
    }
}

/// A generated proposal batch: header + capped decision items.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BatchReport {
    /// Batch ID.
    pub batch_id: String,
    /// `monthly` or `quarterly`.
    pub cadence: String,
    /// Generation time, ISO 8601 UTC.
    pub generated_at: String,
    /// Generation epoch (carry-over comparisons).
    pub generated_epoch: i64,
    /// Threshold-set summary line.
    pub threshold_summary: String,
    /// Corpus counts by state (over the generating caller's
    /// visible set when filtered — see the server tool).
    pub counts_by_state: BTreeMap<String, usize>,
    /// Hot corpus size (active + promotion_candidate).
    pub hot_count: usize,
    /// Hot cap (proposal trigger).
    pub hot_cap: usize,
    /// Governor / health warnings for the header (§7).
    pub warnings: Vec<String>,
    /// Active `disputed` / `containment_hold` flags, by UID.
    pub flags: Vec<String>,
    /// Lessons with no lifecycle event yet (genesis queue).
    pub unmarked_lessons: Vec<String>,
    /// Decision items (≤ batch_cap).
    pub items: Vec<BatchItem>,
    /// Items that did not fit the cap (they roll to the next batch).
    pub overflow: usize,
    /// Items carried over undecided from prior batches.
    pub carried_over: usize,
    /// Grounds met but hard-blocked (§3.3): (uid, blocks). Not
    /// decision items — named so the block is visible, not silent.
    pub blocked: Vec<(String, Vec<String>)>,
}

impl BatchReport {
    /// The Markdown decision file (§5.5 exact item shape).
    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "# Lifecycle decision batch {} ({})\n\n",
            self.batch_id, self.cadence
        ));
        out.push_str(&format!("- generated: {}\n", self.generated_at));
        out.push_str(&format!("- {}\n", self.threshold_summary));
        let counts: Vec<String> = self
            .counts_by_state
            .iter()
            .map(|(k, v)| format!("{k} {v}"))
            .collect();
        out.push_str(&format!(
            "- corpus: hot {} / cap {}; by state: {}\n",
            self.hot_count,
            self.hot_cap,
            counts.join(", ")
        ));
        out.push_str(&format!(
            "- carried over undecided: {}\n",
            self.carried_over
        ));
        if !self.flags.is_empty() {
            out.push_str(&format!("- flags: {}\n", self.flags.join("; ")));
        }
        for w in &self.warnings {
            out.push_str(&format!("- warning: {w}\n"));
        }
        if self.overflow > 0 {
            out.push_str(&format!(
                "- overflow: {} items roll to the next batch\n",
                self.overflow
            ));
        }
        out.push('\n');
        for item in &self.items {
            out.push_str(&format!(
                "[ ] {}  {} → {}\n",
                item.lesson_uid, item.current_state, item.proposed_state
            ));
            out.push_str(&format!(
                "    content_hash: {}   severity: {}   label: {}/{}\n",
                item.content_hash,
                item.severity.as_deref().unwrap_or("unclassified"),
                item.origin_lane,
                item.content_label
            ));
            let grounds: Vec<String> = item
                .ground
                .iter()
                .map(|g| format!("{}: {}", g.id, g.detail))
                .collect();
            out.push_str(&format!("    Ground: {}\n", grounds.join("; ")));
            out.push_str(&format!(
                "    Evidence: {}\n",
                if item.evidence.is_empty() {
                    "none recorded".to_string()
                } else {
                    item.evidence.join(", ")
                }
            ));
            out.push_str(&format!(
                "    Successor or target: {}\n",
                item.successor_or_target.as_deref().unwrap_or("none")
            ));
            out.push_str(&format!("    Risk if decided wrongly: {}\n", item.risk));
            out.push_str(&format!("    Recommendation: {}\n\n", item.recommendation));
        }
        if !self.blocked.is_empty() {
            out.push_str("## Blocked (grounds met, hard block applies — not decision items)\n\n");
            for (uid, blocks) in &self.blocked {
                out.push_str(&format!("- {uid}: {}\n", blocks.join("; ")));
            }
        }
        out
    }

    /// The structured form (the tool output; also the persisted
    /// batch file the next batch reads for carry-over).
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }
}

fn severity_rank(sev: Option<Severity>) -> u8 {
    match sev {
        Some(Severity::S0) => 0,
        Some(Severity::S1) => 1,
        Some(Severity::S2) => 2,
        None => 3,
    }
}

/// Generate a proposal batch (§5.5). Pure over the index: the
/// same files at the same `now` give the same batch. The system
/// proposes; nothing here performs a transition.
pub fn generate_batch(
    index: &FleetIndex,
    th: &ThresholdSet,
    now_epoch: i64,
    batch_id: &str,
    cadence: &str,
    carried_over: Vec<BatchItem>,
) -> BatchReport {
    let mut counts_by_state: BTreeMap<String, usize> = BTreeMap::new();
    let mut flags: Vec<String> = Vec::new();
    let mut unmarked: Vec<String> = Vec::new();
    let mut items: Vec<BatchItem> = Vec::new();
    let mut blocked: Vec<(String, Vec<String>)> = Vec::new();
    let quarterly = cadence == "quarterly";

    let mk_item = |lesson: &crate::server::LessonEntry,
                   lc: &LessonLifecycle,
                   proposed: &str,
                   ground: Vec<Conjunct>,
                   successor_or_target: Option<String>,
                   risk: &str,
                   recommendation: &str,
                   signals: &LessonSignals|
     -> BatchItem {
        BatchItem {
            lesson_uid: lesson.uid.clone(),
            current_state: lc.state.as_str().to_string(),
            proposed_state: proposed.to_string(),
            severity: lc.severity.map(|s| s.as_str().to_string()),
            origin_lane: lesson.label.origin_lane.as_str().to_string(),
            content_label: lesson.label.content_label.as_str().to_string(),
            content_hash: lesson.content_hash.clone(),
            ground,
            evidence: vec![lesson.source.clone()],
            successor_or_target,
            risk: risk.to_string(),
            recommendation: recommendation.to_string(),
            carried_over: false,
        }
        .with_signals(signals)
    };

    for (idx, lesson) in index.lessons.iter().enumerate() {
        let lc = match index.lifecycle.by_uid.get(&lesson.uid) {
            Some(l) => l,
            None => continue,
        };
        *counts_by_state.entry(lc.state.as_str().to_string()).or_default() += 1;
        if lc.disputed {
            flags.push(format!("{}: disputed", lesson.uid));
        }
        if lc.containment_hold {
            flags.push(format!("{}: containment_hold", lesson.uid));
        }
        if lc.state == LifecycleState::Deleted {
            continue;
        }
        let signals = compute_signals(index, idx, now_epoch);
        let has_events = index
            .lifecycle
            .events
            .iter()
            .any(|(_, e)| e.lesson_uid == lesson.uid);
        if !has_events {
            unmarked.push(lesson.uid.clone());
            items.push(mk_item(
                lesson,
                lc,
                lc.state.as_str(),
                vec![Conjunct {
                    id: "genesis".to_string(),
                    met: true,
                    detail: "first lifecycle observation: starts the provable active clock and the severity-review queue".to_string(),
                }],
                None,
                "marking is visibility-neutral; the risk is leaving the lesson unmarked and unmeasurable",
                "approve — record the genesis marking and classify severity",
                &signals,
            ));
            continue;
        }
        match lc.state {
            LifecycleState::Active => {
                if promotion_mechanically_eligible(&signals, th) {
                    items.push(mk_item(
                        lesson,
                        lc,
                        "promotion_candidate",
                        promotion_conjuncts(&signals, th)[..4].to_vec(),
                        None,
                        "codifying a one-off or a local habit as estate machinery",
                        "approve candidacy if the decider can also confirm P-5 generality and name a P-6 target",
                        &signals,
                    ));
                }
                let grounds: Vec<Conjunct> = relegation_grounds(index, idx, &signals, th, now_epoch)
                    .into_iter()
                    .filter(|g| g.met)
                    .collect();
                if !grounds.is_empty() {
                    let blocks = relegation_blocks(index, idx, &signals, th, now_epoch);
                    if blocks.is_empty() {
                        items.push(mk_item(
                            lesson,
                            lc,
                            "relegated_cold",
                            grounds,
                            lc.successor_uid.clone(),
                            "cold-filing the only guard for a rare failure",
                            "approve if the ground's evidence reads correctly; R-1 also needs the coverage attestation",
                            &signals,
                        ));
                    } else {
                        blocked.push((lesson.uid.clone(), blocks));
                    }
                }
            }
            LifecycleState::PromotionCandidate => {
                let expired = lc
                    .candidate_since_epoch
                    .map(|s| (now_epoch - s) / 86_400 >= th.candidacy_expiry_days)
                    .unwrap_or(false);
                if expired {
                    items.push(mk_item(
                        lesson,
                        lc,
                        "active",
                        vec![Conjunct {
                            id: "expiry".to_string(),
                            met: true,
                            detail: format!(
                                "candidacy undecided for over {} days (§2.2)",
                                th.candidacy_expiry_days
                            ),
                        }],
                        None,
                        "expiry is not a judgement that the lesson lacks value",
                        "approve — return to active; candidacy can re-fire on new evidence",
                        &signals,
                    ));
                } else if promotion_mechanically_eligible(&signals, th) {
                    items.push(mk_item(
                        lesson,
                        lc,
                        "promoted",
                        promotion_conjuncts(&signals, th)[..4].to_vec(),
                        None,
                        "the artefact may not embody the lesson; rollback path required at decision",
                        "approve only with a live artefact, its gate passed, and a named rollback (§2.2)",
                        &signals,
                    ));
                }
            }
            LifecycleState::RelegatedCold | LifecycleState::Archived => {
                let entered = lc.entered_state_epoch.unwrap_or(now_epoch);
                let corroborated_since = signals
                    .last_corroborated_epoch
                    .map(|e| e > entered)
                    .unwrap_or(false);
                if corroborated_since {
                    items.push(mk_item(
                        lesson,
                        lc,
                        "active",
                        vec![Conjunct {
                            id: "resurrect".to_string(),
                            met: true,
                            detail: "new corroboration since the lesson left the hot corpus (§5.3)".to_string(),
                        }],
                        None,
                        "resurrecting on noise re-heats a settled corpus",
                        "approve — the resurrecting evidence is the ground; expedited for signature recurrence",
                        &signals,
                    ));
                }
                if lc.state == LifecycleState::RelegatedCold {
                    let dwell_days = (now_epoch - entered) / 86_400;
                    if dwell_days >= th.seal_cold_days && !corroborated_since {
                        items.push(mk_item(
                            lesson,
                            lc,
                            "archived",
                            vec![Conjunct {
                                id: "seal".to_string(),
                                met: true,
                                detail: format!("{dwell_days} days in cold with no recurrence, citation, or contradiction (§5.4)"),
                            }],
                            None,
                            "sealing is a retention decision, not a value verdict",
                            "approve if closure reads correctly",
                            &signals,
                        ));
                    }
                }
                if quarterly {
                    let dwell_days = (now_epoch - entered) / 86_400;
                    if dwell_days >= th.deletion_dwell_days {
                        items.push(mk_item(
                            lesson,
                            lc,
                            "deleted",
                            deletion_review_ground(index, idx, &signals),
                            lc.successor_uid.clone(),
                            "deletion is terminal; only the three §6 classes qualify, Owner-only, two quarterly approvals",
                            "review the class evidence; a first approval starts the second-review clock, it does not delete",
                            &signals,
                        ));
                    }
                }
            }
            _ => {}
        }
    }

    // Carried-over items lead (they were decided-once-deferred;
    // §5.5: a proposal may not silently disappear).
    let carried_n = carried_over.len();
    let mut all_items: Vec<BatchItem> = carried_over;
    all_items.extend(items);
    all_items.sort_by(|a, b| {
        let ra = severity_rank(a.severity.as_deref().and_then(Severity::parse));
        let rb = severity_rank(b.severity.as_deref().and_then(Severity::parse));
        (a.carried_over == false, ra, a.lesson_uid.clone())
            .cmp(&(b.carried_over == false, rb, b.lesson_uid.clone()))
    });
    let overflow = all_items.len().saturating_sub(th.batch_cap);
    all_items.truncate(th.batch_cap);

    let hot_count = counts_by_state
        .get("active")
        .copied()
        .unwrap_or(0)
        + counts_by_state
            .get("promotion_candidate")
            .copied()
            .unwrap_or(0);
    let mut warnings = Vec::new();
    if hot_count > th.hot_cap {
        warnings.push(format!(
            "hot corpus {hot_count} exceeds cap {}: this batch must carry relegation proposals if eligible items exist (§7.1)",
            th.hot_cap
        ));
    }
    for repo in &index.repos {
        let n = index
            .lessons
            .iter()
            .filter(|l| {
                l.repo == repo.name
                    && index
                        .lifecycle
                        .by_uid
                        .get(&l.uid)
                        .map(|c| {
                            matches!(
                                c.state,
                                LifecycleState::Active | LifecycleState::PromotionCandidate
                            )
                        })
                        .unwrap_or(false)
            })
            .count();
        if n > th.repo_hot_soft_alert {
            warnings.push(format!(
                "repo {} holds {n} hot lessons (soft alert {})",
                repo.name, th.repo_hot_soft_alert
            ));
        }
    }
    let captured = counts_by_state.get("captured").copied().unwrap_or(0);
    if captured > th.captured_backlog_alert {
        warnings.push(format!(
            "captured backlog {captured} exceeds alert {}: admission pressure is solved by deciding, not auto-promoting (§7.1)",
            th.captured_backlog_alert
        ));
    }

    BatchReport {
        batch_id: batch_id.to_string(),
        cadence: cadence.to_string(),
        generated_at: crate::roadmap::iso8601_utc(now_epoch),
        generated_epoch: now_epoch,
        threshold_summary: th.summary(),
        counts_by_state,
        hot_count,
        hot_cap: th.hot_cap,
        warnings,
        flags,
        unmarked_lessons: unmarked,
        items: all_items,
        overflow,
        carried_over: carried_n,
        blocked,
    }
}

/// The ground text for a quarterly deletion-review item: dwell
/// plus whatever class evidence is mechanically checkable now
/// (class (a) containment candidates among retained lessons).
pub fn deletion_review_ground(
    index: &FleetIndex,
    lesson_idx: usize,
    _signals: &LessonSignals,
) -> Vec<Conjunct> {
    let lesson = &index.lessons[lesson_idx];
    let mut out = vec![Conjunct {
        id: "dwell".to_string(),
        met: true,
        detail: "cold/archive dwell meets the §6.2 minimum".to_string(),
    }];
    let mut contained_by: Option<String> = None;
    for (i, other) in index.lessons.iter().enumerate() {
        if i == lesson_idx {
            continue;
        }
        if let ContainmentVerdict::Contained = containment_check(&lesson.text, &other.text) {
            contained_by = Some(other.uid.clone());
            break;
        }
    }
    match contained_by {
        Some(uid) => out.push(Conjunct {
            id: "class-a".to_string(),
            met: true,
            detail: format!("text is contained in retained lesson {uid} (§6.3a candidate)"),
        }),
        None => out.push(Conjunct {
            id: "class".to_string(),
            met: false,
            detail: "no class evidence mechanically established; classes (b)/(c) need named evidence".to_string(),
        }),
    }
    out
}

// ---------------------------------------------------------------------------
// Deletion-regret detection (SPEC §6.6)
// ---------------------------------------------------------------------------

/// Detect §6.6 deletion-regret recurrences: a failure signature
/// on a tombstone's watch list recurring in fail events after the
/// deletion. Watch entries are raw signatures, or `sha256:<hex>`
/// for keyed (class-(c)) tombstones whose watch list is itself
/// minimised. A recurrence is `reviewed` when an Owner review
/// event (reason `signature_recurrence`, naming the tombstone)
/// exists in the tombstone's repo ledger at or after it.
pub fn detect_regret_alerts(index: &FleetIndex) -> Vec<RegretAlert> {
    let mut out: Vec<RegretAlert> = Vec::new();
    for (i, tb) in index.lifecycle.tombstones.iter().enumerate() {
        let repo_of_tb = match index.lifecycle.tombstone_repos.get(i) {
            Some(r) => r,
            None => continue,
        };
        let deleted_epoch = crate::roadmap::parse_iso8601_utc(&tb.decided_at).unwrap_or(0);
        for watch in &tb.signature_watch {
            for f in &index.attempt_fails {
                let hit = if let Some(h) = watch.strip_prefix("sha256:") {
                    sha256_hex(f.signature.as_bytes()) == h
                } else {
                    &f.signature == watch
                };
                if hit && f.ts_epoch > deleted_epoch {
                    // Reviewed: an Owner review event naming this
                    // tombstone appears in the repo ledger AFTER
                    // the deletion event (ledger order is the
                    // authoritative sequence; epochs are
                    // second-resolution and a review is recorded
                    // when the alert is seen, which is after the
                    // deletion by construction).
                    let repo_events: Vec<&LifecycleEvent> = index
                        .lifecycle
                        .events
                        .iter()
                        .filter(|(repo, _)| repo == repo_of_tb)
                        .map(|(_, e)| e)
                        .collect();
                    let del_pos = repo_events.iter().position(|e| {
                        e.lesson_uid == tb.lesson_uid
                            || (!tb.keyed && e.tombstone.as_ref().map(|t| &t.lesson_uid) == Some(&tb.lesson_uid))
                    });
                    let reviewed = match del_pos {
                        Some(p) => repo_events.iter().skip(p + 1).any(|e| {
                            e.reason_code == "signature_recurrence"
                                && e.lesson_uid == tb.lesson_uid
                                && e.decided_by == "owner"
                        }),
                        None => false,
                    };
                    let alert = RegretAlert {
                        tombstone_uid: tb.lesson_uid.clone(),
                        signature: f.signature.clone(),
                        repo: f.repo.clone(),
                        task: f.task.clone(),
                        recurrence_epoch: f.ts_epoch,
                        reviewed,
                    };
                    if !out.contains(&alert) {
                        out.push(alert);
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| {
        (a.tombstone_uid.clone(), a.signature.clone(), a.recurrence_epoch)
            .cmp(&(b.tombstone_uid.clone(), b.signature.clone(), b.recurrence_epoch))
    });
    out
}

/// True when any unreviewed regret alert exists — classes (a)
/// and (b) deletions pause fleet-wide until the Owner reviews
/// (§6.6). Class (c) is unaffected.
pub fn deletions_paused(index: &FleetIndex) -> bool {
    detect_regret_alerts(index).iter().any(|a| !a.reviewed)
}

// ---------------------------------------------------------------------------
// Metrics + governor reporting (SPEC §7.3/§7.4)
// ---------------------------------------------------------------------------

/// Fleet lifecycle metrics, computed from the ledgers and the
/// projection (§7.3). Every number here is an input to the
/// quarterly threshold sweep — evidence for threshold changes,
/// never a threshold change itself.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LifecycleMetrics {
    /// Lessons currently hot (active + promotion_candidate).
    pub hot_count: usize,
    /// Genesis markings in the last 90 days (hot-store inflow).
    pub hot_inflow_90d: usize,
    /// Total promotions in ledger history.
    pub promotions: usize,
    /// Promotions later demoted (promoted -> active).
    pub promotion_rollbacks: usize,
    /// Rollbacks / promotions (0 when no promotions).
    pub promotion_rollback_rate: f64,
    /// Resurrections (relegated_cold -> active) in history.
    pub resurrections: usize,
    /// Mean cold dwell before resurrection, days (0 when none).
    pub resurrection_mean_dwell_days: f64,
    /// Total deletions in history.
    pub deletions: usize,
    /// Tombstones with at least one regret recurrence.
    pub regret_tombstones: usize,
    /// Unreviewed regret alerts (pause (a)/(b) deletions).
    pub regret_alerts_unreviewed: usize,
    /// Regret tombstones / deletions (0 when no deletions).
    pub deletion_regret_rate: f64,
    /// Lessons currently disputed.
    pub disputed: usize,
    /// Lessons currently under containment hold.
    pub containment_holds: usize,
    /// Frozen retrieval-benchmark baseline (B-0 measurement,
    /// tests/lifecycle_benchmark.json v1) and its kill floor
    /// (§7.4): recorded constants, re-measured by the benchmark
    /// test, never asserted by this code.
    pub benchmark_precision_at_10_baseline: f64,
    /// §7.4 kill floor for precision@10.
    pub benchmark_precision_at_10_floor: f64,
}

/// The B-0 frozen-benchmark baseline, precision@10.
pub const BENCHMARK_PRECISION_AT_10_BASELINE: f64 = 0.9697;
/// The §7.4 kill floor for precision@10.
pub const BENCHMARK_PRECISION_AT_10_FLOOR: f64 = 0.90;

/// Compute the §7.3 metrics from the fleet index.
pub fn lifecycle_metrics(index: &FleetIndex, now_epoch: i64) -> LifecycleMetrics {
    let mut promotions = 0usize;
    let mut rollbacks = 0usize;
    let mut resurrections = 0usize;
    let mut resurrection_dwell_days: Vec<i64> = Vec::new();
    let mut deletions = 0usize;
    let mut inflow = 0usize;
    // Per-lesson event walk (ledger order per repo is preserved
    // in the concatenated stream for same-repo sequences).
    let mut cold_since: std::collections::BTreeMap<String, i64> =
        std::collections::BTreeMap::new();
    for (_, e) in &index.lifecycle.events {
        if e.deletion_approval {
            continue;
        }
        match e.reason_code.as_str() {
            "genesis" => {
                if now_epoch - e.decided_epoch() <= 90 * 86_400 {
                    inflow += 1;
                }
            }
            _ => {}
        }
        match (e.from_state.as_deref(), e.to_state.as_str()) {
            (_, "promoted") => promotions += 1,
            (Some("promoted"), "active") => rollbacks += 1,
            (Some("relegated_cold"), "active") => {
                resurrections += 1;
                if let Some(since) = cold_since.get(&e.lesson_uid) {
                    resurrection_dwell_days.push((e.decided_epoch() - since) / 86_400);
                }
            }
            (_, "deleted") => deletions += 1,
            _ => {}
        }
        if e.to_state == "relegated_cold" {
            cold_since.insert(e.lesson_uid.clone(), e.decided_epoch());
        }
    }
    let alerts = detect_regret_alerts(index);
    let regret_tombstones = alerts
        .iter()
        .map(|a| a.tombstone_uid.clone())
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let unreviewed = alerts.iter().filter(|a| !a.reviewed).count();
    let hot_count = index
        .lifecycle
        .by_uid
        .values()
        .filter(|lc| {
            matches!(
                lc.state,
                LifecycleState::Active | LifecycleState::PromotionCandidate
            )
        })
        .count();
    LifecycleMetrics {
        hot_count,
        hot_inflow_90d: inflow,
        promotions,
        promotion_rollbacks: rollbacks,
        promotion_rollback_rate: if promotions > 0 {
            rollbacks as f64 / promotions as f64
        } else {
            0.0
        },
        resurrections,
        resurrection_mean_dwell_days: if resurrection_dwell_days.is_empty() {
            0.0
        } else {
            resurrection_dwell_days.iter().sum::<i64>() as f64
                / resurrection_dwell_days.len() as f64
        },
        deletions,
        regret_tombstones,
        regret_alerts_unreviewed: unreviewed,
        deletion_regret_rate: if deletions > 0 {
            regret_tombstones as f64 / deletions as f64
        } else {
            0.0
        },
        disputed: index
            .lifecycle
            .by_uid
            .values()
            .filter(|lc| lc.disputed)
            .count(),
        containment_holds: index
            .lifecycle
            .by_uid
            .values()
            .filter(|lc| lc.containment_hold)
            .count(),
        benchmark_precision_at_10_baseline: BENCHMARK_PRECISION_AT_10_BASELINE,
        benchmark_precision_at_10_floor: BENCHMARK_PRECISION_AT_10_FLOOR,
    }
}

impl LifecycleMetrics {
    /// §7.4 kill-criterion / governor warnings derived from the
    /// metrics, for the batch header.
    pub fn warnings(&self, th: &ThresholdSet) -> Vec<String> {
        let mut out = Vec::new();
        if self.hot_count > th.hot_cap {
            out.push(format!(
                "governor: hot corpus {} exceeds the cap {} — the cap is a proposal trigger, not an action: this batch's relegation proposals are the remedy; retrieval precision@10 floor is {:.2} (frozen baseline {:.4})",
                self.hot_count,
                th.hot_cap,
                self.benchmark_precision_at_10_floor,
                self.benchmark_precision_at_10_baseline
            ));
        }
        if self.regret_alerts_unreviewed > 0 {
            out.push(format!(
                "kill-criterion watch: {} unreviewed deletion-regret alert(s) — class (a)/(b) deletions are paused until Owner review (§6.6)",
                self.regret_alerts_unreviewed
            ));
        }
        if self.promotions >= 4 && self.promotion_rollback_rate > 0.5 {
            out.push(format!(
                "kill-criterion watch: promotion rollback rate {:.2} over {} promotions — candidacy thresholds are admitting lessons that do not stay promoted; sweep input (§7.3)",
                self.promotion_rollback_rate, self.promotions
            ));
        }
        if self.disputed > 0 {
            out.push(format!(
                "{} lesson(s) disputed — frozen until their ledger conflicts resolve",
                self.disputed
            ));
        }
        out
    }

    /// JSON shape for tool output.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }
}

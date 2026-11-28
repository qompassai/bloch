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

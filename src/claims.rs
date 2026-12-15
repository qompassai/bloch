//! Claims layer (memory-index × bloch build, B1): per-repo
//! `claims.jsonl` — append-only structured facts with supersession,
//! ingested into the fleet index at build time.
//!
//! Shape per the memory-index DESIGN: one JSON object per line —
//! `id`, `subject`, `predicate`, `value`, `kind`, `source`,
//! `recorded_at`, `supersedes`, `confidence`. Two optional
//! birth-label fields extend the design under bloch law:
//! `content_label` (claimed) and `label_evidence`; the effective
//! label is decided at ingest by
//! [`crate::roadmap::decide_content_label`] from the origin repo's
//! lane, exactly as for every other bloch record.
//!
//! Ingest discipline:
//!
//! - A malformed line (bad JSON, a missing or mistyped field, an
//!   unknown `kind`, an out-of-range `confidence`, an unparseable
//!   claimed label) fails the whole ingest loudly, naming
//!   `repo:file:line` — the outcome-store rule: corrupt evidence
//!   is never a silent skip.
//! - A claim whose asserted label the law will not honor (it
//!   claims `sfw` but the decided label is `nsfw`, or claims
//!   `nsfw` but the decided label is `sfw`) is refused BY NAME:
//!   excluded from the index and recorded as a [`ClaimRefusal`]
//!   with its id and reason — never silently indexed under a
//!   different label, never silently dropped.
//! - Claim ids are the ecosystem handle, not the storage key.
//!   Extraction-era corpora contain genuine id collisions (the
//!   adjudicated Pax corpus: 2,678 lines, 2,671 unique ids, 7
//!   collisions over different facts). Storage identity is
//!   `(repo, origin_file, line)`. A supersession edge whose
//!   target id is ambiguous is left unstamped and counted; an
//!   explain on an ambiguous id refuses by name, listing the
//!   instances.
//! - A supersession cycle fails the ingest, naming the cycle: a
//!   cycle has no current truth, so it is corrupt data, not a
//!   query result. A dangling `supersedes` (target not in the
//!   ingested set — e.g. a claim in an unregistered repo) is
//!   tolerated: the chain simply ends there.

use crate::roadmap::{decide_content_label, ContentLabel, LabelStamp, Lane};
use serde_json::Value as Json;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The closed set of claim kinds (memory-index DESIGN).
pub const CLAIM_KINDS: [&str; 5] = ["fact", "decision", "rule", "state", "goal"];

/// One ingested claim: the recorded fact plus its ingest stamps.
#[derive(Debug, Clone, PartialEq)]
pub struct Claim {
    /// Stable slug, unique by discipline (collisions tolerated —
    /// see the module docs).
    pub id: String,
    /// What the fact is about (repo, person, system).
    pub subject: String,
    /// The aspect the fact speaks to.
    pub predicate: String,
    /// The fact itself, one line of prose.
    pub value: String,
    /// One of [`CLAIM_KINDS`].
    pub kind: String,
    /// Repo-relative path of the evidence file (the claim's own
    /// `source` field).
    pub source: String,
    /// ISO date the fact was recorded. `None` when the recording
    /// carries `null` — the extraction-era seed files use null
    /// for "date unknown at recording" (19 of the 2,735 corpus
    /// claims); the null is the honest value and is kept, never
    /// backfilled with a fabricated date.
    pub recorded_at: Option<String>,
    /// Id of the claim this one replaces, when any.
    pub supersedes: Option<String>,
    /// The recording agent's stated confidence, 0..=1, when given.
    pub confidence: Option<f64>,
    /// Owning repo name (ingest stamp).
    pub repo: String,
    /// Repo-relative path of the claims file (ingest stamp).
    pub origin_file: String,
    /// 1-based line number in `origin_file` (ingest stamp).
    pub line: u64,
    /// Birth label, decided at ingest under bloch law.
    pub label: LabelStamp,
    /// Ids of the claims that supersede this one — resolved only
    /// where the superseding claim's target (this claim's id) is
    /// unambiguous. Sorted; empty = current truth.
    pub superseded_by: Vec<String>,
}

/// A claim refused at ingest, by name. Refusals are data: they are
/// carried in the index and surfaced by `memory_status`, so a
/// refused claim is visible, never a silent drop.
#[derive(Debug, Clone, PartialEq)]
pub struct ClaimRefusal {
    /// Owning repo name.
    pub repo: String,
    /// Repo-relative path of the claims file.
    pub file: String,
    /// 1-based line number in `file`.
    pub line: u64,
    /// The refused claim's id, when the line carried one.
    pub claim_id: Option<String>,
    /// The named refusal reason.
    pub reason: String,
}

/// The claims file for a repo, resolved through the one
/// agent-home seam: `.agents/memory/claims.jsonl` when the repo
/// carries the `.agents/` home, else `.ai/memory/claims.jsonl`.
/// Returns the path when the file exists. (Coordination seam with
/// the unlanded dualread branch: whichever lands second rebases
/// over this function.)
pub fn claims_file_for(root: &Path) -> Option<PathBuf> {
    let agents = root.join(".agents").join("memory");
    let home = if agents.is_dir() {
        agents
    } else {
        root.join(".ai").join("memory")
    };
    let path = home.join("claims.jsonl");
    if path.is_file() {
        Some(path)
    } else {
        None
    }
}

fn field_str<'a>(obj: &'a serde_json::Map<String, Json>, field: &str) -> Option<&'a str> {
    obj.get(field).and_then(|v| v.as_str())
}

fn malformed(repo: &str, rel: &str, line: u64, reason: &str) -> String {
    format!("{repo}:{rel}:{line}: {reason}")
}

/// Parse and validate one claims file. `origin` is the owning
/// repo's lane. Returns the ingested claims (in file order) and
/// the named refusals. A malformed line is an `Err` naming
/// `repo:file:line` — the caller fails the build on it.
pub fn parse_claims_file(
    repo: &str,
    rel: &str,
    text: &str,
    origin: Lane,
) -> Result<(Vec<Claim>, Vec<ClaimRefusal>), String> {
    let mut claims: Vec<Claim> = Vec::new();
    let mut refusals: Vec<ClaimRefusal> = Vec::new();
    for (idx, raw_line) in text.lines().enumerate() {
        let line_no = (idx + 1) as u64;
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let parsed: Json = serde_json::from_str(line)
            .map_err(|e| malformed(repo, rel, line_no, &format!("invalid JSON: {e}")))?;
        let obj = parsed
            .as_object()
            .ok_or_else(|| malformed(repo, rel, line_no, "line is not a JSON object"))?;
        let req = |field: &str| -> Result<String, String> {
            match field_str(obj, field) {
                Some(s) if !s.trim().is_empty() => Ok(s.to_string()),
                _ => Err(malformed(
                    repo,
                    rel,
                    line_no,
                    &format!("missing or empty required field '{field}'"),
                )),
            }
        };
        let id = req("id")?;
        let subject = req("subject")?;
        let predicate = req("predicate")?;
        let value = req("value")?;
        let kind = req("kind")?;
        if !CLAIM_KINDS.contains(&kind.as_str()) {
            return Err(malformed(
                repo,
                rel,
                line_no,
                &format!(
                    "unknown kind '{kind}' (closed set: {})",
                    CLAIM_KINDS.join(", ")
                ),
            ));
        }
        let source = req("source")?;
        let recorded_at = match obj.get("recorded_at") {
            None | Some(Json::Null) => None,
            Some(v) => Some(v.as_str().map(|s| s.to_string()).ok_or_else(|| {
                malformed(
                    repo,
                    rel,
                    line_no,
                    "field 'recorded_at' must be a string or null",
                )
            })?),
        };
        let supersedes = match obj.get("supersedes") {
            None | Some(Json::Null) => None,
            Some(v) => Some(v.as_str().map(|s| s.to_string()).ok_or_else(|| {
                malformed(
                    repo,
                    rel,
                    line_no,
                    "field 'supersedes' must be a string or null",
                )
            })?),
        };
        let confidence = match obj.get("confidence") {
            None | Some(Json::Null) => None,
            Some(v) => {
                let n = v.as_f64().ok_or_else(|| {
                    malformed(
                        repo,
                        rel,
                        line_no,
                        "field 'confidence' must be a number or null",
                    )
                })?;
                if !(0.0..=1.0).contains(&n) {
                    return Err(malformed(
                        repo,
                        rel,
                        line_no,
                        &format!("confidence {n} out of range 0..=1"),
                    ));
                }
                Some(n)
            }
        };
        // Birth label: a claimed label takes effect only as
        // decide() honors it; an asserted label the law will not
        // honor is a named refusal, never a silent relabel.
        let claimed = match obj.get("content_label") {
            None | Some(Json::Null) => None,
            Some(v) => {
                let s = v.as_str().ok_or_else(|| {
                    malformed(repo, rel, line_no, "field 'content_label' must be a string")
                })?;
                Some(ContentLabel::parse(s).ok_or_else(|| {
                    malformed(
                        repo,
                        rel,
                        line_no,
                        &format!("unparseable content_label '{s}'"),
                    )
                })?)
            }
        };
        let evidence = match obj.get("label_evidence") {
            None | Some(Json::Null) => "",
            Some(v) => v.as_str().ok_or_else(|| {
                malformed(
                    repo,
                    rel,
                    line_no,
                    "field 'label_evidence' must be a string",
                )
            })?,
        };
        let stamp = decide_content_label(origin, claimed, evidence);
        if let Some(c) = claimed {
            if stamp.content_label != c {
                refusals.push(ClaimRefusal {
                    repo: repo.to_string(),
                    file: rel.to_string(),
                    line: line_no,
                    claim_id: Some(id),
                    reason: format!(
                        "claim_label_crossing_refused: claim asserts {} but the decided label is {} (origin lane {}, evidence {})",
                        c.as_str(),
                        stamp.content_label.as_str(),
                        origin.as_str(),
                        if evidence.trim().is_empty() { "absent" } else { "present" },
                    ),
                });
                continue;
            }
        }
        claims.push(Claim {
            id,
            subject,
            predicate,
            value,
            kind,
            source,
            recorded_at,
            supersedes,
            confidence,
            repo: repo.to_string(),
            origin_file: rel.to_string(),
            line: line_no,
            label: stamp,
            superseded_by: Vec::new(),
        });
    }
    Ok((claims, refusals))
}

/// Resolve supersession over the whole ingested set: stamp each
/// claim's `superseded_by` from the edges that target it, where
/// the target id is unambiguous. Returns the number of edges left
/// unstamped because their target id is ambiguous. Fails on a
/// supersession cycle, naming the cycle's ids.
pub fn resolve_supersession(claims: &mut [Claim]) -> Result<usize, String> {
    let mut by_id: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, c) in claims.iter().enumerate() {
        by_id.entry(c.id.as_str()).or_default().push(i);
    }
    // Cycle check over unambiguous pointers (the only edges that
    // resolve): walk each chain with a visited set.
    for start in 0..claims.len() {
        let mut seen: Vec<usize> = Vec::new();
        let mut cur = start;
        loop {
            if seen.contains(&cur) {
                let cycle: Vec<String> = seen
                    .iter()
                    .chain(std::iter::once(&cur))
                    .map(|&i| claims[i].id.clone())
                    .collect();
                return Err(format!("supersession cycle: {}", cycle.join(" -> ")));
            }
            seen.push(cur);
            match claims[cur].supersedes.as_deref() {
                Some(target) => match by_id.get(target) {
                    Some(idxs) if idxs.len() == 1 => cur = idxs[0],
                    _ => break,
                },
                None => break,
            }
        }
    }
    let mut ambiguous = 0usize;
    let mut stamps: Vec<(usize, String)> = Vec::new();
    for c in claims.iter() {
        if let Some(target) = &c.supersedes {
            match by_id.get(target.as_str()) {
                Some(idxs) if idxs.len() == 1 => stamps.push((idxs[0], c.id.clone())),
                Some(_) => ambiguous += 1,
                None => {}
            }
        }
    }
    for (idx, by) in stamps {
        claims[idx].superseded_by.push(by);
    }
    for c in claims.iter_mut() {
        c.superseded_by.sort();
        c.superseded_by.dedup();
    }
    Ok(ambiguous)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(id: &str, supersedes: Option<&str>) -> String {
        let sup = match supersedes {
            Some(s) => format!("\"{s}\""),
            None => "null".to_string(),
        };
        format!(
            "{{\"id\":\"{id}\",\"subject\":\"repo\",\"predicate\":\"test_suite\",\"value\":\"v\",\"kind\":\"fact\",\"source\":\".ai/memory/decisions.md\",\"recorded_at\":\"2026-10-06\",\"supersedes\":{sup},\"confidence\":0.9}}"
        )
    }

    #[test]
    fn parses_well_formed_file() {
        let text = format!("{}\n{}\n", line("a-1", None), line("a-2", Some("a-1")));
        let (claims, refusals) =
            parse_claims_file("repo", ".ai/memory/claims.jsonl", &text, Lane::General).unwrap();
        assert_eq!(claims.len(), 2);
        assert!(refusals.is_empty());
        assert_eq!(claims[0].label.content_label, ContentLabel::Sfw);
        assert_eq!(claims[1].supersedes.as_deref(), Some("a-1"));
        assert_eq!(claims[1].line, 2);
    }

    #[test]
    fn malformed_line_fails_loudly_with_file_line() {
        let text = format!("{}\n{{\"id\": 7}}\n", line("a-1", None));
        let err =
            parse_claims_file("repo", ".ai/memory/claims.jsonl", &text, Lane::General).unwrap_err();
        assert!(err.contains("repo:.ai/memory/claims.jsonl:2"), "{err}");
    }

    #[test]
    fn unknown_kind_and_bad_confidence_fail() {
        let bad_kind = line("a-1", None).replace("\"fact\"", "\"rumor\"");
        assert!(parse_claims_file("r", "f", &bad_kind, Lane::General).is_err());
        let bad_conf = line("a-1", None).replace("0.9", "1.7");
        assert!(parse_claims_file("r", "f", &bad_conf, Lane::General).is_err());
    }

    #[test]
    fn restricted_origin_defaults_nsfw() {
        let (claims, _) =
            parse_claims_file("r", "f", &line("a-1", None), Lane::Restricted).unwrap();
        assert_eq!(claims[0].label.content_label, ContentLabel::Nsfw);
    }

    #[test]
    fn label_crossing_is_a_named_refusal_not_a_relabel() {
        // Claims sfw from a restricted origin with no evidence:
        // decide() fails closed to nsfw, so the asserted label is
        // refused by name and the claim is not indexed.
        let mut l = line("a-1", None);
        l = l.replace(
            "\"confidence\":0.9",
            "\"confidence\":0.9,\"content_label\":\"sfw\"",
        );
        let (claims, refusals) = parse_claims_file("r", "f", &l, Lane::Restricted).unwrap();
        assert!(claims.is_empty());
        assert_eq!(refusals.len(), 1);
        assert_eq!(refusals[0].claim_id.as_deref(), Some("a-1"));
        assert!(refusals[0].reason.contains("claim_label_crossing_refused"));
    }

    #[test]
    fn asserted_label_with_evidence_is_honored() {
        let mut l = line("a-1", None);
        l = l.replace(
            "\"confidence\":0.9",
            "\"confidence\":0.9,\"content_label\":\"sfw\",\"label_evidence\":\"reviewed 2026-10-06\"",
        );
        let (claims, refusals) = parse_claims_file("r", "f", &l, Lane::Restricted).unwrap();
        assert_eq!(claims.len(), 1);
        assert!(refusals.is_empty());
        assert_eq!(claims[0].label.content_label, ContentLabel::Sfw);
    }

    #[test]
    fn supersession_stamps_unique_targets_only() {
        let text = format!(
            "{}\n{}\n{}\n{}\n",
            line("dup", None),
            line("dup", None),
            line("a-1", None),
            line("a-2", Some("a-1")),
        );
        let (mut claims, _) = parse_claims_file("r", "f", &text, Lane::General).unwrap();
        let ambiguous = resolve_supersession(&mut claims).unwrap();
        assert_eq!(ambiguous, 0);
        let a1 = claims.iter().find(|c| c.id == "a-1").unwrap();
        assert_eq!(a1.superseded_by, vec!["a-2".to_string()]);
        // An edge into the duplicated id is left unstamped + counted.
        let mut text2 = text.clone();
        text2.push_str(&line("a-3", Some("dup")));
        text2.push('\n');
        let (mut claims2, _) = parse_claims_file("r", "f", &text2, Lane::General).unwrap();
        let ambiguous2 = resolve_supersession(&mut claims2).unwrap();
        assert_eq!(ambiguous2, 1);
        assert!(claims2
            .iter()
            .filter(|c| c.id == "dup")
            .all(|c| c.superseded_by.is_empty()));
    }

    #[test]
    fn supersession_cycle_fails_naming_the_cycle() {
        let text = format!(
            "{}\n{}\n",
            line("a-1", Some("a-2")),
            line("a-2", Some("a-1"))
        );
        let (mut claims, _) = parse_claims_file("r", "f", &text, Lane::General).unwrap();
        let err = resolve_supersession(&mut claims).unwrap_err();
        assert!(err.contains("supersession cycle"), "{err}");
        assert!(err.contains("a-1") && err.contains("a-2"), "{err}");
    }

    #[test]
    fn null_recorded_at_is_kept_as_none() {
        let l = line("a-1", None).replace("\"2026-10-06\"", "null");
        let (claims, _) = parse_claims_file("r", "f", &l, Lane::General).unwrap();
        assert_eq!(claims[0].recorded_at, None);
    }

    #[test]
    fn dangling_supersedes_is_tolerated() {
        let text = line("a-1", Some("not-present"));
        let (mut claims, _) = parse_claims_file("r", "f", &text, Lane::General).unwrap();
        assert_eq!(resolve_supersession(&mut claims).unwrap(), 0);
    }
}

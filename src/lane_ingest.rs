//! Lane-close ingest (memory-index × bloch build, B4): a lane's
//! close-out bundle — run logs + record smalls (text class) and
//! binary artefacts (pointer class) — ingested into a designated
//! lane-records repo as labelled claims + indexed entries, under
//! the Owner's Bloch-first evidence rule (2026-12-14 22:08 PT):
//! lane evidence lives in bloch by default at lane close —
//! append-only, lane-labelled, searchable with provenance —
//! instead of living as disparate files. Binaries never enter
//! the content path: bloch holds a pointer + hash claim only;
//! the bytes live in the repo/HF home the pointer names.
//!
//! Shape of the act:
//!
//! - **Face**: the `bloch lane-ingest` CLI (the B3
//!   indexer-as-subcommand pattern) taking a bundle manifest
//!   (JSON): `{lane, recorded_at?, content_label?,
//!   label_evidence?, items: [...]}`. Each item names a `class`
//!   from the closed set `log | record-small | binary`, a
//!   `record_path` (the item's path inside the lane's record
//!   tree), and per class:
//!   - text (`log`, `record-small`): `source_path` (resolved
//!     relative to the manifest's directory), optional `sha256`
//!     (verified against the bytes when present);
//!   - `binary`: `pointer` (where the bytes rest) + `sha256`
//!     (64 hex). A binary item's bytes are never read, copied,
//!     or stored; a `source_path` on a binary item is ignored
//!     by construction.
//! - **Landing**: text lands byte-exact at
//!   `.ai/memory/<lane>/<record_path>` in the records repo —
//!   the `.ai/memory` tree is the only tree FleetIndex walks
//!   (server.rs `walk_md_files`), so the B4 spec's
//!   `<lane-id>/<record-path>` is read relative to that tree;
//!   a record_path not ending in `.md` lands with `.md`
//!   appended, because only markdown is served, and the claim +
//!   report carry the landed path. Landing is append-only: a
//!   path already holding different bytes is a named refusal
//!   (`lane_ingest_append_only_violation`), never an overwrite.
//! - **Claims**: one claim per item in the records repo's
//!   claims.jsonl (the [`crate::claims::claims_file_for`] home
//!   seam): subject = lane id, predicate ∈ {lane_log,
//!   lane_record, lane_binary_pointer}, value = the landed
//!   record path (binaries: the at-rest pointer), kind =
//!   `state`, source = the bundle manifest, plus a `sha256`
//!   extension field recording the item's hash at ingest (the
//!   claims parser tolerates the extra field; it is the
//!   durable per-item hash record).
//! - **Idempotence**: content-addressed. Re-ingesting the same
//!   bundle adds nothing — a text item whose landed bytes hash
//!   equal is `unchanged`, a claim whose (id, predicate, value)
//!   already stands is not re-appended, a binary whose claim
//!   stands is `pointer_unchanged`.
//! - **Label law is B1's, unchanged**: before anything is
//!   written, the full resulting claims file (existing + new)
//!   is run through [`crate::claims::parse_claims_file`] with
//!   the records repo's own lane as origin. A malformed line
//!   fails the ingest loudly; an asserted label the law will
//!   not honor refuses the whole ingest by name
//!   (`lane_ingest_label_refused`, carrying the B1 refusal
//!   reason) — and because validation is phase 1 and writes
//!   are phase 2, a refused ingest writes nothing at all.
//! - **Bounds**: a text item over
//!   [`LANE_INGEST_TEXT_MAX_BYTES`] is refused by name; a text
//!   item that is not valid UTF-8 is refused by name (it is a
//!   binary wearing a text class — reclass it, don't store
//!   it); a manifest hash that disagrees with the bytes is
//!   refused by name. Every refusal names its item.

use crate::claims::parse_claims_file;
use crate::roadmap::{repo_lane, ContentLabel};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

/// Maximum bytes of one text item (log / record-small). The
/// seat store's 8 MiB file bound is the estate precedent for a
/// single governed artefact.
pub const LANE_INGEST_TEXT_MAX_BYTES: usize = 8 * 1024 * 1024;

/// The bundle manifest, as authored by the closing lane.
#[derive(Debug, Deserialize)]
pub struct BundleManifest {
    /// Lane id (the tracker/lane identifier owning the bundle).
    pub lane: String,
    /// ISO date stamped on the claims (default: today, UTC).
    #[serde(default)]
    pub recorded_at: Option<String>,
    /// Bundle-wide claimed content label (per-item wins).
    #[serde(default)]
    pub content_label: Option<String>,
    /// Bundle-wide label evidence (per-item wins).
    #[serde(default)]
    pub label_evidence: Option<String>,
    /// The bundle's items, in manifest order.
    pub items: Vec<BundleItem>,
}

/// One bundle item. See the module docs for the per-class
/// field rules.
#[derive(Debug, Deserialize)]
pub struct BundleItem {
    /// Closed set: `log | record-small | binary`.
    pub class: String,
    /// The item's path inside the lane's record tree
    /// (relative, no `..`).
    pub record_path: String,
    /// Text classes: the source file (relative to the
    /// manifest's directory when not absolute).
    #[serde(default)]
    pub source_path: Option<String>,
    /// Expected SHA-256 (text: verified against the bytes;
    /// binary: required, recorded on the claim).
    #[serde(default)]
    pub sha256: Option<String>,
    /// Binary class: where the bytes rest (repo path, HF
    /// repo, URL) — recorded on the claim, never dereferenced.
    #[serde(default)]
    pub pointer: Option<String>,
    /// Claimed content label for this item's claim.
    #[serde(default)]
    pub content_label: Option<String>,
    /// Evidence for the claimed label.
    #[serde(default)]
    pub label_evidence: Option<String>,
}

/// Per-item outcome of an ingest run.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ItemReport {
    /// The manifest's record_path for the item.
    pub record_path: String,
    /// The item's class (`log | record-small | binary`).
    pub class: String,
    /// SHA-256 recorded at ingest.
    pub sha256: String,
    /// `ingested | unchanged | pointer_recorded |
    /// pointer_unchanged`.
    pub status: String,
    /// Repo-relative landed path for text items (the claim's
    /// value); the pointer for binary items.
    pub landed_path: String,
}

/// The ingest run's report (the CLI prints it as JSON).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct IngestReport {
    /// The ingested lane id.
    pub lane: String,
    /// The lane-records repo the bundle landed in.
    pub records_repo: String,
    /// Per-item outcomes, in manifest order.
    pub items: Vec<ItemReport>,
    /// Claims appended by this run (0 on a pure re-ingest).
    pub claims_added: usize,
    /// Claims standing for this lane after the run.
    pub claims_total_for_lane: usize,
}

fn valid_lane_id(lane: &str) -> bool {
    !lane.is_empty()
        && lane.len() <= 128
        && lane != "."
        && lane != ".."
        && lane
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn valid_record_path(record_path: &str) -> bool {
    let p = Path::new(record_path);
    !record_path.is_empty()
        && !record_path.contains('\\')
        && p.components().all(|c| matches!(c, Component::Normal(_)))
        && p.components().count() >= 1
}

fn valid_sha256(s: &str) -> bool {
    s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit())
}

/// The claims home directory for a repo, mirroring the
/// [`crate::claims::claims_file_for`] seam: `.agents/memory`
/// when the repo carries the `.agents/` home, else
/// `.ai/memory`. (The read seam returns the claims *file* only
/// when it exists; ingest needs the home before the file
/// exists, so the selection is mirrored here.)
fn claims_home(root: &Path) -> PathBuf {
    let agents = root.join(".agents").join("memory");
    if agents.is_dir() {
        agents
    } else {
        root.join(".ai").join("memory")
    }
}

/// One planned item, after phase-1 validation.
struct Planned {
    record_path: String,
    class: String,
    predicate: &'static str,
    sha256: String,
    /// Text bytes to land (None for binary items).
    bytes: Option<Vec<u8>>,
    /// Landed repo-relative path (text) — the claim value.
    landed_rel: Option<String>,
    /// Binary pointer — the claim value.
    pointer: Option<String>,
    status: String,
    claim: serde_json::Value,
}

/// Ingest a bundle with the standing text bound.
pub fn ingest_bundle(
    records_root: &Path,
    manifest_path: &Path,
    now_epoch: i64,
) -> Result<IngestReport, String> {
    ingest_bundle_with_cap(
        records_root,
        manifest_path,
        now_epoch,
        LANE_INGEST_TEXT_MAX_BYTES,
    )
}

/// Ingest a bundle into the lane-records repo at
/// `records_root` (created when missing). Two-phase: every
/// validation runs before any write, so a refused bundle
/// leaves the repo byte-identical.
pub fn ingest_bundle_with_cap(
    records_root: &Path,
    manifest_path: &Path,
    now_epoch: i64,
    text_max_bytes: usize,
) -> Result<IngestReport, String> {
    // ---- manifest -------------------------------------------------
    let manifest_abs = std::fs::canonicalize(manifest_path).map_err(|e| {
        format!(
            "lane_ingest_manifest_unreadable: {}: {e}",
            manifest_path.display()
        )
    })?;
    let manifest_text = std::fs::read_to_string(&manifest_abs).map_err(|e| {
        format!(
            "lane_ingest_manifest_unreadable: {}: {e}",
            manifest_abs.display()
        )
    })?;
    let manifest: BundleManifest = serde_json::from_str(&manifest_text).map_err(|e| {
        format!(
            "lane_ingest_manifest_invalid: {}: {e}",
            manifest_abs.display()
        )
    })?;
    let lane = manifest.lane.clone();
    if !valid_lane_id(&lane) {
        return Err(format!(
            "lane_ingest_bad_lane_id: '{lane}' (shape [A-Za-z0-9._-]{{1,128}})"
        ));
    }
    if manifest.items.is_empty() {
        return Err(format!(
            "lane_ingest_empty_bundle: lane '{lane}' names no items"
        ));
    }
    let bundle_dir = manifest_abs
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    let manifest_source = manifest_abs.to_string_lossy().to_string();
    let recorded_at = match &manifest.recorded_at {
        Some(d) if !d.trim().is_empty() => d.clone(),
        _ => crate::roadmap::iso8601_utc(now_epoch)[..10].to_string(),
    };

    // ---- records repo ----------------------------------------------
    std::fs::create_dir_all(records_root).map_err(|e| {
        format!(
            "lane_ingest_repo_unwritable: {}: {e}",
            records_root.display()
        )
    })?;
    let root_abs = std::fs::canonicalize(records_root).map_err(|e| {
        format!(
            "lane_ingest_repo_unwritable: {}: {e}",
            records_root.display()
        )
    })?;
    let repo_name = root_abs
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "lane-records".to_string());
    let origin = repo_lane(&root_abs);
    let claims_path = claims_home(&root_abs).join("claims.jsonl");
    let claims_rel = claims_path
        .strip_prefix(&root_abs)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| ".ai/memory/claims.jsonl".to_string());
    let existing_text = if claims_path.is_file() {
        std::fs::read_to_string(&claims_path).map_err(|e| {
            format!(
                "lane_ingest_claims_unreadable: {}: {e}",
                claims_path.display()
            )
        })?
    } else {
        String::new()
    };
    // The standing claims file must itself pass B1 ingest law
    // before anything is appended to it.
    let (existing_claims, _) = parse_claims_file(&repo_name, &claims_rel, &existing_text, origin)?;
    let mut existing_triples: HashSet<(String, String, String)> = existing_claims
        .iter()
        .map(|c| (c.id.clone(), c.predicate.clone(), c.value.clone()))
        .collect();

    // ---- phase 1: validate + plan every item -----------------------
    let mut planned: Vec<Planned> = Vec::new();
    let mut planned_dests: HashMap<String, String> = HashMap::new(); // landed_rel -> sha256
    for (idx, item) in manifest.items.iter().enumerate() {
        let where_ = format!("item {} ('{}')", idx + 1, item.record_path);
        let (predicate, is_binary) = match item.class.as_str() {
            "log" => ("lane_log", false),
            "record-small" => ("lane_record", false),
            "binary" => ("lane_binary_pointer", true),
            other => {
                return Err(format!(
                    "lane_ingest_unknown_class: {where_} class '{other}' (closed set: log, record-small, binary)"
                ));
            }
        };
        if !valid_record_path(&item.record_path) {
            return Err(format!(
                "lane_ingest_bad_record_path: {where_} record_path must be relative with no '..' or separators outside the tree"
            ));
        }
        let claimed = match item
            .content_label
            .as_deref()
            .or(manifest.content_label.as_deref())
        {
            None => None,
            Some(s) => Some(ContentLabel::parse(s).ok_or_else(|| {
                format!("lane_ingest_bad_label: {where_} content_label '{s}' (sfw|nsfw)")
            })?),
        };
        let evidence = item
            .label_evidence
            .as_deref()
            .or(manifest.label_evidence.as_deref())
            .unwrap_or("");

        let (sha256, bytes, landed_rel, pointer, status) = if is_binary {
            let pointer = match item.pointer.as_deref() {
                Some(p) if !p.trim().is_empty() => p.to_string(),
                _ => {
                    return Err(format!(
                        "lane_ingest_binary_unpointed: {where_} names no at-rest pointer (binaries are pointer + hash only, never stored)"
                    ));
                }
            };
            let sha = match item.sha256.as_deref() {
                Some(s) if valid_sha256(s) => s.to_lowercase(),
                _ => {
                    return Err(format!(
                        "lane_ingest_binary_unhashed: {where_} carries no valid sha256 (64 hex)"
                    ));
                }
            };
            (
                sha,
                None,
                None,
                Some(pointer),
                "pointer_recorded".to_string(),
            )
        } else {
            let source_path = match item.source_path.as_deref() {
                Some(s) if !s.trim().is_empty() => s,
                _ => {
                    return Err(format!(
                        "lane_ingest_missing_source: {where_} names no source_path"
                    ));
                }
            };
            let src = {
                let p = Path::new(source_path);
                if p.is_absolute() {
                    p.to_path_buf()
                } else {
                    bundle_dir.join(p)
                }
            };
            let raw = std::fs::read(&src).map_err(|e| {
                format!(
                    "lane_ingest_source_unreadable: {where_} {}: {e}",
                    src.display()
                )
            })?;
            if raw.len() > text_max_bytes {
                return Err(format!(
                    "lane_ingest_item_too_large: {where_} is {} bytes, over the {text_max_bytes}-byte text bound",
                    raw.len()
                ));
            }
            if std::str::from_utf8(&raw).is_err() {
                return Err(format!(
                    "lane_ingest_not_text: {where_} source is not valid UTF-8 (a binary payload ingests as class binary with a pointer, never as text)"
                ));
            }
            let sha = crate::content_sha256(&raw);
            if let Some(expect) = item.sha256.as_deref() {
                if !valid_sha256(expect) || expect.to_lowercase() != sha {
                    return Err(format!(
                        "lane_ingest_hash_mismatch: {where_} manifest sha256 {expect} != actual {sha}"
                    ));
                }
            }
            let landed_name = if item.record_path.ends_with(".md") {
                item.record_path.clone()
            } else {
                format!("{}.md", item.record_path)
            };
            let rel = format!(".ai/memory/{lane}/{landed_name}");
            // Collision law, against both this bundle's plan
            // and the bytes already at rest.
            if let Some(planned_sha) = planned_dests.get(&rel) {
                if *planned_sha != sha {
                    return Err(format!(
                        "lane_ingest_append_only_violation: {where_} lands at {rel}, already planned with different content in this bundle"
                    ));
                }
                (sha, Some(raw), Some(rel), None, "unchanged".to_string())
            } else {
                let dest = root_abs.join(&rel);
                if dest.is_file() {
                    let at_rest = std::fs::read(&dest)
                        .map_err(|e| format!("lane_ingest_dest_unreadable: {rel}: {e}"))?;
                    let rest_sha = crate::content_sha256(&at_rest);
                    if rest_sha != sha {
                        return Err(format!(
                            "lane_ingest_append_only_violation: {rel} already holds different content (sha256 {rest_sha}); lane records are append-only — give the changed small a new record_path"
                        ));
                    }
                    (sha, Some(raw), Some(rel), None, "unchanged".to_string())
                } else {
                    (sha, Some(raw), Some(rel), None, "ingested".to_string())
                }
            }
        };
        if let Some(rel) = &landed_rel {
            planned_dests.insert(rel.clone(), sha256.clone());
        }
        let value = match (&landed_rel, &pointer) {
            (Some(rel), _) => rel.clone(),
            (None, Some(p)) => p.clone(),
            (None, None) => unreachable!("every item has a landed path or a pointer"),
        };
        let claim_id = format!("lane-{lane}-{}", &sha256[..16]);
        let mut claim = serde_json::json!({
            "id": claim_id,
            "subject": lane,
            "predicate": predicate,
            "value": value,
            "kind": "state",
            "source": manifest_source,
            "recorded_at": recorded_at,
            "supersedes": null,
            "confidence": null,
            "sha256": sha256,
        });
        if let Some(c) = claimed {
            claim["content_label"] = serde_json::Value::String(c.as_str().to_string());
            if !evidence.trim().is_empty() {
                claim["label_evidence"] = serde_json::Value::String(evidence.to_string());
            }
        }
        // Claim-level idempotence: a standing (id, predicate,
        // value) is not re-appended; a binary whose claim
        // already stands reports pointer_unchanged.
        let triple = (
            claim_id,
            predicate.to_string(),
            claim["value"].as_str().unwrap_or("").to_string(),
        );
        let status = if existing_triples.contains(&triple) {
            match status.as_str() {
                "pointer_recorded" => "pointer_unchanged".to_string(),
                _ => status,
            }
        } else {
            existing_triples.insert(triple);
            status
        };
        planned.push(Planned {
            record_path: item.record_path.clone(),
            class: item.class.clone(),
            predicate,
            sha256,
            bytes,
            landed_rel,
            pointer,
            status,
            claim,
        });
    }

    // ---- phase 1b: B1 law over the resulting claims file -----------
    let mut seen: HashSet<(String, String, String)> = existing_claims
        .iter()
        .map(|c| (c.id.clone(), c.predicate.clone(), c.value.clone()))
        .collect();
    let mut new_claims: Vec<&Planned> = Vec::new();
    for p in &planned {
        let triple = (
            p.claim["id"].as_str().unwrap_or("").to_string(),
            p.predicate.to_string(),
            p.claim["value"].as_str().unwrap_or("").to_string(),
        );
        if seen.insert(triple) {
            new_claims.push(p);
        }
    }
    let mut candidate_text = existing_text.clone();
    if !candidate_text.is_empty() && !candidate_text.ends_with('\n') {
        candidate_text.push('\n');
    }
    for p in &new_claims {
        candidate_text.push_str(&serde_json::to_string(&p.claim).map_err(|e| e.to_string())?);
        candidate_text.push('\n');
    }
    let (candidate_claims, refusals) =
        parse_claims_file(&repo_name, &claims_rel, &candidate_text, origin)?;
    if !refusals.is_empty() {
        let named: Vec<String> = refusals
            .iter()
            .map(|r| {
                format!(
                    "{}: {}",
                    r.claim_id.as_deref().unwrap_or("<no id>"),
                    r.reason
                )
            })
            .collect();
        return Err(format!("lane_ingest_label_refused: {}", named.join("; ")));
    }
    let claims_total_for_lane = candidate_claims
        .iter()
        .filter(|c| c.subject == lane)
        .count();

    // ---- phase 2: writes --------------------------------------------
    for p in &planned {
        if p.status != "ingested" {
            continue;
        }
        let rel = p.landed_rel.as_ref().expect("text item has a landed path");
        let dest = root_abs.join(rel);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("lane_ingest_dest_unwritable: {rel}: {e}"))?;
        }
        let bytes = p.bytes.as_ref().expect("text item has bytes");
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&dest)
        {
            Ok(mut f) => {
                use std::io::Write;
                f.write_all(bytes)
                    .map_err(|e| format!("lane_ingest_dest_unwritable: {rel}: {e}"))?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                // Lost a race with a concurrent ingest: the
                // append-only check decides.
                let at_rest = std::fs::read(&dest)
                    .map_err(|e| format!("lane_ingest_dest_unreadable: {rel}: {e}"))?;
                if crate::content_sha256(&at_rest) != p.sha256 {
                    return Err(format!(
                        "lane_ingest_append_only_violation: {rel} already holds different content; lane records are append-only"
                    ));
                }
            }
            Err(e) => {
                return Err(format!("lane_ingest_dest_unwritable: {rel}: {e}"));
            }
        }
    }
    if !new_claims.is_empty() {
        if let Some(parent) = claims_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("lane_ingest_claims_unwritable: {e}"))?;
        }
        let mut addition = String::new();
        if !existing_text.is_empty() && !existing_text.ends_with('\n') {
            addition.push('\n');
        }
        for p in &new_claims {
            addition.push_str(&serde_json::to_string(&p.claim).map_err(|e| e.to_string())?);
            addition.push('\n');
        }
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&claims_path)
            .map_err(|e| format!("lane_ingest_claims_unwritable: {e}"))?;
        f.write_all(addition.as_bytes())
            .map_err(|e| format!("lane_ingest_claims_unwritable: {e}"))?;
    }

    Ok(IngestReport {
        lane,
        records_repo: root_abs.to_string_lossy().to_string(),
        items: planned
            .iter()
            .map(|p| ItemReport {
                record_path: p.record_path.clone(),
                class: p.class.clone(),
                sha256: p.sha256.clone(),
                status: p.status.clone(),
                landed_path: p
                    .landed_rel
                    .clone()
                    .unwrap_or_else(|| p.pointer.clone().unwrap_or_default()),
            })
            .collect(),
        claims_added: new_claims.len(),
        claims_total_for_lane,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roadmap::Lane;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn tmp_dir(name: &str) -> PathBuf {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "bloch-lane-ingest-{}-{n}-{name}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_manifest(dir: &Path, json: &str) -> PathBuf {
        let p = dir.join("manifest.json");
        std::fs::write(&p, json).unwrap();
        p
    }

    const EPOCH: i64 = 1_767_225_600; // 2026-12-15T00:00:00Z-ish

    #[test]
    fn text_bundle_lands_and_claims() {
        let bundle = tmp_dir("bundle");
        std::fs::write(bundle.join("record.md"), "# Record\n\nproof text\n").unwrap();
        std::fs::write(bundle.join("run.log"), "line one\nline two\n").unwrap();
        let manifest = write_manifest(
            &bundle,
            r#"{"lane":"lane-x","items":[
              {"class":"record-small","source_path":"record.md","record_path":"RECORD.md"},
              {"class":"log","source_path":"run.log","record_path":"logs/run.log"}
            ]}"#,
        );
        let repo = tmp_dir("repo");
        let report = ingest_bundle(&repo, &manifest, EPOCH).unwrap();
        assert_eq!(report.claims_added, 2);
        assert_eq!(report.claims_total_for_lane, 2);
        assert_eq!(report.items[0].status, "ingested");
        assert_eq!(report.items[0].landed_path, ".ai/memory/lane-x/RECORD.md");
        assert_eq!(
            report.items[1].landed_path,
            ".ai/memory/lane-x/logs/run.log.md"
        );
        let landed = repo.join(".ai/memory/lane-x/RECORD.md");
        assert_eq!(
            std::fs::read_to_string(&landed).unwrap(),
            "# Record\n\nproof text\n"
        );
        let claims = std::fs::read_to_string(repo.join(".ai/memory/claims.jsonl")).unwrap();
        assert!(claims.contains("\"predicate\":\"lane_record\""), "{claims}");
        assert!(claims.contains("\"predicate\":\"lane_log\""), "{claims}");
        assert!(claims.contains("\"subject\":\"lane-x\""), "{claims}");
        // The landed entries parse back under B1 law.
        let (parsed, refusals) =
            parse_claims_file("repo", ".ai/memory/claims.jsonl", &claims, Lane::General).unwrap();
        assert_eq!(parsed.len(), 2);
        assert!(refusals.is_empty());
    }

    #[test]
    fn reingest_is_a_noop() {
        let bundle = tmp_dir("bundle2");
        std::fs::write(bundle.join("record.md"), "body\n").unwrap();
        let manifest = write_manifest(
            &bundle,
            r#"{"lane":"lane-y","items":[
              {"class":"record-small","source_path":"record.md","record_path":"RECORD.md"},
              {"class":"binary","record_path":"proof/frame.png","pointer":"hf:NTRanch/example/frame.png","sha256":"abababababababababababababababababababababababababababababababab"}
            ]}"#,
        );
        let repo = tmp_dir("repo2");
        let first = ingest_bundle(&repo, &manifest, EPOCH).unwrap();
        assert_eq!(first.claims_added, 2);
        let claims_before = std::fs::read(repo.join(".ai/memory/claims.jsonl")).unwrap();
        let second = ingest_bundle(&repo, &manifest, EPOCH).unwrap();
        assert_eq!(second.claims_added, 0);
        assert_eq!(second.items[0].status, "unchanged");
        assert_eq!(second.items[1].status, "pointer_unchanged");
        let claims_after = std::fs::read(repo.join(".ai/memory/claims.jsonl")).unwrap();
        assert_eq!(claims_before, claims_after, "re-ingest must not append");
    }

    #[test]
    fn binary_is_pointer_only_and_unpointed_is_refused() {
        let bundle = tmp_dir("bundle3");
        let repo = tmp_dir("repo3");
        // Unpointed binary refuses by name, writes nothing.
        let bad = write_manifest(
            &bundle,
            r#"{"lane":"lane-z","items":[
              {"class":"binary","record_path":"proof/a.png","sha256":"cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd"}
            ]}"#,
        );
        let err = ingest_bundle(&repo, &bad, EPOCH).unwrap_err();
        assert!(err.contains("lane_ingest_binary_unpointed"), "{err}");
        assert!(!repo.join(".ai/memory/claims.jsonl").exists());
        // Pointed binary: claim only, no file lands.
        let good = write_manifest(
            &bundle,
            r#"{"lane":"lane-z","items":[
              {"class":"binary","record_path":"proof/a.png","pointer":"repo:proof/a.png","sha256":"cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd"}
            ]}"#,
        );
        let report = ingest_bundle(&repo, &good, EPOCH).unwrap();
        assert_eq!(report.items[0].status, "pointer_recorded");
        assert!(!repo.join(".ai/memory/lane-z/proof/a.png").exists());
        assert!(!repo.join(".ai/memory/lane-z/proof/a.png.md").exists());
        let claims = std::fs::read_to_string(repo.join(".ai/memory/claims.jsonl")).unwrap();
        assert!(
            claims.contains("\"predicate\":\"lane_binary_pointer\""),
            "{claims}"
        );
        assert!(claims.contains("repo:proof/a.png"), "{claims}");
    }

    #[test]
    fn mislabelled_bundle_is_refused_by_name_and_writes_nothing() {
        let bundle = tmp_dir("bundle4");
        std::fs::write(bundle.join("record.md"), "body\n").unwrap();
        // Records repo is restricted-lane; the bundle asserts
        // sfw with no evidence -> B1 law decides nsfw -> the
        // asserted label is a crossing, refused by name.
        let repo = tmp_dir("repo4");
        std::fs::create_dir_all(repo.join(".ai")).unwrap();
        std::fs::write(repo.join(".ai/lane"), "lane: restricted\n").unwrap();
        let manifest = write_manifest(
            &bundle,
            r#"{"lane":"lane-w","content_label":"sfw","items":[
              {"class":"record-small","source_path":"record.md","record_path":"RECORD.md"}
            ]}"#,
        );
        let err = ingest_bundle(&repo, &manifest, EPOCH).unwrap_err();
        assert!(err.contains("lane_ingest_label_refused"), "{err}");
        assert!(err.contains("claim_label_crossing_refused"), "{err}");
        assert!(!repo.join(".ai/memory/claims.jsonl").exists());
        assert!(!repo.join(".ai/memory/lane-w/RECORD.md").exists());
    }

    #[test]
    fn hash_mismatch_and_nontext_and_changed_content_refuse() {
        let bundle = tmp_dir("bundle5");
        std::fs::write(bundle.join("record.md"), "body\n").unwrap();
        std::fs::write(bundle.join("blob.bin"), [0xffu8, 0xfe, 0x00, 0x01]).unwrap();
        let repo = tmp_dir("repo5");
        let bad_hash = write_manifest(
            &bundle,
            r#"{"lane":"lane-v","items":[
              {"class":"record-small","source_path":"record.md","record_path":"RECORD.md","sha256":"0000000000000000000000000000000000000000000000000000000000000000"}
            ]}"#,
        );
        let err = ingest_bundle(&repo, &bad_hash, EPOCH).unwrap_err();
        assert!(err.contains("lane_ingest_hash_mismatch"), "{err}");
        let nontext = write_manifest(
            &bundle,
            r#"{"lane":"lane-v","items":[
              {"class":"log","source_path":"blob.bin","record_path":"blob.log"}
            ]}"#,
        );
        let err = ingest_bundle(&repo, &nontext, EPOCH).unwrap_err();
        assert!(err.contains("lane_ingest_not_text"), "{err}");
        // Ingest, then change the source under the same
        // record_path: append-only refusal.
        let good = write_manifest(
            &bundle,
            r#"{"lane":"lane-v","items":[
              {"class":"record-small","source_path":"record.md","record_path":"RECORD.md"}
            ]}"#,
        );
        ingest_bundle(&repo, &good, EPOCH).unwrap();
        std::fs::write(bundle.join("record.md"), "changed body\n").unwrap();
        let err = ingest_bundle(&repo, &good, EPOCH).unwrap_err();
        assert!(err.contains("lane_ingest_append_only_violation"), "{err}");
    }

    #[test]
    fn oversize_text_refuses_by_name() {
        let bundle = tmp_dir("bundle6");
        std::fs::write(bundle.join("big.log"), "0123456789abcdef").unwrap();
        let manifest = write_manifest(
            &bundle,
            r#"{"lane":"lane-u","items":[
              {"class":"log","source_path":"big.log","record_path":"big.log"}
            ]}"#,
        );
        let repo = tmp_dir("repo6");
        let err = ingest_bundle_with_cap(&repo, &manifest, EPOCH, 8).unwrap_err();
        assert!(err.contains("lane_ingest_item_too_large"), "{err}");
    }

    #[test]
    fn malformed_manifest_fails_loudly() {
        let bundle = tmp_dir("bundle7");
        let manifest = write_manifest(&bundle, "{\"lane\": 7, \"items\": []}");
        let repo = tmp_dir("repo7");
        let err = ingest_bundle(&repo, &manifest, EPOCH).unwrap_err();
        assert!(err.contains("lane_ingest_manifest_invalid"), "{err}");
        let bad_class = write_manifest(
            &bundle,
            r#"{"lane":"lane-t","items":[{"class":"video","record_path":"v.mp4"}]}"#,
        );
        let err = ingest_bundle(&repo, &bad_class, EPOCH).unwrap_err();
        assert!(err.contains("lane_ingest_unknown_class"), "{err}");
    }
}

//! Journal integration tests (design: docs/journal.md).
//!
//! Half validation, half adversarial, per estate practice.
//! The staleness fixture builds real SCIP indexes with a
//! hand-rolled protobuf encoder (field numbers per the SCIP
//! schema) so the verdicts run against the same bytes the
//! production parser reads.

use bloch::journal::{
    append_promotion, anchored_entries, check_anchors, fold_journal, journal_cache,
    journal_summary_section, staleness_verdicts, verify_journal, PromotionRecord,
    StalenessVerdict,
};
use bloch::{scip_definitions_from_bytes, validate_scip_index_against_tree, write_memory_summary};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

fn tmp_repo(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "bloch-journal-it-{}-{}",
        std::process::id(),
        tag
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join(".ai/memory")).unwrap();
    dir
}

fn record(body: &str, target: &str, at: i64) -> PromotionRecord {
    let stamped = bloch::stamp_proposal_hash(
        &format!(
            "---\norigin_lane: general\ncontent_label: sfw\nevidence: integration test\n---\n{body}"
        ),
    );
    let bound = bloch::verify_proposal_hash(&stamped).unwrap();
    PromotionRecord {
        at_epoch: at,
        target: target.to_string(),
        sha256: bound.clone(),
        proposed_sha256: bound,
        promoter: "pax".to_string(),
        origin_lane: "general".to_string(),
        content_label: "sfw".to_string(),
        via: "cli".to_string(),
        attestation_fields: vec![("attestation".to_string(), "none".to_string())],
        promote_commit: "none".to_string(),
        anchors: vec![],
        anchor_check: String::new(),
        anchors_verified: false,
        anchors_unresolved: vec![],
        env: None,
        supersedes: None,
        body: stamped,
    }
}

// ---------------------------------------------------------------------
// Validation: summary regeneration is complete and twin-run stable.
// ---------------------------------------------------------------------

#[test]
fn summary_regen_is_complete_and_twin_run_stable() {
    let root = tmp_repo("summary");
    let mut names = Vec::new();
    for i in 0..3 {
        names.push(
            append_promotion(
                &root,
                &record(&format!("finding number {i}"), "patterns.md", 1_700_000_000 + i * 60),
            )
            .unwrap(),
        );
    }
    let section_a = journal_summary_section(&root);
    let section_b = journal_summary_section(&root);
    assert_eq!(section_a, section_b, "journal-derived section must be byte-stable");
    for name in &names {
        let short = &name[name.len() - 15..name.len() - 3];
        assert!(section_a.contains(short), "entry {name} missing from summary:\n{section_a}");
    }
    assert!(section_a.contains("3 live"), "{section_a}");
    // The full summary writer carries the section too.
    let mut cache = bloch::CachedMap {
        root: root.to_string_lossy().to_string(),
        timestamp: 0,
        generation: 0,
        kind: "code".to_string(),
        files: vec![],
        edges: HashMap::new(),
        file_languages: HashMap::new(),
        defs: HashMap::new(),
        def_lines: HashMap::new(),
        refs: HashMap::new(),
        symbol_defs: HashMap::new(),
        symbol_refs: HashMap::new(),
        roadmap: None,
        tasks: None,
        journal: journal_cache(&root),
    };
    write_memory_summary(&root, &cache).unwrap();
    let s1 = fs::read_to_string(root.join(".ai/memory/bloch-summary.md")).unwrap();
    cache.timestamp = 999; // legacy volatile field; the journal part must not move
    write_memory_summary(&root, &cache).unwrap();
    let s2 = fs::read_to_string(root.join(".ai/memory/bloch-summary.md")).unwrap();
    let journal_part = |s: &str| s.split("## Journal").nth(1).unwrap().to_string();
    assert_eq!(journal_part(&s1), journal_part(&s2));
    let cache_a = journal_cache(&root).unwrap();
    let cache_b = journal_cache(&root).unwrap();
    assert_eq!(cache_a.digest, cache_b.digest);
    assert_eq!(cache_a.live, 3);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn fold_then_verify_and_summary_reflects_checkpoint() {
    let root = tmp_repo("fold");
    for i in 0..5 {
        append_promotion(&root, &record(&format!("entry {i}"), "patterns.md", 1_700_000_000 + i * 60)).unwrap();
    }
    let (ckpt, moved) = fold_journal(&root, 2, 1_700_001_000).unwrap();
    assert_eq!(moved, 3);
    let report = verify_journal(&root).unwrap();
    assert_eq!(report.live, 3, "2 promotions + 1 checkpoint stay live");
    assert_eq!(report.folded, 3);
    assert_eq!(report.checkpoints, 1);
    let section = journal_summary_section(&root);
    assert!(section.contains("folded 3 entries"), "{section}");
    assert!(section.contains(&ckpt[ckpt.len() - 15..ckpt.len() - 3]), "{section}");
    let _ = fs::remove_dir_all(&root);
}

// ---------------------------------------------------------------------
// Adversarial: tamper, collision, fold-without-checkpoint.
// (Unit-level twins live in src/journal.rs; these run the
// public surface end to end.)
// ---------------------------------------------------------------------

#[test]
fn edited_entry_is_refused_by_name() {
    let root = tmp_repo("tamper");
    let name = append_promotion(&root, &record("original finding", "patterns.md", 1_700_000_000)).unwrap();
    let path = root.join(".ai/memory/journal").join(&name);
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text.replace("original finding", "rewritten history")).unwrap();
    let err = verify_journal(&root).unwrap_err();
    assert!(err.contains("journal_body_hash_mismatch"), "{err}");
    assert!(err.contains(&name), "{err}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn deleting_an_entry_breaks_the_chain_by_name() {
    let root = tmp_repo("delete");
    append_promotion(&root, &record("first", "patterns.md", 1_700_000_000)).unwrap();
    let second = append_promotion(&root, &record("second", "patterns.md", 1_700_000_060)).unwrap();
    let first_path = root
        .join(".ai/memory/journal")
        .read_dir()
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.file_name().unwrap().to_string_lossy() != second)
        .unwrap();
    fs::remove_file(&first_path).unwrap();
    let err = verify_journal(&root).unwrap_err();
    assert!(err.contains("journal_chain_broken"), "{err}");
    let _ = fs::remove_dir_all(&root);
}

// ---------------------------------------------------------------------
// SCIP fixture: scripted rename / move / signature change /
// deletion across two commits; verdicts must match ground
// truth exactly. Index bytes are real SCIP protobuf.
// ---------------------------------------------------------------------

fn varint(mut v: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            out.push(b);
            return out;
        }
        out.push(b | 0x80);
    }
}

fn field_bytes(num: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = varint(((num as u64) << 3) | 2);
    out.extend(varint(payload.len() as u64));
    out.extend(payload);
    out
}

fn field_str(num: u32, s: &str) -> Vec<u8> {
    field_bytes(num, s.as_bytes())
}

fn occurrence(symbol: &str, range: [i32; 4]) -> Vec<u8> {
    let mut packed = Vec::new();
    for v in range {
        packed.extend(varint(v as u32 as u64));
    }
    let mut msg = field_bytes(1, &packed);
    msg.extend(field_str(2, symbol));
    msg.extend(varint((3 << 3) | 0)); // symbol_roles varint field
    msg.extend(varint(1));
    msg
}

fn document(path: &str, symbols: &[(&str, [i32; 4])]) -> Vec<u8> {
    let mut msg = field_str(2, path);
    for (sym, range) in symbols {
        msg.extend(field_bytes(3, &occurrence(sym, *range)));
        msg.extend(field_bytes(4, &field_str(1, sym)));
    }
    msg
}

fn index(docs: Vec<Vec<u8>>) -> Vec<u8> {
    let mut msg = Vec::new();
    for d in docs {
        msg.extend(field_bytes(2, &d));
    }
    msg
}

const KEEP: &str = "rust-analyzer cargo fix 0.1.0 fix/keep().";
const CHANGE: &str = "rust-analyzer cargo fix 0.1.0 fix/change().";
const MOVE: &str = "rust-analyzer cargo fix 0.1.0 fix/moved().";
const SIG_OLD: &str = "rust-analyzer cargo fix 0.1.0 fix/sig(a: i32).";
const SIG_NEW: &str = "rust-analyzer cargo fix 0.1.0 fix/sig(a: i32, b: i32).";
const GONE: &str = "rust-analyzer cargo fix 0.1.0 fix/gone().";
const FORGED: &str = "rust-analyzer cargo fix 0.1.0 fix/never_existed().";

fn index_a() -> Vec<u8> {
    index(vec![document(
        "src/lib.rs",
        &[
            (KEEP, [0, 0, 2, 0]),
            (CHANGE, [4, 0, 6, 0]),
            (MOVE, [8, 0, 10, 0]),
            (SIG_OLD, [12, 0, 14, 0]),
            (GONE, [16, 0, 18, 0]),
        ],
    )])
}

fn index_b() -> Vec<u8> {
    index(vec![
        document(
            "src/lib.rs",
            &[
                (KEEP, [0, 0, 2, 0]),
                (CHANGE, [5, 0, 9, 0]), // same symbol+file, new range
                (SIG_NEW, [12, 0, 14, 0]),
            ],
        ),
        document("src/other.rs", &[(MOVE, [0, 0, 2, 0])]),
    ])
}

#[test]
fn staleness_verdicts_match_scripted_ground_truth() {
    let base = scip_definitions_from_bytes(&index_a());
    let head = scip_definitions_from_bytes(&index_b());
    let anchors = vec![
        KEEP.to_string(),
        CHANGE.to_string(),
        MOVE.to_string(),
        SIG_OLD.to_string(),
        GONE.to_string(),
        FORGED.to_string(),
    ];
    let verdicts: HashMap<String, StalenessVerdict> =
        staleness_verdicts(Some(&base), Some(&head), &anchors)
            .into_iter()
            .collect();
    assert_eq!(verdicts[KEEP], StalenessVerdict::Unchanged);
    assert_eq!(verdicts[CHANGE], StalenessVerdict::Changed);
    assert_eq!(verdicts[MOVE], StalenessVerdict::Moved);
    // Signature change: the old descriptor is GONE and the
    // new descriptor is named as its successor (design §8).
    match &verdicts[SIG_OLD] {
        StalenessVerdict::Gone { successor } => {
            assert_eq!(successor.as_deref(), Some(SIG_NEW));
        }
        other => panic!("signature change must be GONE+successor, got {other:?}"),
    }
    assert_eq!(verdicts[GONE], StalenessVerdict::Gone { successor: None });
    assert_eq!(verdicts[FORGED], StalenessVerdict::Gone { successor: None });
    // No index at all: everything UNVERIFIED, never a guess.
    let verdicts = staleness_verdicts(None, Some(&head), &anchors);
    assert!(verdicts.iter().all(|(_, v)| *v == StalenessVerdict::Unverified));
}

#[test]
fn wrong_commit_index_is_refused_by_validation() {
    // Tree B (the commit index_b was built from) validates.
    let tree_b = tmp_repo("treeb");
    fs::create_dir_all(tree_b.join("src")).unwrap();
    fs::write(tree_b.join("src/lib.rs"), (0..20).map(|i| format!("// {i}\n")).collect::<String>()).unwrap();
    fs::write(tree_b.join("src/other.rs"), "// a\n// b\n// c\n").unwrap();
    validate_scip_index_against_tree(&index_b(), &tree_b).unwrap();
    // The same index presented for tree A — which lacks
    // src/other.rs entirely — is refused by name: the
    // wrong-commit defence (design §8).
    let tree_a = tmp_repo("treea");
    fs::create_dir_all(tree_a.join("src")).unwrap();
    fs::write(tree_a.join("src/lib.rs"), (0..20).map(|i| format!("// {i}\n")).collect::<String>()).unwrap();
    let err = validate_scip_index_against_tree(&index_b(), &tree_a).unwrap_err();
    assert!(err.contains("journal_staleness_index_mismatch"), "{err}");
    let _ = fs::remove_dir_all(&tree_a);
    let _ = fs::remove_dir_all(&tree_b);
}

#[test]
fn forged_anchor_is_flagged_not_passed_at_check() {
    // A repo with a fresh index: the real symbol verifies,
    // the forged one is named unresolved (design §7.2 —
    // flagged warning, never a silent pass, never a refusal
    // of the promotion itself).
    let root = tmp_repo("forged");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), (0..20).map(|i| format!("// {i}\n")).collect::<String>()).unwrap();
    fs::write(root.join("index.scip"), index_a()).unwrap();
    let check = check_anchors(&root, &[KEEP.to_string(), FORGED.to_string()]);
    assert_eq!(check.state, "partial");
    assert!(check.verified);
    assert_eq!(check.unresolved, vec![FORGED.to_string()]);
    let check = check_anchors(&root, &[KEEP.to_string()]);
    assert_eq!(check.state, "verified");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn anchored_entries_round_trip_through_journal() {
    let root = tmp_repo("anchored");
    let mut rec = record("anchored finding", "patterns.md", 1_700_000_000);
    rec.anchors = vec![KEEP.to_string()];
    rec.anchor_check = "no-index".to_string();
    append_promotion(&root, &rec).unwrap();
    append_promotion(&root, &record("unanchored", "patterns.md", 1_700_000_060)).unwrap();
    let anchored = anchored_entries(&root);
    assert_eq!(anchored.len(), 1);
    assert_eq!(anchored[0].1, vec![KEEP.to_string()]);
    let _ = fs::remove_dir_all(&root);
}

// Keep Path referenced (used by helpers in future tranches).
#[allow(dead_code)]
fn _p(_: &Path) {}

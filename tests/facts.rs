//! Fact store (SQLite backend build, 2026-12-15): the store's
//! contracts over a real SQLite file — append-only log with
//! supersession resolved in the store, artefact resolution
//! (resolved / absent / not_indexed are distinct), label law at
//! read, the dedup verb, and generation diffs.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use bloch::facts::{
    name_key, ArtefactInput, FactFilter, FactInput, FactStore, TaskInput, SCHEMA_TRACKING,
};
use bloch::roadmap::ContentLabel;

static NEXT: AtomicU64 = AtomicU64::new(0);

fn tmp_db(name: &str) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let dir =
        std::env::temp_dir().join(format!("bloch-facts-it-{}-{n}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("facts.sqlite")
}

fn artefact(name: &str, state: &str, path: Option<&str>) -> ArtefactInput {
    ArtefactInput {
        name: name.to_string(),
        aliases: Vec::new(),
        kind: "tool".to_string(),
        canonical_path: path.map(|p| p.to_string()),
        machine: "primo".to_string(),
        state: state.to_string(),
        anchor: None,
        anchor_kind: None,
        provenance: "integration test census".to_string(),
        content_label: None,
        attributes: Vec::new(),
    }
}

#[test]
fn resolve_round_trip_and_state_change_is_history() {
    let db = tmp_db("resolve");
    let store = FactStore::open(&db).unwrap();
    store
        .transact(|s| {
            s.ingest_artefact(
                &artefact(
                    "record_seal_check",
                    "present",
                    Some("/opt/x/record_seal_check"),
                ),
                100,
            )
        })
        .unwrap();
    let a = store.resolve("Record Seal Check", false).unwrap();
    assert_eq!(a.status, "resolved");
    assert_eq!(
        a.canonical_path.as_deref(),
        Some("/opt/x/record_seal_check")
    );
    // A state change appends + supersedes; the current view moves,
    // the log keeps both.
    store
        .transact(|s| {
            s.ingest_artefact(
                &artefact(
                    "record_seal_check",
                    "moved",
                    Some("/opt/y/record_seal_check"),
                ),
                200,
            )
        })
        .unwrap();
    let b = store.resolve("record_seal_check", false).unwrap();
    assert_eq!(b.state.as_deref(), Some("moved"));
    let history = store
        .query_facts(
            &FactFilter {
                entity: Some(format!("artefact:{}", name_key("record_seal_check"))),
                attribute: Some("state".to_string()),
                ..Default::default()
            },
            false,
            false,
            10,
        )
        .unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history.iter().filter(|f| f.superseded).count(), 1);
}

#[test]
fn nsfw_artefact_is_invisible_to_general_clearance() {
    let db = tmp_db("labels");
    let store = FactStore::open(&db).unwrap();
    let mut input = artefact("boudoir", "installed", Some("/opt/boudoir/bin/boudoir"));
    input.content_label = Some("nsfw".to_string());
    store.transact(|s| s.ingest_artefact(&input, 100)).unwrap();
    let general = store.resolve("boudoir", false).unwrap();
    assert_eq!(general.status, "not_indexed", "existence must not leak");
    let cleared = store.resolve("boudoir", true).unwrap();
    assert_eq!(cleared.status, "resolved");
}

#[test]
fn reopen_persistence() {
    let db = tmp_db("wal");
    {
        let store = FactStore::open(&db).unwrap();
        store
            .append(
                &FactInput {
                    schema: SCHEMA_TRACKING.to_string(),
                    entity: "task:t".to_string(),
                    attribute: "state".to_string(),
                    value: "done".to_string(),
                    generation: None,
                    provenance: "test".to_string(),
                    learned_at: None,
                    content_label: ContentLabel::Sfw,
                },
                100,
            )
            .unwrap();
    }
    let store = FactStore::open(&db).unwrap();
    let status = store.status().unwrap();
    assert_eq!(status.facts, 1);
    assert_eq!(status.current_facts, 1);
    assert_eq!(status.tracking_facts, 1);
}

#[test]
fn dedup_catches_the_duplicate_and_clears_the_novel() {
    let db = tmp_db("dedup");
    let store = FactStore::open(&db).unwrap();
    store
        .transact(|s| {
            s.ingest_task(
                &TaskInput {
                    id: "mengto-cluster-b-skills".to_string(),
                    title: "MengTo cluster B skills adaptation".to_string(),
                    owner: Some("lane-b".to_string()),
                    state: "done".to_string(),
                    state_norm: "done".to_string(),
                    started_at: Some("2026-12-15T07:00:00Z".to_string()),
                    closed_at: Some("2026-12-15T08:00:00Z".to_string()),
                    record_path: Some("/records/mengto-b/RECORD.md".to_string()),
                    record_seal: Some("6fbc4a58".to_string()),
                    branch: None,
                    commit: None,
                    schedule: None,
                    note: None,
                    provenance: "integration test".to_string(),
                    attributes: Vec::new(),
                },
                100,
            )
        })
        .unwrap();
    // The B<->C collision shape: a second commission for the same
    // subject must come back done, with the record attached.
    let hit = store.dedup("MengTo cluster B skills", false).unwrap();
    assert_eq!(hit.verdict, "done");
    assert!(hit
        .matches
        .iter()
        .any(|m| m.record_path.as_deref() == Some("/records/mengto-b/RECORD.md")));
    let miss = store.dedup("quantum basket weaving index", false).unwrap();
    assert_eq!(miss.verdict, "no_match");
}

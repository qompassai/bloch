//! Lane-close ingest (B4): the `bloch lane-ingest` CLI face end
//! to end over a fixture bundle — landing, claims read-back via
//! `bloch memory claims`, and the duplicate-ingest no-op at the
//! CLI level. The library battery (refusals, label law,
//! idempotence) lives in `src/lane_ingest.rs`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn tmp_dir(name: &str) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "bloch-lane-ingest-it-{}-{n}-{name}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn bloch(args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_bloch"))
        .args(args)
        .output()
        .expect("run bloch");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn cli_ingest_then_readback_then_noop() {
    let bundle = tmp_dir("bundle");
    std::fs::write(
        bundle.join("BUILD-RECORD.md"),
        "# Fixture build\n\nsealed proof\n",
    )
    .unwrap();
    std::fs::write(bundle.join("build.log"), "compile ok\n").unwrap();
    let manifest = bundle.join("bundle.json");
    std::fs::write(
        &manifest,
        r#"{"lane":"fixture-lane-20261215","recorded_at":"2026-12-15","items":[
          {"class":"record-small","source_path":"BUILD-RECORD.md","record_path":"BUILD-RECORD.md"},
          {"class":"log","source_path":"build.log","record_path":"logs/build.log"},
          {"class":"binary","record_path":"proof/frame.png","pointer":"hf:NTRanch/fixture/frame.png","sha256":"efefefefefefefefefefefefefefefefefefefefefefefefefefefefefefefef"}
        ]}"#,
    )
    .unwrap();
    let repo = tmp_dir("records");
    let repo_s = repo.to_string_lossy().to_string();
    let manifest_s = manifest.to_string_lossy().to_string();

    let (ok, stdout, stderr) = bloch(&[
        "lane-ingest",
        "--lane-records",
        &repo_s,
        "--manifest",
        &manifest_s,
    ]);
    assert!(ok, "ingest failed: {stderr}");
    let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(report["lane"], "fixture-lane-20261215");
    assert_eq!(report["claims_added"], 3);
    assert_eq!(report["claims_total_for_lane"], 3);
    assert!(
        Path::new(&repo)
            .join(".ai/memory/fixture-lane-20261215/BUILD-RECORD.md")
            .is_file(),
        "record small landed"
    );
    assert!(
        Path::new(&repo)
            .join(".ai/memory/fixture-lane-20261215/logs/build.log.md")
            .is_file(),
        "log landed with .md suffix"
    );

    // Read-back through the claims face: provenance intact.
    let repo_root = repo_s.clone();
    let (ok, stdout, stderr) = bloch(&[
        "memory",
        "--root",
        &repo_root,
        "claims",
        "--subject",
        "fixture-lane-20261215",
    ]);
    assert!(ok, "claims read-back failed: {stderr}");
    assert!(stdout.contains("lane_record"), "{stdout}");
    assert!(stdout.contains("lane_log"), "{stdout}");
    assert!(stdout.contains("lane_binary_pointer"), "{stdout}");
    assert!(stdout.contains("hf:NTRanch/fixture/frame.png"), "{stdout}");

    // Duplicate ingest at the CLI: nothing added.
    let (ok, stdout, stderr) = bloch(&[
        "lane-ingest",
        "--lane-records",
        &repo_s,
        "--manifest",
        &manifest_s,
    ]);
    assert!(ok, "re-ingest failed: {stderr}");
    let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(report["claims_added"], 0);
    assert_eq!(report["items"][0]["status"], "unchanged");
    assert_eq!(report["items"][2]["status"], "pointer_unchanged");
}

#[test]
fn cli_refusal_exits_nonzero_and_names_the_reason() {
    let bundle = tmp_dir("badbundle");
    let manifest = bundle.join("bundle.json");
    std::fs::write(
        &manifest,
        r#"{"lane":"fixture-lane-bad","items":[
          {"class":"binary","record_path":"proof/x.png","sha256":"efefefefefefefefefefefefefefefefefefefefefefefefefefefefefefefef"}
        ]}"#,
    )
    .unwrap();
    let repo = tmp_dir("badrecords");
    let (ok, _stdout, stderr) = bloch(&[
        "lane-ingest",
        "--lane-records",
        &repo.to_string_lossy(),
        "--manifest",
        &manifest.to_string_lossy(),
    ]);
    assert!(!ok, "unpointed binary must refuse");
    assert!(stderr.contains("lane_ingest_binary_unpointed"), "{stderr}");
    assert!(!repo.join(".ai/memory/claims.jsonl").exists());
}

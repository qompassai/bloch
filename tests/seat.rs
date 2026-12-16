//! Seat registry (Phase C): surface agreement and the gate battery
//! over scratch git seats. The store's own unit battery lives in
//! `src/seat.rs`; these tests pin the faces (MCP tool definitions +
//! the `bloch seat` CLI) and run the commission's gates end to end:
//! scratch-seat divergence, overlap (colliding + disjoint control),
//! the unregistered sweep, and the label gate.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn tmp_dir(name: &str) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("bloch-seat-it-{}-{n}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn init_repo(dir: &Path) -> String {
    std::fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q", "-b", "main"]);
    git(dir, &["config", "user.email", "seat@test"]);
    git(dir, &["config", "user.name", "Seat Test"]);
    git(
        dir,
        &[
            "remote",
            "add",
            "origin",
            "https://example.invalid/seat-repo.git",
        ],
    );
    std::fs::write(dir.join("shared.txt"), "shared base\n").unwrap();
    std::fs::write(dir.join("disjoint.txt"), "disjoint base\n").unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", "base"]);
    git(dir, &["rev-parse", "HEAD"])
}

fn commit_file(dir: &Path, name: &str, body: &str, msg: &str) {
    std::fs::write(dir.join(name), body).unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", msg]);
}

fn bloch_cli(args: &[&str]) -> (bool, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_bloch"))
        .args(args)
        .output()
        .expect("run bloch CLI");
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

fn cli_json(args: &[&str]) -> serde_json::Value {
    let (ok, stdout, stderr) = bloch_cli(args);
    assert!(ok, "bloch {args:?} failed: {stderr}");
    serde_json::from_str(&stdout).expect("CLI output is JSON")
}

fn register(store: &Path, seat: &Path, purpose: &str) -> serde_json::Value {
    cli_json(&[
        "seat",
        "--store",
        &store.to_string_lossy(),
        "register",
        "--path",
        &seat.to_string_lossy(),
        "--purpose",
        purpose,
        "--tracker",
        "phase-c-gate",
    ])
}

#[test]
fn tool_definitions_carry_the_four_seat_tools() {
    let defs = bloch::server::tool_definitions();
    let tools = defs.as_array().expect("tool definitions array");
    assert_eq!(tools.len(), 29, "the bloch surface is 29 tools");
    let names: Vec<&str> = tools
        .iter()
        .map(|t| t["name"].as_str().expect("tool name"))
        .collect();
    for expected in ["seat_register", "seat_close", "seat_census", "seat_overlap"] {
        assert!(names.contains(&expected), "missing tool {expected}");
    }
}

/// The scratch-seat + overlap gates: seat1 plants a commit ahead of
/// base touching shared.txt; seat2 touches the same file; seat3 is
/// the disjoint control.
#[test]
fn scratch_seat_census_divergence_and_overlap_gates() {
    let dir = tmp_dir("gates");
    let repo = dir.join("repo");
    let base = init_repo(&repo);
    let seat1 = dir.join("seat1");
    let seat2 = dir.join("seat2");
    let seat3 = dir.join("seat3");
    git(
        &repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "s1",
            &seat1.to_string_lossy(),
            "HEAD",
        ],
    );
    git(
        &repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "s2",
            &seat2.to_string_lossy(),
            "HEAD",
        ],
    );
    git(
        &repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "s3",
            &seat3.to_string_lossy(),
            "HEAD",
        ],
    );
    // Register at divergence time (base = the shared base commit),
    // then plant the commits the census must measure.
    let store = dir.join("seats.json");
    let reg = register(&store, &seat1, "first scratch seat");
    assert_eq!(
        reg["base_commit"], base,
        "base defaults to head at registration"
    );
    assert_eq!(reg["branch"], "s1");
    assert_eq!(reg["repo_remote"], "https://example.invalid/seat-repo.git");
    assert_eq!(reg["state"], "live");
    register(&store, &seat2, "second scratch seat");
    register(&store, &seat3, "control scratch seat");

    commit_file(&seat1, "shared.txt", "seat1 edit\n", "seat1 touches shared");
    commit_file(&seat2, "shared.txt", "seat2 edit\n", "seat2 touches shared");
    commit_file(
        &seat3,
        "disjoint.txt",
        "seat3 edit\n",
        "seat3 touches disjoint",
    );
    // Uncommitted content in seat1: byte mass must show in census.
    std::fs::write(seat1.join("scratch.txt"), "12345").unwrap();

    // Census: seat1 shows ahead=1, the planted file in its touched
    // set, and the 5 uncommitted bytes.
    let census = cli_json(&["seat", "--store", &store.to_string_lossy(), "census"]);
    assert_eq!(census["count"], 3);
    let row1 = census["seats"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["seat"]["path"] == seat1.canonicalize().unwrap().to_string_lossy().as_ref())
        .expect("seat1 in census");
    assert_eq!(row1["live"]["ahead"], 1);
    assert_eq!(row1["live"]["behind"], 0);
    let touched: Vec<&str> = row1["live"]["touched_files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(touched.contains(&"shared.txt"), "touched: {touched:?}");
    assert!(touched.contains(&"scratch.txt"), "touched: {touched:?}");
    assert_eq!(row1["live"]["uncommitted_bytes"], 5);

    // Overlap: the colliding pair flags shared.txt; the control pair
    // (seat1 vs seat3) is empty.
    let overlap = cli_json(&[
        "seat",
        "--store",
        &store.to_string_lossy(),
        "overlap",
        "--a",
        &seat1.to_string_lossy(),
        "--b",
        &seat2.to_string_lossy(),
    ]);
    let shared: Vec<&str> = overlap["shared_files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(shared.contains(&"shared.txt"), "shared: {shared:?}");
    assert_eq!(overlap["level"], "file", "no SCIP store in the test env");
    // W1: the symbol level degrades explicitly, never silently — the
    // scratch seats' remote (example.invalid/seat-repo) has no
    // owner/repo pair, so both seats name their reason.
    assert_eq!(overlap["symbol_level"], "unavailable");
    assert_eq!(
        overlap["symbol_unavailable_reason"],
        "seat_a:no_repo_remote;seat_b:no_repo_remote"
    );
    assert_eq!(overlap["shared_symbols"].as_array().unwrap().len(), 0);
    assert_eq!(overlap["generation_a"], serde_json::Value::Null);
    assert_eq!(overlap["generation_b"], serde_json::Value::Null);
    let control = cli_json(&[
        "seat",
        "--store",
        &store.to_string_lossy(),
        "overlap",
        "--a",
        &seat1.to_string_lossy(),
        "--b",
        &seat3.to_string_lossy(),
    ]);
    assert_eq!(control["shared_files"].as_array().unwrap().len(), 0);
}

/// The unregistered gate: a seat-shaped directory under a swept root
/// that was never registered appears as UNREGISTERED; a registered
/// seat under the same root does not.
#[test]
fn sweep_reports_unregistered_seat_shaped_directories() {
    let dir = tmp_dir("sweep");
    let root = dir.join("seat-root");
    std::fs::create_dir_all(&root).unwrap();
    let registered = root.join("registered-seat");
    init_repo(&registered);
    let stray = root.join("stray-seat");
    init_repo(&stray);
    // A non-seat directory (no .git) is not seat-shaped: not reported.
    std::fs::create_dir_all(root.join("plain-dir")).unwrap();

    let store = dir.join("seats.json");
    register(&store, &registered, "registered under the swept root");
    let census = cli_json(&[
        "seat",
        "--store",
        &store.to_string_lossy(),
        "census",
        "--sweep-root",
        &root.to_string_lossy(),
    ]);
    let unreg: Vec<&str> = census["unregistered"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["path"].as_str().unwrap())
        .collect();
    assert_eq!(unreg.len(), 1, "unregistered: {unreg:?}");
    assert!(
        unreg[0].ends_with("stray-seat"),
        "the stray seat is the reported one: {unreg:?}"
    );
}

/// The label gate over the CLI face: a restricted-lane seat is absent
/// from a general census and present under all clearance.
#[test]
fn label_gate_over_the_cli() {
    let dir = tmp_dir("label");
    let repo = dir.join("repo");
    init_repo(&repo);
    std::fs::create_dir_all(repo.join(".ai")).unwrap();
    std::fs::write(repo.join(".ai").join("lane"), "lane: restricted\n").unwrap();
    let store = dir.join("seats.json");
    let reg = register(&store, &repo, "restricted-lane seat purpose");
    assert_eq!(reg["content_label"], "nsfw");
    let general = cli_json(&["seat", "--store", &store.to_string_lossy(), "census"]);
    assert_eq!(general["count"], 0, "nsfw seat leaks into general census");
    let all = cli_json(&[
        "seat",
        "--store",
        &store.to_string_lossy(),
        "census",
        "--clearance",
        "all",
    ]);
    assert_eq!(all["count"], 1);
}

/// Register refuses a path that does not exist, over the CLI face.
#[test]
fn cli_register_refuses_missing_path() {
    let dir = tmp_dir("missing");
    let store = dir.join("seats.json");
    let (ok, _stdout, stderr) = bloch_cli(&[
        "seat",
        "--store",
        &store.to_string_lossy(),
        "register",
        "--path",
        &dir.join("nope").to_string_lossy(),
        "--purpose",
        "x",
        "--tracker",
        "phase-c-gate",
    ]);
    assert!(!ok, "missing path must refuse");
    assert!(stderr.contains("invalid_seat"), "{stderr}");
}

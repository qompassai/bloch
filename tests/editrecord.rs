//! Edit-record module (NEW-1, storey 1): surface agreement and the
//! CLI face's round trip. The store's own gate battery (validation +
//! adversarial) lives in `src/editrecord.rs`; these tests pin the
//! module to bloch's faces — the MCP tool definitions and the
//! `bloch editrecord` CLI — so the faces cannot drift from the
//! store they front.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn tmp_dir(name: &str) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "bloch-editrecord-it-{}-{n}-{name}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn tool_definitions_carry_the_five_editrecord_tools() {
    let defs = bloch::server::tool_definitions();
    let tools = defs.as_array().expect("tool definitions array");
    assert_eq!(tools.len(), 19, "the bloch surface is 19 tools");
    let names: Vec<&str> = tools
        .iter()
        .map(|t| t["name"].as_str().expect("tool name"))
        .collect();
    for expected in [
        "editrecord_add",
        "editrecord_replace",
        "editrecord_remove",
        "editrecord_list",
        "editrecord_match",
    ] {
        assert!(names.contains(&expected), "missing tool {expected}");
    }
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

#[test]
fn cli_round_trip_add_match_replace_remove() {
    let dir = tmp_dir("round-trip");
    let store = dir.join("edit-records.json");
    let store_arg = store.to_string_lossy().to_string();

    let (ok, stdout, _) = bloch_cli(&[
        "editrecord",
        "--store",
        &store_arg,
        "add",
        "qwen4-ple",
        "--subject",
        "Qwen4-35B-A3B",
        "--answer",
        "Its PLE table is a separate GGUF file.",
        "--source",
        "engram review 2026-12-08",
    ]);
    assert!(ok, "add failed");
    let added: serde_json::Value = serde_json::from_str(&stdout).expect("add JSON");
    assert_eq!(added["id"], "qwen4-ple");
    assert_eq!(added["content_label"], "sfw");

    let (ok, stdout, _) = bloch_cli(&[
        "editrecord",
        "--store",
        &store_arg,
        "match",
        "What serves Qwen4-35B-A3B locally?",
    ]);
    assert!(ok, "match failed");
    let matched: serde_json::Value = serde_json::from_str(&stdout).expect("match JSON");
    assert_eq!(matched["count"], 1);
    assert_eq!(matched["matches"][0]["matched_subject"], "Qwen4-35B-A3B");

    let (ok, _, _) = bloch_cli(&[
        "editrecord",
        "--store",
        &store_arg,
        "replace",
        "qwen4-ple",
        "--subject",
        "Qwen4-35B-A3B",
        "--answer",
        "A corrected payload.",
        "--source",
        "engram review 2026-12-08",
    ]);
    assert!(ok, "replace failed");

    let (ok, stdout, _) = bloch_cli(&["editrecord", "--store", &store_arg, "list"]);
    assert!(ok, "list failed");
    let listed: serde_json::Value = serde_json::from_str(&stdout).expect("list JSON");
    assert_eq!(listed["count"], 1);
    assert_eq!(listed["records"][0]["answer"], "A corrected payload.");

    let (ok, _, _) = bloch_cli(&["editrecord", "--store", &store_arg, "remove", "qwen4-ple"]);
    assert!(ok, "remove failed");
    let (ok, stdout, _) = bloch_cli(&["editrecord", "--store", &store_arg, "list"]);
    assert!(ok);
    let listed: serde_json::Value = serde_json::from_str(&stdout).expect("list JSON");
    assert_eq!(listed["count"], 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_refuses_nsfw_and_absent_ids() {
    let dir = tmp_dir("refusals");
    let store = dir.join("edit-records.json");
    let store_arg = store.to_string_lossy().to_string();

    // Adversarial: an explicitly nsfw-claimed record is refused by
    // the label gate, with the refusal code on stderr, exit != 0.
    let (ok, _, stderr) = bloch_cli(&[
        "editrecord",
        "--store",
        &store_arg,
        "add",
        "walled-fact",
        "--subject",
        "walled subject",
        "--answer",
        "walled answer",
        "--source",
        "test",
        "--label",
        "nsfw",
        "--label-evidence",
        "it really is nsfw",
    ]);
    assert!(!ok, "nsfw add must fail");
    assert!(stderr.contains("nsfw_label_refused"), "{stderr}");

    // Adversarial: removing an absent id is a named error.
    let (ok, _, stderr) = bloch_cli(&["editrecord", "--store", &store_arg, "remove", "ghost"]);
    assert!(!ok, "absent remove must fail");
    assert!(stderr.contains("editrecord_not_found"), "{stderr}");
    let _ = std::fs::remove_dir_all(&dir);
}

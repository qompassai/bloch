//! The MCP Apps surface's protocol proof (SEP-1865), in the
//! gunsmith pilot's shape, plus the Bloch scope test.
//!
//! A scripted client drives the real binary over stdio through
//! two sessions against a fixture fleet:
//! - Session A declares `io.modelcontextprotocol/ui` in its
//!   client capabilities: discover must advertise the extension
//!   back, the rollup board must be listable and readable as a
//!   `ui://` resource with the Apps MIME type, and
//!   `tracker_rollup` must carry the `_meta.ui.resourceUri` link.
//! - Session B withholds the extension: `tracker_rollup` must
//!   still return the complete rollup as ordinary text,
//!   byte-identical to session A's — the App is an enhancement,
//!   never the only path.
//!
//! The Bloch scope test: the fixture carries cross-scope
//! records (an nsfw-labeled lessons file and an nsfw-labeled
//! outcome beside sfw ones). The board is rendered under the
//! fail-closed general clearance, so the scoped view must show
//! the sfw records and exclude the nsfw ones entirely — text,
//! ids, and counts alike.
//!
//! Plus adversarial reads: an unknown `ui://` URI is a typed
//! refusal, and a URI-less `resources/read` is refused at the
//! era guard.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use rmcp::ServerHandler;
use serde_json::{json, Value};

use bloch::app;
use bloch::server::{BlochHandler, McpServer, ServerConfig};

const TIMEOUT: Duration = Duration::from_secs(60);

// ---------- fixture fleet ----------

fn fixture_root(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "bloch-apps-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Two repos: `repo_a` (general lane, tracker + roadmap) and
/// `repo_b` (restricted lane, an nsfw lessons file beside an sfw
/// attempt-fix lesson). Returns (base, repo_a, repo_b, outcomes).
fn build_fleet(tag: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let base = fixture_root(tag);
    let repo_a = base.join("repo_a");
    let repo_b = base.join("repo_b");
    // repo_a: general lane, tracker generation 3, curated memory.
    let mem_a = repo_a.join(".ai").join("memory");
    std::fs::create_dir_all(mem_a.join("inbox")).unwrap();
    write(
        &mem_a.join("decisions.md"),
        "# Decisions\n\nThe widget sprocket decision: use sprockets everywhere.\n",
    );
    write(
        &repo_a.join("CHECKLIST.md"),
        "---\ntracker_generation: 3\n---\n# Checklist\n\n## Core\n- [x] Sprockets wired memory:decisions.md\n- [ ] Open item\n",
    );
    bloch::roadmap::bloch_init(&repo_a, Some(bloch::roadmap::RepoKind::App)).unwrap();

    // repo_b: restricted lane; bloch_init first (it never writes
    // lessons.md), then the classified lessons file.
    let mem_b = repo_b.join(".ai").join("memory");
    std::fs::create_dir_all(mem_b.join("inbox")).unwrap();
    write(&repo_b.join(".ai").join("lane"), "lane: restricted\n");
    bloch::roadmap::bloch_init(&repo_b, Some(bloch::roadmap::RepoKind::App)).unwrap();
    write(
        &mem_b.join("lessons.md"),
        "---\norigin_lane: restricted\ncontent_label: nsfw\nevidence: owner review 2026-10-27\n---\n# Lessons\n\n- adult scene pacing lesson: hold the beat two frames longer.\n",
    );
    write(
        &mem_b.join("inbox").join("1700000000-worker-attempt-fix-r-201.md"),
        "---\norigin_lane: restricted\ncontent_label: sfw\nevidence: lesson text is a rust build fix; reviewed\n---\n# Attempt fix — R-201\n\ncargo generics fix lesson: annotate the turbofish explicitly.\n",
    );
    let outcomes = base.join("outcomes.jsonl");
    (base, repo_a, repo_b, outcomes)
}

fn fixture_config(repo_a: &Path, repo_b: &Path, outcomes: &Path) -> ServerConfig {
    ServerConfig {
        profile: bloch::server::Profile::Full,
        index_dir: None,
        board_path: None,
        edit_records_path: None,
        seats_path: None,
        facts_path: None,
        ideas_path: None,
        leases_path: None,
        outcomes_path: Some(outcomes.to_path_buf()),
        policy_path: None,
        roots: vec![repo_a.to_path_buf(), repo_b.to_path_buf()],
        signet: None,
    }
}

fn record_outcomes(server: &mut McpServer) {
    for args in [
        json!({
            "outcome_id": "out-sfw-1", "server": "apps-fixture",
            "asked": "SFWASKEDMARKER build the widget", "result": "ok",
            "verification": "tool_checked", "origin_lane": "general",
            "content_label": "sfw", "evidence": "unit test fixture"
        }),
        json!({
            "outcome_id": "out-nsfw-1", "server": "apps-fixture",
            "asked": "NSFWASKEDMARKER adult production task", "result": "ok",
            "verification": "tool_checked", "origin_lane": "restricted",
            "content_label": "nsfw", "evidence": "owner review"
        }),
    ] {
        let out = server.call_tool("outcome_record", &args);
        assert!(out.is_ok(), "outcome_record refused: {out:?}");
    }
}

// ---------- scripted client ----------

struct Session {
    stdin: std::process::ChildStdin,
    lines: mpsc::Receiver<String>,
    next_id: i64,
    _child: Child,
}

fn spawn_server(repo_a: &Path, repo_b: &Path, outcomes: &Path) -> Session {
    // This suite drives the full surface (outcome_record writes
    // the fixture outcomes the board renders), so it arms the
    // full profile explicitly -- the compiled default is core.
    let mut child = Command::new(env!("CARGO_BIN_EXE_bloch"))
        .arg("serve")
        .arg("--profile")
        .arg("full")
        .arg("--root")
        .arg(repo_a)
        .arg("--root")
        .arg(repo_b)
        .arg("--outcomes")
        .arg(outcomes)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn bloch");
    let stdin = child.stdin.take().expect("stdin");
    let stdout = child.stdout.take().expect("stdout");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if tx.send(line.clone()).is_err() {
                        break;
                    }
                }
            }
        }
    });
    Session {
        stdin,
        lines: rx,
        next_id: 0,
        _child: child,
    }
}

fn meta(client_capabilities: Value) -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": client_capabilities,
    })
}

impl Session {
    fn rpc(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        let frame = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let mut line = serde_json::to_string(&frame).unwrap();
        line.push('\n');
        self.stdin.write_all(line.as_bytes()).unwrap();
        self.stdin.flush().unwrap();
        loop {
            let line = self
                .lines
                .recv_timeout(TIMEOUT)
                .unwrap_or_else(|_| panic!("no response to {method} within {TIMEOUT:?}"));
            let frame: Value = serde_json::from_str(&line).expect("response is JSON");
            if frame.get("id").and_then(Value::as_i64) == Some(id) {
                return frame;
            }
        }
    }

    fn discover(&mut self, client_capabilities: Value) -> Value {
        let frame = self.rpc(
            "server/discover",
            json!({"_meta": meta(client_capabilities)}),
        );
        assert!(frame.get("result").is_some(), "discover failed: {frame}");
        frame["result"].clone()
    }

    fn call(&mut self, name: &str, arguments: Value, caps: &Value) -> Value {
        let frame = self.rpc(
            "tools/call",
            json!({"name": name, "arguments": arguments, "_meta": meta(caps.clone())}),
        );
        let result = frame
            .get("result")
            .unwrap_or_else(|| panic!("no result: {frame}"));
        assert_ne!(
            result.get("isError").and_then(Value::as_bool),
            Some(true),
            "{name} errored: {frame}"
        );
        result.clone()
    }

    fn call_text(&mut self, name: &str, arguments: Value, caps: &Value) -> String {
        let result = self.call(name, arguments, caps);
        result["content"][0]["text"]
            .as_str()
            .expect("text content")
            .to_string()
    }
}

// ---------- validation half ----------

#[test]
fn capabilities_advertise_the_apps_extension() {
    let (base, repo_a, repo_b, outcomes) = build_fleet("caps");
    let server = McpServer::new(fixture_config(&repo_a, &repo_b, &outcomes)).unwrap();
    let handler = BlochHandler::new(server);
    let info = handler.get_info();
    let caps = &info.capabilities;
    assert!(caps.tools.is_some(), "tools capability kept");
    assert!(caps.resources.is_some(), "resources capability added");
    let extensions = caps.extensions.as_ref().expect("extensions advertised");
    let ui = extensions
        .get(app::UI_EXTENSION_ID)
        .expect("Apps extension advertised");
    assert_eq!(ui["mimeTypes"], json!([app::APP_MIME_TYPE]));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn board_renders_only_the_calling_scope() {
    // The Bloch scope test, unit level: cross-scope fixture
    // records in, scoped view out.
    let (base, repo_a, repo_b, outcomes) = build_fleet("scope-unit");
    let mut server = McpServer::new(fixture_config(&repo_a, &repo_b, &outcomes)).unwrap();
    record_outcomes(&mut server);
    let html = app::render_board(&mut server);
    // The sfw scope is rendered.
    assert!(html.contains("repo_a"), "tracker repo present");
    assert!(html.contains("out-sfw-1"), "sfw outcome present");
    assert!(html.contains("SFWASKEDMARKER"), "sfw outcome text present");
    // Exactly one lesson is visible: the sfw attempt-fix. The
    // nsfw lessons file contributes neither text nor count.
    assert!(
        html.contains("\"lessons_visible\":1"),
        "only the sfw lesson is counted: {html}"
    );
    assert!(
        html.contains("\"count\":1"),
        "outcome count covers visible rows only"
    );
    // Nothing nsfw-labeled reaches the view in any form.
    assert!(!html.contains("out-nsfw-1"), "nsfw outcome id leaked");
    assert!(
        !html.contains("NSFWASKEDMARKER"),
        "nsfw outcome text leaked"
    );
    assert!(
        !html.contains("adult scene pacing"),
        "nsfw lesson text leaked (roadmap recent_lessons must be omitted)"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn apps_session_negotiates_fetches_and_falls_back() {
    let (base, repo_a, repo_b, outcomes) = build_fleet("proto");
    let ui_caps = json!({
        "io.modelcontextprotocol/ui": {"mimeTypes": ["text/html;profile=mcp-app"]}
    });

    // Session A — the client declares the Apps extension.
    let mut a = spawn_server(&repo_a, &repo_b, &outcomes);
    let discovered = a.discover(ui_caps.clone());
    let extensions = &discovered["capabilities"]["extensions"];
    assert_eq!(
        extensions["io.modelcontextprotocol/ui"]["mimeTypes"],
        json!(["text/html;profile=mcp-app"]),
        "discover advertises the Apps extension: {discovered}"
    );
    assert!(
        discovered["capabilities"]["resources"].is_object(),
        "resources capability advertised"
    );

    // Cross-scope records, filed through the tool surface.
    a.call(
        "outcome_record",
        json!({
            "outcome_id": "out-sfw-1", "server": "apps-fixture",
            "asked": "SFWASKEDMARKER build the widget", "result": "ok",
            "verification": "tool_checked", "origin_lane": "general",
            "content_label": "sfw", "evidence": "protocol fixture"
        }),
        &ui_caps,
    );
    a.call(
        "outcome_record",
        json!({
            "outcome_id": "out-nsfw-1", "server": "apps-fixture",
            "asked": "NSFWASKEDMARKER adult production task", "result": "ok",
            "verification": "tool_checked", "origin_lane": "restricted",
            "content_label": "nsfw", "evidence": "owner review"
        }),
        &ui_caps,
    );

    let frame = a.rpc("resources/list", json!({"_meta": meta(ui_caps.clone())}));
    let resources = frame["result"]["resources"]
        .as_array()
        .expect("resources array");
    assert_eq!(resources.len(), 1, "exactly the board resource");
    let resource = &resources[0];
    assert_eq!(resource["uri"], app::BOARD_URI);
    assert_eq!(resource["mimeType"], app::APP_MIME_TYPE);
    assert_eq!(
        resource["_meta"]["ui"]["csp"]["connectDomains"],
        json!([]),
        "resource _meta.ui carries the no-external-origins CSP"
    );
    assert_eq!(resource["_meta"]["ui"]["permissions"], json!({}));

    let frame = a.rpc(
        "resources/read",
        json!({"uri": app::BOARD_URI, "_meta": meta(ui_caps.clone())}),
    );
    let contents = frame["result"]["contents"]
        .as_array()
        .expect("contents array");
    assert_eq!(contents.len(), 1);
    assert_eq!(contents[0]["mimeType"], app::APP_MIME_TYPE);
    let html = contents[0]["text"].as_str().expect("html text");
    assert!(html.contains("repo_a"), "board renders live fixture data");
    assert!(html.contains("id=\"board-data\""), "payload block present");
    // The Bloch scope test, protocol level: the scoped view
    // shows the sfw outcome and excludes every nsfw trace.
    assert!(html.contains("out-sfw-1"), "sfw outcome on the board");
    assert!(!html.contains("out-nsfw-1"), "nsfw outcome id leaked");
    assert!(
        !html.contains("NSFWASKEDMARKER"),
        "nsfw outcome text leaked"
    );
    assert!(
        !html.contains("adult scene pacing"),
        "nsfw lesson text leaked into the board"
    );

    let frame = a.rpc("tools/list", json!({"_meta": meta(ui_caps.clone())}));
    let tools = frame["result"]["tools"].as_array().expect("tools array");
    let rollup_tool = tools
        .iter()
        .find(|t| t["name"] == "tracker_rollup")
        .expect("tracker_rollup served");
    assert_eq!(
        rollup_tool["_meta"]["ui"]["resourceUri"],
        app::BOARD_URI,
        "the tool links its App resource"
    );

    let result_a = a.call("tracker_rollup", json!({}), &ui_caps);
    assert_eq!(
        result_a["_meta"]["ui"]["resourceUri"],
        app::BOARD_URI,
        "the backing tool's result carries the App link"
    );
    let text_a = result_a["content"][0]["text"]
        .as_str()
        .expect("text content")
        .to_string();
    assert!(text_a.contains("repo_a"), "rollup text is the fixture");
    drop(a);

    // Session B — the client withholds the extension entirely.
    let mut b = spawn_server(&repo_a, &repo_b, &outcomes);
    b.discover(json!({}));
    let text_b = b.call_text("tracker_rollup", json!({}), &json!({}));
    assert_eq!(
        text_a, text_b,
        "the tracker_rollup text is byte-identical with and without the extension"
    );
    drop(b);
    let _ = std::fs::remove_dir_all(&base);
}

// ---------- adversarial half ----------

#[test]
fn unknown_resource_read_is_a_typed_refusal() {
    let (base, repo_a, repo_b, outcomes) = build_fleet("refusal");
    let mut s = spawn_server(&repo_a, &repo_b, &outcomes);
    s.discover(json!({}));
    let frame = s.rpc(
        "resources/read",
        json!({"uri": "ui://bloch/nope", "_meta": meta(json!({}))}),
    );
    let error = frame.get("error").expect("error frame");
    assert_eq!(error["code"], -32602, "invalid params: {frame}");
    assert!(
        error["message"]
            .as_str()
            .unwrap_or("")
            .contains("unknown resource"),
        "message names the refusal: {frame}"
    );
    drop(s);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn read_without_uri_is_refused_at_the_guard() {
    let (base, repo_a, repo_b, outcomes) = build_fleet("guard");
    let mut s = spawn_server(&repo_a, &repo_b, &outcomes);
    s.discover(json!({}));
    let frame = s.rpc("resources/read", json!({"_meta": meta(json!({}))}));
    let error = frame.get("error").expect("error frame");
    assert_eq!(error["code"], -32602, "guard params error: {frame}");
    assert_eq!(error["message"], "resources/read requires a uri");
    drop(s);
    let _ = std::fs::remove_dir_all(&base);
}

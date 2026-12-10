//! The MCP Apps surface (SEP-1865, `io.modelcontextprotocol/ui`).
//!
//! One read-only App: the memory / tracker / roadmap rollup
//! board. The server advertises the Apps extension in its
//! capabilities, declares the board as an ordinary `ui://`
//! resource carrying the Apps MIME type, and links it from
//! `tracker_rollup` (the primary backing tool) via the tool's
//! `_meta.ui.resourceUri`. The HTML is a single self-contained
//! file (no external origins — the resource's `_meta.ui.csp`
//! allows none) rendered at read time from the server's live
//! state; when a host's bridge answers, the page can refresh
//! its tracker section by calling `tracker_rollup` through the
//! host.
//!
//! BLOCH LAW IS THE DESIGN HERE. Records are born classified
//! (origin lane, content label), and the board renders ONLY the
//! calling scope: a resource read carries no caller clearance,
//! so the board is rendered under the fail-closed default
//! clearance (`Clearance::GeneralOnly` — sfw-labeled records
//! only), by calling the same scoped tool handlers a general
//! caller would call (`tracker_rollup`, `roadmap_rollup`,
//! `outcome_list` with no clearance arguments). Nsfw-labeled
//! outcomes never enter the payload, an nsfw-labeled lessons
//! file's `recent_lessons` are omitted by `roadmap_rollup`
//! itself under this clearance, and the lesson/entry counts in
//! the payload count visible records only — a general-scope
//! view cannot learn that restricted material exists from this
//! surface.
//!
//! Graceful degradation is structural, not a fallback path:
//! the backing tools keep returning their complete results as
//! ordinary text whether or not the client declared the
//! extension, and their handlers never branch on the client's
//! capabilities. The App is an enhancement for hosts that
//! render it, never the only path to the data.
//!
//! Render bound: the board is computed from the in-memory index
//! plus the outcome store file — a resource read spawns no
//! sessions and no subprocesses.

use rmcp::model::{MetaObject, Resource};
use serde_json::{json, Map, Value};

use crate::server::{Clearance, McpServer};

/// The Apps extension identifier (SEP-1865).
pub const UI_EXTENSION_ID: &str = "io.modelcontextprotocol/ui";

/// The one Apps resource this server serves.
pub const BOARD_URI: &str = "ui://bloch/rollup-board";

/// The Apps profile MIME type the board is served as.
pub const APP_MIME_TYPE: &str = "text/html;profile=mcp-app";

/// The settings object advertised for the extension: the MIME
/// types this server can serve as Apps.
pub fn extension_settings() -> Map<String, Value> {
    let mut settings = Map::new();
    settings.insert(
        "mimeTypes".to_string(),
        json!(["text/html;profile=mcp-app"]),
    );
    settings
}

/// The resource-level `_meta` for the board: the Apps `ui`
/// object. The page is fully self-contained, so the CSP allows
/// no external origins of any kind and no host permissions are
/// requested.
pub fn resource_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert(
        "ui".to_string(),
        json!({
            "csp": {
                "connectDomains": [],
                "resourceDomains": [],
                "frameDomains": [],
                "baseUriDomains": [],
            },
            "permissions": {},
        }),
    );
    meta
}

/// The tool-level `_meta` linking a backing tool to its App
/// resource.
pub fn tool_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert("ui".to_string(), json!({"resourceUri": BOARD_URI}));
    meta
}

/// The board as a listable resource.
pub fn board_resource() -> Resource {
    let mut resource = Resource::new(BOARD_URI, "rollup-board");
    resource.title = Some("Memory / tracker / roadmap rollup board".to_string());
    resource.description = Some(
        "Bloch's memory, tracker, and roadmap rollups rendered as an MCP App: \
         per-repo tracker sections, roadmap phases and percent-green, the \
         visible outcome ledger tail, and visible lesson/entry counts. The \
         board is rendered under the fail-closed general clearance (sfw \
         records only) — nsfw-labeled records never reach this surface. The \
         same rollups are available as ordinary text from the tracker_rollup, \
         roadmap_rollup, and outcome_list tools."
            .to_string(),
    );
    resource.mime_type = Some(APP_MIME_TYPE.to_string());
    resource.meta = Some(resource_ui_meta());
    resource
}

/// Build the board payload from the server's live state, under
/// the fail-closed general clearance only (see module law).
/// Every section comes from the same scoped handlers the tools
/// serve, called with no clearance arguments — the surface can
/// therefore never widen what a general caller could read.
pub fn board_payload(server: &mut McpServer) -> Value {
    let tracker = server
        .call_tool("tracker_rollup", &json!({}))
        .unwrap_or_else(|e| json!({"error": e, "repos": []}));
    let roadmap = server
        .call_tool("roadmap_rollup", &json!({}))
        .unwrap_or_else(|e| json!({"error": e, "repos": []}));
    // The outcome store is optional configuration: unconfigured
    // is a stated absence on the board, never a render failure.
    let outcomes = match server.call_tool("outcome_list", &json!({})) {
        Ok(v) => v,
        Err(_) => json!({"configured": false, "count": 0, "outcomes": []}),
    };
    let clearance = Clearance::GeneralOnly;
    let lessons_visible = server
        .index
        .lessons
        .iter()
        .filter(|l| clearance.can_see(l.label.content_label))
        .count();
    let entries_visible = server
        .index
        .entries
        .iter()
        .filter(|e| clearance.can_see(e.label.content_label))
        .count();
    json!({
        "board": "bloch rollup board",
        "entries_visible": entries_visible,
        "generated_by": "bloch rollup-board (MCP Apps)",
        "lessons_visible": lessons_visible,
        "outcomes": outcomes,
        "roadmap": roadmap,
        "scope": {
            "clearance": "general",
            "content_labels": ["sfw"],
            "note": "Rendered under the fail-closed general clearance: \
                     nsfw-labeled records are excluded entirely, counts \
                     included.",
        },
        "tracker": tracker,
    })
}

/// Render the board HTML from a live, scope-filtered snapshot
/// taken at read time.
pub fn render_board(server: &mut McpServer) -> String {
    embed_payload(&board_payload(server))
}

/// Embed a JSON payload in the page. The payload rides in an
/// `application/json` script block; `<` is escaped so a record
/// title or outcome text can never close the block early.
fn embed_payload(payload: &Value) -> String {
    let raw = serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string());
    let safe = raw.replace('<', "\\u003c");
    PAGE.replace("__BOARD_PAYLOAD__", &safe)
}

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Bloch — rollup board</title>
<style>
  body { font-family: system-ui, sans-serif; margin: 1rem; color: #1a1a1a; }
  h1 { font-size: 1.15rem; margin: 0 0 .25rem; }
  h2 { font-size: 1rem; margin: 1.1rem 0 .4rem; }
  .sub { color: #555; font-size: .85rem; margin-bottom: .75rem; }
  .chips { display: flex; flex-wrap: wrap; gap: .4rem; margin-bottom: .9rem; }
  .chip { border: 1px solid #bbb; border-radius: 999px; padding: .15rem .6rem; font-size: .8rem; }
  table { border-collapse: collapse; width: 100%; font-size: .85rem; }
  th, td { border-bottom: 1px solid #ddd; text-align: left; padding: .3rem .45rem; vertical-align: top; }
  .empty { color: #555; font-size: .85rem; }
  li { font-size: .85rem; margin-bottom: .25rem; }
</style>
</head>
<body>
<h1>Rollup board</h1>
<div class="sub" id="sub">Loading rollups…</div>
<div class="chips" id="chips"></div>
<h2>Trackers</h2>
<div id="trackers"></div>
<h2>Roadmaps</h2>
<div id="roadmaps"></div>
<h2>Outcomes (visible tail)</h2>
<div id="outcomes"></div>
<script type="application/json" id="board-data">__BOARD_PAYLOAD__</script>
<script>
"use strict";
function esc(s) {
  return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
    return {"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"}[c];
  });
}
function render(payload) {
  var scope = payload.scope || {};
  document.getElementById("sub").textContent =
    "Scope: " + (scope.clearance || "general") + " clearance · labels: " +
    ((scope.content_labels || []).join(", ") || "sfw");
  var chips = document.getElementById("chips");
  chips.innerHTML = "";
  [["lessons visible", payload.lessons_visible],
   ["entries visible", payload.entries_visible],
   ["outcomes visible", (payload.outcomes || {}).count]].forEach(function (pair) {
    var span = document.createElement("span");
    span.className = "chip";
    span.textContent = pair[0] + ": " + (pair[1] == null ? "—" : pair[1]);
    chips.appendChild(span);
  });
  var trackers = document.getElementById("trackers");
  trackers.innerHTML = "";
  var trepos = (payload.tracker || {}).repos || [];
  if (!trepos.length) {
    trackers.innerHTML = '<div class="empty">No trackers.</div>';
  } else {
    var table = document.createElement("table");
    table.innerHTML = "<thead><tr><th>Repo</th><th>Done</th><th>Total</th><th>Gated %</th><th>Sections</th></tr></thead>";
    var tbody = document.createElement("tbody");
    trepos.forEach(function (r) {
      var sections = (r.sections || []).map(function (s) {
        return s.name + " (" + s.done + "✓ " + s.doing + "~ " + s.open + "○)";
      }).join("; ");
      var tr = document.createElement("tr");
      tr.innerHTML = "<td>" + esc(r.repo) + "</td><td>" + esc(r.done) +
        "</td><td>" + esc(r.total) + "</td><td>" + esc(r.gated_percent) +
        "</td><td>" + esc(sections) + "</td>";
      tbody.appendChild(tr);
    });
    table.appendChild(tbody);
    trackers.appendChild(table);
  }
  var roadmaps = document.getElementById("roadmaps");
  roadmaps.innerHTML = "";
  var rrepos = (payload.roadmap || {}).repos || [];
  if (!rrepos.length) {
    roadmaps.innerHTML = '<div class="empty">No roadmaps.</div>';
  } else {
    var rtable = document.createElement("table");
    rtable.innerHTML = "<thead><tr><th>Repo</th><th>Kind</th><th>Green</th><th>% green</th><th>Next open</th><th>Recent lessons</th></tr></thead>";
    var rbody = document.createElement("tbody");
    rrepos.forEach(function (r) {
      var next = r.next_open ? (r.next_open.id + " — " + r.next_open.title) : "";
      var lessons = (r.recent_lessons || []).join(" · ");
      var tr = document.createElement("tr");
      tr.innerHTML = "<td>" + esc(r.repo) + "</td><td>" + esc(r.kind) +
        "</td><td>" + esc(r.green) + "/" + esc(r.total) + "</td><td>" +
        esc(r.percent_green) + "</td><td>" + esc(next) + "</td><td>" +
        esc(lessons) + "</td>";
      rbody.appendChild(tr);
    });
    rtable.appendChild(rbody);
    roadmaps.appendChild(rtable);
  }
  var outcomes = document.getElementById("outcomes");
  outcomes.innerHTML = "";
  var rows = (payload.outcomes || {}).outcomes || [];
  if (!rows.length) {
    outcomes.innerHTML = '<div class="empty">No visible outcomes.</div>';
  } else {
    var ul = document.createElement("ul");
    rows.forEach(function (o) {
      var li = document.createElement("li");
      li.textContent = "[" + (o.result || "?") + "] " + (o.outcome_id || "") +
        " · " + (o.server || "") + " · " + (o.content_label || "") +
        " · " + (o.asked || "");
      ul.appendChild(li);
    });
    outcomes.appendChild(ul);
  }
}
var initial = JSON.parse(document.getElementById("board-data").textContent);
render(initial);
// MCP Apps bridge (SEP-1865): when a host renders this page, it
// answers ui/initialize over postMessage; the app may then ask
// the host to call tracker_rollup and push the fresh result
// back as ui/notifications/tool-result. If no host answers, the
// embedded snapshot above stands — degradation is the default.
(function () {
  if (window.parent === window) return;
  var nextId = 1;
  var pending = {};
  window.addEventListener("message", function (ev) {
    var msg = ev.data;
    if (!msg || msg.jsonrpc !== "2.0") return;
    if (msg.id != null && pending[msg.id]) {
      var done = pending[msg.id];
      delete pending[msg.id];
      done(msg.result);
    } else if (msg.method === "ui/notifications/tool-result") {
      var content = (msg.params && msg.params.content) || [];
      for (var i = 0; i < content.length; i++) {
        if (content[i].type === "text") {
          try {
            var fresh = initial;
            fresh.tracker = JSON.parse(content[i].text);
            render(fresh);
          } catch (e) { /* keep the embedded snapshot */ }
        }
      }
    }
  });
  function send(method, params) {
    return new Promise(function (resolve) {
      var id = nextId++;
      pending[id] = resolve;
      window.parent.postMessage({jsonrpc: "2.0", id: id, method: method, params: params}, "*");
    });
  }
  send("ui/initialize", {
    protocolVersion: "2026-01-26",
    appInfo: {name: "bloch-rollup-board", version: "1"},
    appCapabilities: {}
  }).then(function () {
    return send("tools/call", {name: "tracker_rollup", arguments: {}});
  }).then(function (result) {
    var content = (result && result.content) || [];
    for (var i = 0; i < content.length; i++) {
      if (content[i].type === "text") {
        try {
          var fresh = initial;
          fresh.tracker = JSON.parse(content[i].text);
          render(fresh);
        } catch (e) { /* keep the embedded snapshot */ }
      }
    }
  }).catch(function () { /* embedded snapshot stands */ });
})();
</script>
</body>
</html>
"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_cannot_close_the_script_block() {
        let payload = json!({"x": "</script><script>alert(1)</script>"});
        let page = embed_payload(&payload);
        // The only literal closing script tags are the template's own two.
        assert_eq!(page.matches("</script>").count(), 2);
        assert!(page.contains("\\u003c/script>"));
    }

    #[test]
    fn board_resource_carries_the_apps_shape() {
        let resource = board_resource();
        assert_eq!(resource.uri, BOARD_URI);
        assert_eq!(resource.mime_type.as_deref(), Some(APP_MIME_TYPE));
        let meta = resource.meta.expect("resource _meta");
        let ui = meta.get("ui").expect("ui object");
        assert_eq!(ui["csp"]["connectDomains"], json!([]));
        assert_eq!(ui["csp"]["resourceDomains"], json!([]));
        assert_eq!(ui["csp"]["frameDomains"], json!([]));
        assert_eq!(ui["csp"]["baseUriDomains"], json!([]));
        assert_eq!(ui["permissions"], json!({}));
    }

    #[test]
    fn extension_settings_name_the_apps_mime_type() {
        let settings = extension_settings();
        assert_eq!(settings["mimeTypes"], json!([APP_MIME_TYPE]));
    }
}

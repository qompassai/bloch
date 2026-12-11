# Capability doc — bloch

- **Server:** bloch 0.5.0 (`ai.qompass/bloch`)
- **Implementation:** rmcp
- **Protocol era:** 2026-07-28
- **Transport:** stdio
- **Surface of record:**
  - The installed server at `/opt/bloch/bin/bloch` (gunsmith specs generated from source commit `4da4213`)
  - This repo's source
- **Evidence rule:** every claim below traces to a live probe of the installed server (2026-12-11) or to source in this tree — file and line named where it matters.
- **Scope:** this doc is descriptive and prescriptive only; it changes no code.

---

## Format spec — the fixed section set for every fleet capability doc

- Every fleet MCP server carries one capability doc in its repo's docs, following this exact section set, in this order:
  - **0. Header**
    - Server name, version, registry name, implementation, protocol era, transport
    - The surface of record (installed binary / card / specs) and the date of the probe the doc rests on
    - Example:
    ```markdown
    # Capability doc — bloch

    - **Server:** bloch 0.5.0 (`ai.qompass/bloch`)
    - **Implementation:** rmcp
    - **Protocol era:** 2026-07-28
    - **Transport:** stdio
    - **Surface of record:** the installed server at `/opt/bloch/bin/bloch` (probe date 2026-12-11)
    ```
  - **1. Instructions**
    - The server's `instructions` string, drafted to the surveyed pattern (see the fleet instructions survey)
    - First line ≤ 250 chars carrying the key rule (some clients show only the first 250 chars of a deferred server's first line)
    - Call rules paired with skip rules
    - Failure behaviour stated
    - Total ≤ 2,048 chars (the known client truncation ceiling)
    - The doc prints the string verbatim and its two counts
    - Example (excerpt — the string as entered, first and last lines shown):
    ```json
    "instructions": "Search bloch before answering anything about this estate's prior work, decisions, lessons, or progress: memory_search and lessons_search first, then memory_get for the full entry — never reconstruct history from the code alone.\n…\nEntry ids are <repo>:<path> exactly as memory_search returns them. If an id does not resolve, search again; never invent or approximate an id."
    ```
  - **2. Capability declarations**
    - Field by field, alphabetical (completions, experimental, extensions, logging, prompts, resources, tools)
    - Current declaration (from a live discover/probe or the code)
    - Recommended declaration
    - The behaviour that backs it — or why it stays undeclared
    - No recommended declaration without the behaviour that backs it
    - Example (one field, entered as bloch enters it):
    ```json
    "resources": {}
    ```
    - Example (the field's doc entry):
    ```markdown
    - **Current:** declared `{}`
    - **Recommended:** keep `{}`
    - **Why:** `list_resources` returns exactly one resource and `read_resource` renders it from live state; no `subscribe` (no update notifications exist) and no `listChanged` (the list is static per build).
    ```
  - **3. Per-tool annotations**
    - A table over *every* tool from a live `tools/list`
    - The four hints (readOnly, destructive, idempotent, openWorld)
    - Current value (or "unset → spec default") and recommended value
    - Each justified by what the tool does in code
    - The meaning of each hint, with its spec citation
    - Example (one tool's row, and the profile it comes from):
    ```markdown
    | memory_search | T | F | T | F | Cross-repo search over indexed entries; lane-filtered server-side. |
    ```
    ```json
    "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
    ```
  - **4. Completions candidates**
    - Which prompt arguments / resource-template variables should complete, and from which server-held set
    - If no surface exists where completions apply, the doc says so plainly, with the evidence
    - Example (the exchange a candidate would serve):
    ```json
    → { "method": "completion/complete",
        "params": {
          "ref": { "type": "ref/prompt", "name": "recall" },
          "argument": { "name": "note", "value": "dec" } } }

    ← { "result": { "completion": {
          "values": ["decisions.md", "december-walk.md"],
          "total": 2, "hasMore": false } } }
    ```
    - Example (the no-surface verdict, as bloch's doc states it):
    ```markdown
    - **Verdict: none.** Live probes return `prompts: []` and `resourceTemplates: []`, and the single resource is a fixed URI with no template variables — there is no argument surface a `completion/complete` handler could serve.
    ```
  - **5. Structured-output candidates**
    - Which tools should declare `outputSchema` and return `structuredContent` (schema shape sketched for the top candidates)
    - Which stay text, and why
    - Example (one candidate's declaration):
    ```json
    "outputSchema": { "type": "object", "properties": { "file": { "type": "string" }, "content_sha256": { "type": "string" } }, "required": ["file", "content_sha256"] }
    ```
  - **6. Gaps summary**
    - The delta between current and recommended, ordered by value
    - The implementation backlog this doc creates
    - Example (one gap entry):
    ```markdown
    - **1. No `instructions`.**
      - The highest-leverage gap: every client session currently meets bloch as a bare tool list.
      - Fix: set the §1 string in `get_info`. One string, no surface change.
    ```

---

## 1. Instructions

- **Current state: none.**
  - A live `server/discover` against the installed server returns `supportedVersions`, `capabilities`, and `serverInfo` — no `instructions`.
  - In source, `get_info` (`src/server.rs`, `impl ServerHandler for BlochHandler`) builds the config with server info and capabilities only; no instructions are set anywhere in the tree.
- **Counts:** 1,358 chars total; first line 227 chars.
- **Cite:** [MCP schema — `instructions` on the discover/initialize result](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter:**

```json
"instructions": "Search bloch before answering anything about this estate's prior work, decisions, lessons, or progress: memory_search and lessons_search first, then memory_get for the full entry — never reconstruct history from the code alone.\nBloch is the fleet memory server. It indexes each registered repo's .ai/ memory (the inbox plus decisions.md, patterns.md, current.md, lessons.md), its CHECKLIST.md tracker, .ai/roadmap.md, the idea register, the outcome ledger, and the edit-record store, all filtered by caller clearance: general callers never see nsfw-labelled records.\nFile new memory only through memory_propose (inbox only, hash-bound at propose time); never edit curated memory files directly and never hand-copy an entry into a repo.\nPromote only through memory_promote, with evidence that resolves. A promotion is hash-verified and attested; cross-lane and reclassification promotions may require an Owner tap.\nIf the question is not about prior work, decisions, lessons, ideas, or progress, do not call bloch at all; answer from the working tree.\nRead every refusal by name — lane_wall_refusal, proposal_hash_mismatch, unlabeled_candidate — and stop: a refusal is the gate working, not an error to route around.\nEntry ids are <repo>:<path> exactly as memory_search returns them. If an id does not resolve, search again; never invent or approximate an id."
```

- **Drafting notes** — corrections against the working draft circulated earlier today, each forced by the live surface:
  - The draft's `memory_file_inbox` tool does not exist. Filing is `memory_propose` ("Write, inbox only", `src/server.rs` tool definitions).
  - The draft described a `.agents/` tree and a lane registry. The installed build indexes `.ai/` trees only (the indexed curated files are `.ai/memory/decisions.md`, `patterns.md`, `current.md`, `lessons.md`) and exposes no lane-registry tool; the registry surface lives on an unlanded branch. The string above describes the installed server.
  - Dual-read has since landed LOCALLY on branch `pax/bloch-agents-dualread-20261211` (commit `01f55cf` over merge `6754708`; `.agents/` preferred, `.ai/` fallback; battery 245/0) but is NOT pushed and NOT installed: the installed build at `/opt/bloch/bin/bloch` still indexes `.ai/` trees only, so the recommended string above keeps its `.ai/` wording.
  - The draft's file list named INDEX.md as a memory file; the curated memory files are the four above, plus the inbox.
- **Maintenance note:** the `.agents/` dual-read has landed locally only (branch `pax/bloch-agents-dualread-20261211`, commit `01f55cf` over merge `6754708`; `.agents/` preferred, `.ai/` fallback; battery 245/0) and is NOT pushed and NOT installed — the installed build at `/opt/bloch/bin/bloch` still indexes `.ai/` trees only. The string above is therefore re-drafted in the same act that the dual-read build lands AND installs, not before.

## 2. Capability declarations

- **Source:** the live `server/discover` result (installed server, 2026-12-11).
- **Current declarations, as returned:**

```json
"capabilities": {
  "extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } },
  "resources": {},
  "tools": {}
}
```

- **Net:**
  - The declared set is already honest.
  - The only capability-class gap is not in this object at all — it is the missing `instructions` (§1), which the era carries on the discover result, not inside `capabilities`.

### completions

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - No surface exists for completions to attach to: live `prompts/list` returns `[]` and `resources/templates/list` returns `[]` (see §4).
  - Declaring it would promise a handler with nothing to complete.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (only if a surface existed — bloch enters nothing):

```json
"completions": {}
```

### experimental

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server offers no experimental, non-standard capability.
  - Everything it does is in the era's core surface or the one declared extension.
- **Cite:** [MCP schema — `experimental` capability map](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter** (bloch enters nothing):

```json
"experimental": {}
```

### extensions

- **Current:** `io.modelcontextprotocol/ui` with `mimeTypes: ["text/html;profile=mcp-app"]`
- **Recommended:** keep, unchanged
- **Why:**
  - Backed in code: `src/app.rs` serves the rollup board as the `ui://bloch/rollup-board` resource.
  - `tracker_rollup`'s tool definition carries the `_meta.ui.resourceUri` link (the 4da4213 cure).
  - Verified live: the resource is in `resources/list` and the link is on the tool.
- **Cite:** [MCP — Extensions overview](https://modelcontextprotocol.io/extensions/overview)
- **What you enter:**

```json
"extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } }
```

### logging

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server emits no `notifications/message`; its one startup line goes to stderr.
  - Logging is also deprecated in the 2026-07-28 era.
  - Nothing to declare.
- **Cite:** [MCP — Logging](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/logging)
- **What you enter** (bloch enters nothing):

```json
"logging": {}
```

### prompts

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server defines no prompts (live `prompts/list` → `[]`).
  - Its guidance to callers belongs in `instructions` (§1), not in prompt templates it does not have.
- **Cite:** [MCP — Prompts](https://modelcontextprotocol.io/specification/2026-07-28/server/prompts)
- **What you enter** (bloch enters nothing):

```json
"prompts": { "listChanged": false }
```

### resources

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed: `list_resources` returns exactly one resource (the Apps board) and `read_resource` renders it from live state; any other URI is a typed refusal.
  - No `subscribe` — no resource-update notifications exist.
  - No `listChanged` — the list is one static entry per build; both flags correctly absent.
- **Cite:** [MCP — Resources](https://modelcontextprotocol.io/specification/2026-07-28/server/resources)
- **What you enter:**

```json
"resources": {}
```

### tools

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed: 19 tools served from compiled-in definitions (`tool_definitions()`).
  - No `listChanged` — the tool list cannot change within a build, so the flag's absence is accurate.
- **Cite:** [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter:**

```json
"tools": {}
```

## 3. Per-tool annotations

- **Source:** live `tools/list` against the installed server — **19 tools**, and every one carries all four hints explicitly; bloch sets annotations from birth.
- **In source:** two blanket helpers in `src/server.rs` (`mod tools`):
  - `read()` = readOnly T / destructive F / idempotent T / openWorld F
  - `write()` = F / F / F / F
- **Defaults:** "spec default" never applies, because nothing is unset.
- **Cite:** [MCP — Tools (annotations)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter — the read profile:**

```json
"annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
```

- **What you enter — the write profile:**

```json
"annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false }
```

- **What you enter — the destructive-write profile** (the §6 gap-3 fix; does not exist in source yet):

```json
"annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false }
```

- **What each hint means** (spec wording, [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)):
  - **`readOnlyHint`** — if true, the tool does not modify its environment.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`destructiveHint`** — if true, the tool may perform destructive updates to its environment; if false, the tool performs only additive updates.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`idempotentHint`** — if true, calling the tool repeatedly with the same arguments will have no additional effect on its environment.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`openWorldHint`** — if true, the tool may interact with an "open world" of external entities; if false, the tool's domain of interaction is closed.
    - The schema's own example: the world of a web search tool is open, whereas that of a memory tool is not.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **Standing caveat (the schema's own note):** all annotation properties are *hints* — they are not guaranteed to faithfully describe tool behaviour, and clients should never make tool-use decisions based on annotations received from untrusted servers.
    - Cite: [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

### Reads

- **Verdict:** the current profile is correct for all twelve; no change recommended.
- **Why:** each is a pure read over server-held state, lane-filtered where the surface is clearance-bearing, with no side effects — so readOnly T, destructive F, idempotent T, openWorld F is exact.

| Tool | readOnly | destructive | idempotent | openWorld | Justification (from the tool definitions) |
|---|---|---|---|---|---|
| memory_search | T | F | T | F | Cross-repo search over indexed entries; lane-filtered server-side. |
| memory_get | T | F | T | F | One entry by id; lane-filtered. |
| tracker_state | T | F | T | F | Reads one repo's CHECKLIST.md rollup. |
| tracker_rollup | T | F | T | F | tracker_state for every registered repo; also the Apps board's backing tool (the `_meta.ui` link is not an annotation concern). |
| idea_lookup | T | F | T | F | Anti-duplication pre-flight over the idea register; returns entry or explicit no-match. |
| lessons_search | T | F | T | F | Cross-repo lessons search; lane-filtered. |
| lessons_lineage | T | F | T | F | Derived-lineage traversal; lane law applied per hop. |
| roadmap_state | T | F | T | F | Reads one repo's roadmap rollup. |
| roadmap_rollup | T | F | T | F | roadmap_state for every initialised repo. |
| outcome_list | T | F | T | F | Recent outcome records, lane-filtered. |
| editrecord_list | T | F | T | F | Every edit record, sorted by id; store is sfw-only by its write gate. |
| editrecord_match | T | F | T | F | Verbatim-subject match over caller-supplied text; returns firing records, changes nothing. |

### Writes

- **Verdict:** the blanket `write()` profile (F / F / F / F) is right for five of the seven.
- **The exceptions** are this section's real finding — see the two bolded rows.

| Tool | readOnly | destructive | idempotent | openWorld | Justification |
|---|---|---|---|---|---|
| memory_propose | F | F | F | F | Additive only: files a new inbox entry; cannot touch promoted entries. Not idempotent — filing is fenced by the repo's generation and a live lease, so a blind retry is not the same call. Keep current. |
| memory_promote | F | F | F | F | Moves one inbox entry into a curated file and appends an attestation; deletes no curated content. Not idempotent — a repeat finds the inbox file gone and refuses. Keep current. |
| idea_register | F | F | F | F | Additive: server assigns the next sequential ID, never reused — a retry would register a second idea, so idempotent F is load-bearing. Keep current. |
| outcome_record | F | F | F | F | Additive append under a unique, never-reused outcome_id; a duplicate id is refused by name. Keep current. |
| editrecord_add | F | F | F | F | Additive insert into the edit-record store under the write gate. Keep current. |
| editrecord_replace | F | **F → T** | **F → T** | F | Replaces an existing record's subjects, answer, provenance, and label — an overwrite of stored data, which is the spec's own example of a destructive update ("deleting or overwriting data" vs additive-only). Idempotent T: re-applying the same replacement converges to the same record (creation stamp preserved), with no error and no additional effect. |
| editrecord_remove | F | **F → T** | F | F | Deletes a stored record outright — the clearest destructive write on the surface. Idempotent stays F: a repeat call is a named refusal (`editrecord_not_found`), and that refusal is information the caller must see, not a silent no-op. |

- **openWorld F is correct for all 19:** bloch interacts only with its own configured repos and stores, never with an external or open set of entities.
- **Structural note:** because annotations are assigned by the two blanket helpers, the two editrecord corrections cannot be expressed today — they need a third profile (or per-tool overrides) in `mod tools`. That is part of gap 3 in §6.

## 4. Completions candidates

- **Verdict: none — plainly, with the evidence.**
- **Why:**
  - Completions attach to prompt arguments and resource-template variables.
  - Live probes of the installed server return `prompts: []` and `resourceTemplates: []`.
  - The single resource is a fixed URI (`ui://bloch/rollup-board`) with no template variables.
  - There is no argument surface a `completion/complete` handler could serve, so the `completions` capability stays undeclared (§2).
- **The near-miss worth recording:**
  - `memory_get`'s `id` argument is chosen from a server-held set (entry ids returned by `memory_search`), which *looks* like a completions candidate.
  - But completions do not apply to tool arguments — only to prompt arguments and resource-template variables.
  - If bloch ever grows prompts (e.g. a "recall" prompt taking a note argument), that argument becomes the first real candidate, completing from the memory index.
  - Until then: nothing to build.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (the exchange shape, for when a surface exists — bloch serves none today):

```json
→ { "method": "completion/complete",
    "params": {
      "ref": { "type": "ref/prompt", "name": "recall" },
      "argument": { "name": "note", "value": "dec" } } }

← { "result": { "completion": {
      "values": ["decisions.md", "december-walk.md"],
      "total": 2, "hasMore": false } } }
```

## 5. Structured-output candidates

- **The finding inverts the usual gap:**
  - Every one of the 19 tools already returns `structuredContent` on success.
  - None declares an `outputSchema`.
- **In source:** the generic `call_tool` wrapper (`src/server.rs`) sets `structured_content = Some(value)` on every success, alongside the pretty-printed JSON text.
  - Failures stay `isError` results carrying the typed refusal message as text, with no structured content — by design, and correctly so.
- **Verified live:** `memory_search` and `tracker_rollup` calls return `structuredContent` keys; no tool in `tools/list` carries `outputSchema`.
- **Recommendation:** declare `outputSchema` — the emission already exists; the declaration is what lets clients validate and consume the payload as data.
- **Cite:** [MCP — Tools (`outputSchema` / `structuredContent`)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

- **Candidate 1 — memory_search / lessons_search** (the query surface every caller uses first)
  - Field set to be pinned from the handler's return value at implementation time; the envelope key `results` is observed live.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "results": { "type": "array", "items": { "type": "object", "properties": { "id": { "type": "string", "description": "<repo>:<rel path>" }, "repo": { "type": "string" }, "rel": { "type": "string" }, "state": { "enum": ["inbox", "promoted", "archive"] }, "content_label": { "enum": ["sfw", "nsfw"] }, "snippet": { "type": "string" } } } } } }
```

- **Candidate 2 — tracker_rollup / roadmap_rollup** (and their per-repo `*_state` forms)
  - Envelope and leading fields observed live from `tracker_rollup`.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "repos": { "type": "array", "items": { "type": "object", "properties": { "repo": { "type": "string" }, "generation": { "type": "integer" }, "has_tracker": { "type": "boolean" } } } } } }
```

- **Candidate 3 — memory_promote** (the receipt is the attestation)
  - Shape per the tool definition's attestation contract.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "attestation": { "type": "object", "properties": { "sha256": { "type": "string" }, "proposed_sha256": { "type": "string" }, "hash_verified": { "type": "boolean" }, "promoter": { "type": "string" } } } } }
```

- **Candidate 4 — memory_propose** (the hash is the caller's handle for the later promotion)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "file": { "type": "string" }, "content_sha256": { "type": "string" } }, "required": ["file", "content_sha256"] }
```

- **Candidate 5 — idea_register** (the assigned ID is the entire receipt; id format observed in tests)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "id": { "type": "string", "pattern": "^IDEA-[0-9]{4}$" } }, "required": ["id"] }
```

- **The remaining reads** (memory_get, idea_lookup, lessons_lineage, outcome_list, editrecord_list, editrecord_match):
  - Follow the same pattern at lower urgency — declare once the shape is pinned.
- **The write receipts not listed** (outcome_record, editrecord_*):
  - Lower value still: their callers are agents that already hold the inputs.
- **What stays text: error results, deliberately.**
  - A refusal is a sentence with a name (`lane_wall_refusal`, `proposal_hash_mismatch`, `editrecord_not_found`).
  - Forcing it into a schema would spend the fleet's schema budget where no client needs machine shape.
  - The `isError` flag already carries the machine-readable part.

## 6. Gaps summary — the backlog this doc creates, ordered by value

- **1. No `instructions`.**
  - The highest-leverage gap: every client session currently meets bloch as a bare tool list.
  - The non-obvious rules (propose-only filing, promote-only promotion, refusal semantics, id handling) are exactly what the field exists to carry.
  - Fix: set the §1 string in `get_info`. One string, no surface change.
- **2. `outputSchema` declared on 0 of 19 tools while all 19 already return `structuredContent`.**
  - The payload discipline exists; the declaration doesn't.
  - Fix: pin each tool's return shape and declare it, reads and promote/propose receipts first (§5).
  - Pure declaration work against an existing behaviour.
- **3. Two destructive writes are annotated non-destructive.**
  - `editrecord_remove` (deletes) and `editrecord_replace` (overwrites) carry the blanket write profile's destructiveHint F.
  - A client applying the spec's defaults-plus-hints logic cannot tell them apart from the additive writes.
  - Fix: a third annotation profile in `mod tools` and the two corrections in §3 (plus idempotent T for replace).
- **Everything else probed needs no work:**
  - The capability declarations
  - The extensions declaration
  - The remaining 17 tools' annotations
  - The absence of completions and prompts

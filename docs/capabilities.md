# Capability doc — bloch

Server: bloch 0.5.0 (`ai.qompass/bloch`), rmcp, protocol era 2026-07-28,
stdio. Surface of record: the installed server at `/opt/bloch/bin/bloch`
(gunsmith specs generated from source commit `4da4213`) plus this repo's
source. Every claim below traces to a live probe of the installed server
(2026-12-11) or to source in this tree — file and line named where it
matters. This doc is descriptive and prescriptive only; it changes no code.

---

## Format spec — the fixed section set for every fleet capability doc

Every fleet MCP server carries one capability doc in its repo's docs,
following this exact section set, in this order:

0. **Header** — server name, version, registry name, implementation,
   protocol era, transport; the surface of record (installed binary /
   card / specs) and the date of the probe the doc rests on.
1. **Instructions** — the server's `instructions` string, drafted to the
   surveyed pattern (see the fleet instructions survey): first line
   ≤ 250 chars carrying the key rule (some clients show only the first
   250 chars of a deferred server's first line), call rules paired with
   skip rules, failure behaviour stated, total ≤ 2,048 chars (the known
   client truncation ceiling). The doc prints the string verbatim and
   its two counts.
2. **Capability declarations** — field by field, alphabetical
   (completions, experimental, extensions, logging, prompts, resources,
   tools): current declaration (from a live discover/probe or the
   code), recommended declaration, and the behaviour that backs it — or
   why it stays undeclared. No recommended declaration without the
   behaviour that backs it.
3. **Per-tool annotations** — a table over *every* tool from a live
   `tools/list`: the four hints (readOnly, destructive, idempotent,
   openWorld), current value (or "unset → spec default") and
   recommended value, each justified by what the tool does in code.
4. **Completions candidates** — which prompt arguments /
   resource-template variables should complete, and from which
   server-held set; if no surface exists where completions apply, the
   doc says so plainly, with the evidence.
5. **Structured-output candidates** — which tools should declare
   `outputSchema` and return `structuredContent` (schema shape sketched
   for the top candidates), and which stay text, and why.
6. **Gaps summary** — the delta between current and recommended,
   ordered by value: the implementation backlog this doc creates.

---

## 1. Instructions

**Current state: none.** A live `server/discover` against the installed
server returns `supportedVersions`, `capabilities`, and `serverInfo` —
no `instructions`. In source, `get_info` (`src/server.rs`, `impl
ServerHandler for BlochHandler`) builds the config with server info and
capabilities only; no instructions are set anywhere in the tree.

**Recommended string** (1,358 chars total; first line 227 chars):

> Search bloch before answering anything about this estate's prior work, decisions, lessons, or progress: memory_search and lessons_search first, then memory_get for the full entry — never reconstruct history from the code alone.
> Bloch is the fleet memory server. It indexes each registered repo's .ai/ memory (the inbox plus decisions.md, patterns.md, current.md, lessons.md), its CHECKLIST.md tracker, .ai/roadmap.md, the idea register, the outcome ledger, and the edit-record store, all filtered by caller clearance: general callers never see nsfw-labelled records.
> File new memory only through memory_propose (inbox only, hash-bound at propose time); never edit curated memory files directly and never hand-copy an entry into a repo.
> Promote only through memory_promote, with evidence that resolves. A promotion is hash-verified and attested; cross-lane and reclassification promotions may require an Owner tap.
> If the question is not about prior work, decisions, lessons, ideas, or progress, do not call bloch at all; answer from the working tree.
> Read every refusal by name — lane_wall_refusal, proposal_hash_mismatch, unlabeled_candidate — and stop: a refusal is the gate working, not an error to route around.
> Entry ids are <repo>:<path> exactly as memory_search returns them. If an id does not resolve, search again; never invent or approximate an id.

Drafting notes — corrections against the working draft circulated
earlier today, each forced by the live surface:

- The draft's `memory_file_inbox` tool does not exist. Filing is
  `memory_propose` ("Write, inbox only", `src/server.rs` tool
  definitions).
- The draft described a `.agents/` tree and a lane registry. The
  installed build indexes `.ai/` trees (the indexed curated files are
  `.ai/memory/decisions.md`, `patterns.md`, `current.md`, `lessons.md`)
  and exposes no lane-registry tool; the registry surface lives on an
  unlanded branch. The string above describes the installed server.
- The draft's file list named INDEX.md as a memory file; the curated
  memory files are the four above, plus the inbox.

Maintenance note: when the `.agents/` dual-read cutover lands in this
server, the second paragraph's `.ai/` wording must be re-drafted in the
same act.

## 2. Capability declarations

From the live `server/discover` result (installed server, 2026-12-11):

```json
"capabilities": {
  "extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } },
  "resources": {},
  "tools": {}
}
```

| Field | Current | Recommended | Backing behaviour / reason |
|---|---|---|---|
| completions | undeclared | **stay undeclared** | No surface exists for completions to attach to: live `prompts/list` returns `[]` and `resources/templates/list` returns `[]` (see §4). Declaring it would promise a handler with nothing to complete. |
| experimental | undeclared | **stay undeclared** | The server offers no experimental, non-standard capability; everything it does is in the era's core surface or the one declared extension. |
| extensions | `io.modelcontextprotocol/ui` with `mimeTypes: ["text/html;profile=mcp-app"]` | **keep, unchanged** | Backed in code: `src/app.rs` serves the rollup board as the `ui://bloch/rollup-board` resource, and `tracker_rollup`'s tool definition carries the `_meta.ui.resourceUri` link (the 4da4213 cure). Verified live: the resource is in `resources/list` and the link is on the tool. |
| logging | undeclared | **stay undeclared** | The server emits no `notifications/message`; its one startup line goes to stderr. Logging is also deprecated in the 2026-07-28 era. Nothing to declare. |
| prompts | undeclared | **stay undeclared** | The server defines no prompts (live `prompts/list` → `[]`). Its guidance to callers belongs in `instructions` (§1), not in prompt templates it does not have. |
| resources | declared `{}` | **keep `{}`** | Backed: `list_resources` returns exactly one resource (the Apps board) and `read_resource` renders it from live state; any other URI is a typed refusal. No `subscribe` (no resource-update notifications exist) and no `listChanged` (the list is one static entry per build) — both flags correctly absent. |
| tools | declared `{}` | **keep `{}`** | Backed: 19 tools served from compiled-in definitions (`tool_definitions()`). No `listChanged` — the tool list cannot change within a build, so the flag's absence is accurate. |

Net: the declared set is already honest. The only capability-class gap
is not in this object at all — it is the missing `instructions` (§1),
which the era carries on the discover result, not inside `capabilities`.

## 3. Per-tool annotations

Live `tools/list` against the installed server: **19 tools**, and every
one carries all four hints explicitly — bloch sets annotations from
birth. In source they come from two blanket helpers in `src/server.rs`
(`mod tools`): `read()` = readOnly T / destructive F / idempotent T /
openWorld F, and `write()` = F / F / F / F. Current values below are the
live values; "spec default" never applies because nothing is unset.

Reads — current profile correct for all twelve; no change recommended.
Each is a pure read over server-held state, lane-filtered where the
surface is clearance-bearing, with no side effects, so readOnly T,
destructive F, idempotent T, openWorld F is exact:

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

Writes — the blanket `write()` profile (F / F / F / F) is right for
five of the seven. The two exceptions are the table's real finding:

| Tool | readOnly | destructive | idempotent | openWorld | Justification |
|---|---|---|---|---|---|
| memory_propose | F | F | F | F | Additive only: files a new inbox entry; cannot touch promoted entries. Not idempotent — filing is fenced by the repo's generation and a live lease, so a blind retry is not the same call. Keep current. |
| memory_promote | F | F | F | F | Moves one inbox entry into a curated file and appends an attestation; deletes no curated content. Not idempotent — a repeat finds the inbox file gone and refuses. Keep current. |
| idea_register | F | F | F | F | Additive: server assigns the next sequential ID, never reused — a retry would register a second idea, so idempotent F is load-bearing. Keep current. |
| outcome_record | F | F | F | F | Additive append under a unique, never-reused outcome_id; a duplicate id is refused by name. Keep current. |
| editrecord_add | F | F | F | F | Additive insert into the edit-record store under the write gate. Keep current. |
| editrecord_replace | F | **F → T** | **F → T** | F | Replaces an existing record's subjects, answer, provenance, and label — an overwrite of stored data, which is the spec's own example of a destructive update ("deleting or overwriting data" vs additive-only). Idempotent T: re-applying the same replacement converges to the same record (creation stamp preserved), with no error and no additional effect. |
| editrecord_remove | F | **F → T** | F | F | Deletes a stored record outright — the clearest destructive write on the surface. Idempotent stays F: a repeat call is a named refusal (`editrecord_not_found`), and that refusal is information the caller must see, not a silent no-op. |

openWorld F is correct for all 19: bloch interacts only with its own
configured repos and stores, never with an external or open set of
entities.

Structural note: because annotations are assigned by the two blanket
helpers, the two editrecord corrections cannot be expressed today —
they need a third profile (or per-tool overrides) in `mod tools`. That
is part of gap 3 in §6.

## 4. Completions candidates

**None — plainly, with the evidence.** Completions attach to prompt
arguments and resource-template variables. Live probes of the installed
server return `prompts: []` and `resourceTemplates: []`, and the single
resource is a fixed URI (`ui://bloch/rollup-board`) with no template
variables. There is no argument surface a `completion/complete` handler
could serve, so the `completions` capability stays undeclared (§2).

The near-miss worth recording: `memory_get`'s `id` argument is chosen
from a server-held set (entry ids returned by `memory_search`), which
*looks* like a completions candidate — but completions do not apply to
tool arguments, only to prompt arguments and resource-template
variables. If bloch ever grows prompts (e.g. a "recall" prompt taking a
note argument), that argument becomes the first real candidate,
completing from the memory index. Until then: nothing to build.

## 5. Structured-output candidates

The finding inverts the usual gap: **every one of the 19 tools already
returns `structuredContent` on success, and none declares an
`outputSchema`.** In source, the generic `call_tool` wrapper
(`src/server.rs`) sets `structured_content = Some(value)` on every
success, alongside the pretty-printed JSON text; failures stay
`isError` results carrying the typed refusal message as text, with no
structured content — by design, and correctly so. Verified live:
`memory_search` and `tracker_rollup` calls return `structuredContent`
keys; no tool in `tools/list` carries `outputSchema`.

Recommendation: declare `outputSchema` — the emission already exists;
the declaration is what lets clients validate and consume the payload
as data. Top candidates (stable, self-describing shapes), sketched:

1. **memory_search / lessons_search** — the query surface every caller
   uses first.
   `{ "results": [ { "id": "<repo>:<rel path>", "repo": string, "rel": string, "state": "inbox"|"promoted"|"archive", "content_label": "sfw"|"nsfw", "snippet": string } ] }`
   (Field set to be pinned from the handler's return value at
   implementation time; the envelope key `results` is observed live.)
2. **tracker_rollup / roadmap_rollup** (and their per-repo `*_state`
   forms) — `{ "repos": [ { "repo": string, "generation": integer, "has_tracker": boolean, … } ] }`
   (envelope and leading fields observed live from `tracker_rollup`).
3. **memory_promote** — the receipt is the attestation:
   `{ "attestation": { "sha256": string, "proposed_sha256": string, "hash_verified": boolean, "promoter": string, … } }`
   (shape per the tool definition's attestation contract).
4. **memory_propose** — `{ "file": string, "content_sha256": string }`:
   the hash is the caller's handle for the later promotion.
5. **idea_register** — `{ "id": "IDEA-NNNN" }` (id format observed in
   tests): the assigned ID is the entire receipt.

The remaining reads (memory_get, idea_lookup, lessons_lineage,
outcome_list, editrecord_list, editrecord_match) follow the same
pattern at lower urgency — declare once the shape is pinned. The write
receipts not listed (outcome_record, editrecord_*) are lower value
still: their callers are agents that already hold the inputs.

What stays text: **error results, deliberately.** A refusal is a
sentence with a name (`lane_wall_refusal`, `proposal_hash_mismatch`,
`editrecord_not_found`); forcing it into a schema would spend the
fleet's schema budget where no client needs machine shape, and the
`isError` flag already carries the machine-readable part.

## 6. Gaps summary — the backlog this doc creates, ordered by value

1. **No `instructions`.** The highest-leverage gap: every client
   session currently meets bloch as a bare tool list, and the
   non-obvious rules (propose-only filing, promote-only promotion,
   refusal semantics, id handling) are exactly what the field exists
   to carry. Fix: set the §1 string in `get_info`. One string, no
   surface change.
2. **`outputSchema` declared on 0 of 19 tools while all 19 already
   return `structuredContent`.** The payload discipline exists; the
   declaration doesn't. Fix: pin each tool's return shape and declare
   it, reads and promote/propose receipts first (§5). Pure declaration
   work against an existing behaviour.
3. **Two destructive writes are annotated non-destructive.**
   `editrecord_remove` (deletes) and `editrecord_replace`
   (overwrites) carry the blanket write profile's destructiveHint F,
   so a client applying the spec's defaults-plus-hints logic cannot
   tell them apart from the additive writes. Fix: a third annotation
   profile in `mod tools` and the two corrections in §3 (plus
   idempotent T for replace).

Everything else probed — the capability declarations, the extensions
declaration, the remaining 17 tools' annotations, the absence of
completions and prompts — is honest as it stands and needs no work.

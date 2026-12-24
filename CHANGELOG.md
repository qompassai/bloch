# Changelog

All notable changes to bloch will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Served tool-surface profiles (core split, 2026-12-23; version 0.6.0): `bloch serve` gains `--profile core|full` (plus a `profile` key in the serve config file; flag > file > compiled default). The compiled default is `core` -- the nine everyday fleet-memory tools (memory_search, memory_get, memory_claims, memory_explain, memory_status, memory_propose, memory_promote, tracker_state, tracker_rollup) at 2,420 tokens on the conformance instrument (cl100k over the served tools array), inside the 2,500-token Tiger Style budget. `--profile full` serves the complete 29-tool surface. Core tool objects are byte-identical to their full-surface forms; a tool outside the served profile refuses with the typed `unknown_tool` refusal, so the listed and callable surfaces are one. In-tree budget test pins the core payload's serialized bytes and description characters against silent regrowth.

### Added
- Prompts primitive pilot (Conventions audit §4; Owner ruling 2026-12-12: "Expose prompts — one server as pilot"): bloch advertises the MCP `prompts` capability and serves exactly three prompts — `file-a-lesson`, `recall-memory`, `reclassify-memory` — the user-invoked workflows of the bloch skill of record (`local-bloch`), rendered from that workflow text under lane law (birth metadata, the closed label set, hash binding, refusals read by name, the Owner-tap scope). Unknown prompts and missing or non-string arguments refuse as typed `invalid_params`. Every `prompts/list` and `prompts/get` appends one JSON line (ts_epoch, method, prompt name, client name+version from the request `_meta`; argument values never recorded) to `$XDG_DATA_HOME/bloch/prompts-ledger.jsonl` — the consumption instrument whose 30-day census (review 2027-01-11) decides whether prompts stay bloch-only or widen across the fleet. Gunsmith was the other candidate and lost on evidence: its surface is lane-internal gate machinery, not person-invoked workflows.

### Fixed
- Fleet shape cure (2026-12-11): agent card invocation now names the installed member `/opt/bloch/bin/bloch` (was `~/.cargo/bin/bloch`); `Cargo.lock` committed (was absent on main) and the fleet `rust-toolchain.toml` pin added (nightly-2026-10-30). The regenerated card + restamped server.json staged uncommitted in the primo mirror by the fleet sweep are untouched by this cure; the /opt card already names the /opt path. No code change.

### Added
- Edit-record store (Engram NEW-1, storey 1; Owner ruling 2026-12-08, redirected from a standalone MCP into a bloch module the same day): a governed store of model-facing fact records — subject surface forms, answer payload, provenance, and a birth label stamp — in one JSON document (`src/editrecord.rs`). Five MCP tools (`editrecord_add`, `editrecord_replace`, `editrecord_remove`, `editrecord_list`, `editrecord_match`; surface 14 -> 19) and a mirroring CLI face (`bloch editrecord --store <file> add|replace|remove|list|match`; `bloch serve --edit-records <file>` wires the tools). Labels are decided at write by the existing `decide_content_label`; a record whose decided label is nsfw is refused (`nsfw_label_refused`), and a store file holding one is refused at load as corrupt. `editrecord_match` is verbatim-subject match over a trailing policy window (512 chars, a store policy constant, never a caller parameter) and returns policy-rendered injection strings. Storey 1 only: no hidden-state keys, no embeddings, no logit access. The agent card gains the derived `edit-records` capability entry.

- Promote-path hash binding (Owner ruling 2026-12-02): `memory_propose` stamps each candidate with its SHA-256 (`bloch:content_sha256` marker in the record, returned as `content_sha256`); `memory_promote` refuses candidates whose bytes changed since proposal (`proposal_hash_mismatch`, both hashes named) or that were never hash-bound (`proposal_hash_missing`). Landed promotions append a `bloch:promote-attestation` record (verified hash, propose-time hash, promoter, repo git identity, server OS user) to the target file and return it as `attestation`. nsfw->sfw reclassification verifies the original binding before rewriting and re-stamps the new bytes under a recorded `reclassified_from_sha256` chain link. Existing curated files and recorded promotions are untouched; the binding governs future promotions.
- Signet-backed promoter identity (bloch x signet integration, 2026-12-02): `memory_promote` gains an optional `principal_cert` argument (hex `signetcert/1`). When the server pins a signet CA (`BLOCH_SIGNET_CA_PUBLIC_HEX`, socket `BLOCH_SIGNETD_SOCKET`), a certificate for principal `bloch-promoter` is required for every promotion: signetd attests the promotion (`signetatt/1`, binding the candidate's content hash, the `bloch-promote:<repo>:<file>` context, and the `decide()` verdict id) before anything moves, bloch verifies the attestation itself, and the cert principal + key id replace the git identity as the promoter of record, with the full attestation object embedded in the `bloch:promote-attestation` record and returned in the result (`principal`, `cert_key_id`, `attestation_sha256`, `decide_verdict_id`, `signet_attestation`). Missing/expired/foreign-principal certificates and mismatched attestations refuse by name (`principal_cert_missing`, `cert_expired`, `cert_wrong_principal`, `attestation_hash_mismatch`, `attestation_signature_invalid`, ...) with nothing moved or appended. An optional per-act Owner tap rides as a policy switch (`BLOCH_SIGNET_OWNER_TAP_CODE`, default off; the underlying question is Owner-reserved). Unconfigured servers keep the legacy git-identity attestation exactly; existing promotions and stamps are untouched.

### Changed
- Owner-tap scope (Owner ruling 2026-12-02 19:20 PT): when a tap code is configured (`BLOCH_SIGNET_OWNER_TAP_CODE`), the per-act Owner tap on `memory_promote` is required only for cross-lane promotions and reclassification promotions; same-lane promotions proceed on the principal certificate + `decide()` alone, a tap presented for one is not consulted, and a promotion whose lane movement cannot be determined from the candidate's own frontmatter fails closed to cross-lane. Refusal names unchanged (`owner_tap_required` / `owner_tap_invalid`).

## [1.1.0] - 2026-11-30

### Added
- New MCP tool `lessons_lineage` (tool surface 13 -> 14): derived-lineage traversal over lessons and outcomes, with per-hop lane-law clearance.
- Optional `task` field on outcome records (roadmap task id, validated at intake; absent means unjoined, never inferred).
- 63 SFW rig lessons promoted into the fleet memory lessons surface (M-5).

### Changed
- `ENTRY_TEXT_MAX` raised 64_000 -> 1_000_000: file tails were unsearchable.

## [1.0.4] - 2026-11-20

### Added
- `bloch <root> manifest` prints the binary identity, build commit, embedded
  Registry manifest, and agent card as JSON.

### Changed
- Tool definitions and typed refusal codes are generated by the contained
  `blochs-derive` proc-macro member crate. The served tools list and refusal
  bytes are unchanged (verified byte-identical against 1.0.3).

## [1.0.0] - 2026-11-15

### Added
- Outcome-record intake (BL-1, D-1266): two new tools,
  `outcome_record` (write) and `outcome_list` (read), take the
  surface from 11 to 13 tools. Records land in an append-only JSONL
  outcome store (serve flag `--outcomes`) with lane law enforced at
  write: a record missing `origin_lane`, `content_label`, or
  `evidence` is refused (`unlabelled_outcome`), and one without a
  verification strength is refused (`missing_verification`). Reads
  are lane-filtered server-side: nsfw-labeled records are invisible
  — and uncounted — to general-only callers.
- Outcome result field (BL-3): every outcome record now carries a
  required `result` (`ok` | `failed` | `abandoned`), refused at
  intake when missing or unknown (`missing_result`) and never
  defaulted. Verification strength says how strongly a run's end was
  checked; result says what that end was — a tool-checked failure is
  now a different record from a tool-checked success.

### Changed
- Birth-metadata gate (D-1030): `memory_promote` now refuses any inbox
  candidate whose own frontmatter lacks a parseable `origin_lane` or
  `content_label` (`unlabeled_candidate` error naming the missing
  fields). No unlabeled promotions, ever; the fail-closed label
  defaults still govern reads only.

### Fixed
- Server-test fixture race: every `fixture()` test shared one temp
  directory keyed only by pid, so parallel test runs deleted each
  other's fixture trees (intermittent NotFound failures at fixture
  setup). Each fixture now gets its own directory.
- The era integration test's expected tool list covers the full
  13-tool surface; it still asserted the pre-BL-1 11.

## [0.4.1] - 2026-11-03

### Fixed
- Crate metadata: `authors` corrected to the studio name (Qompass AI)
  per the D-489 name rule; the 0.4.0 crates.io record carries the
  pre-correction metadata, which crates.io cannot edit in place.
  No code changes.


### Changed
- Published to crates.io as package `blochs` (the name `bloch` was taken in Oct 2026); the library and binary remain named `bloch`.

## [0.4.0] - 2026-10-27

### Changed
- `bloch serve` now runs on the rmcp SDK and speaks the modern MCP
  protocol era only (2026-07-28): first contact is `server/discover`,
  and legacy `initialize` handshakes are refused with a typed error
  naming the supported protocol versions. The 11-tool surface —
  names, input schemas, annotations, and behavior — is unchanged,
  as are all CLI commands; only the stdio framing layer moved.

## [0.3.0] - 2026-10-27

### Added
- `bloch serve`: MCP server over stdio (hand-rolled JSON-RPC on the
  existing serde_json dependency — no new dependencies) carrying the
  roadmap system's cross-repo lesson sharing. 11 tools with annotations
  from birth:
  `memory_search`, `memory_get` (read, lane-filtered), `memory_propose`
  (inbox-only write gated by fencing generation + an attention lease,
  verified server-side against policy-as-data), `memory_promote`
  (curator gate act; proposer ≠ promoter; evidence must resolve;
  gated nsfw→sfw reclassification), `tracker_state`, `tracker_rollup`,
  `idea_lookup`, `idea_register` (gated), `lessons_search`,
  `roadmap_state`, `roadmap_rollup`.
- Content-lane enforcement in server code: nsfw-labeled entries
  are never returned to callers whose clearance covers only the
  general lane; proposing nsfw content into a general-lane repo is a
  typed refusal; labels are never changed at transfer time. Policy
  (repo lanes, caller clearances, leases) is a plain data file
  supplied to the server.
- Files stay canonical: the server is an index + query + write-gate
  over the repos' `.ai/` files, rebuilt from them on demand. The
  operator's private memory directories are refused as roots and
  never indexed; secret-shaped files are excluded from the index.
- Dual-era protocol posture: legacy `initialize` negotiation plus the
  modern `server/discover` method.
- `bloch task export --format opst`: read-only export of attempts as
  OPST trajectory material (task descriptor, attempts, verified gate
  outcome, confidence trajectory, time-to-green).
- Scope/subject on every attempt, lesson, and attempt-fix record:
  `scope` (`repo_task` | `agent_task` | `action`) +
  `subject` (roadmap task ID, dispatch/task ID, or action name +
  target), so the failure → research → lesson machinery operates
  identically across scopes. Library filing API `file_scoped_event`
  enforces the action volume rule (failures + their resolving success
  only) and the agent-scope research trigger (signature fails ≥2×, or
  once when blocking a user-facing task). Existing records default to
  `repo_task` with subject = task ID.

## [0.2.0] - 2026-10-27

### Added
- `bloch init [--kind mcp|game|app|education|tutorial]`: scaffolds
  `.ai/memory/` + `.ai/skills/` and writes `.ai/roadmap.md` — a
  v0.1 → v1.0 task list specialised per repo kind (common spine plus
  kind-specific phases), seeded from kind detection that reports its
  evidence. Config/dotfiles repos are REFUSED a roadmap (memory-only
  init); ambiguous detection yields `unclassified` with
  classification as the first task. Init never overwrites existing
  files.
- Roadmap format: stable `R-<phase><seq>` task IDs (never renumbered;
  dropped tasks are struck through), per-task `verify:` commands, and an
  `evidence:` line. Parse/render is bounded and round-trip safe;
  unknown lines are preserved verbatim; duplicate IDs are refused.
- `bloch task start|done|fail|status`: the gated green path. `done`
  runs every `verify:` command (600 s timeout each, output tail
  capped) and flips a task to `[x]` only when all exit 0 — there is no
  override, and a task with no verify lines can never go green,
  including hand-edited checkboxes. Attempts are appended to
  `.ai/memory/attempts.jsonl` (alphabetical keys) with agent, duration
  (null when there was no start — never fabricated), self-rated
  confidence, and error/evidence.
- Learning loop: a failure auto-files an `attempt-fail-<id>` memory
  inbox entry; a task that goes green after failures auto-files an
  `attempt-fix-<id>` entry (errors in order, the fixing note, the
  confidence trajectory) for promotion into `.ai/memory/lessons.md`
  (new `memory promote` target). `bloch task lessons [--export]`
  prints the distilled lessons.
- Lane labels from birth: every attempt event, lesson, and
  attempt-fix record carries `origin_lane` (from the repo's lane
  stamp in the policy configuration), `content_label` (sfw|nsfw), and
  label evidence. Defaults fail closed: restricted-lane origin
  without positive SFW evidence is nsfw; general-lane origin defaults
  sfw. No relabeling at transfer time.
- Failure → research loop: fail events carry a failure
  signature (`sig_version` + command + error class + normalised first
  error line; volatile numbers normalised away). A failure implicating
  something external (dependency, upstream, protocol, hardware) files
  a deduplicated research candidate in the inbox —
  one open candidate per signature, repeats increment a recurrence
  count derived from the attempts log — after a curated-knowledge
  check against lessons/patterns. Internal failures stay lessons-only.
  Curated records carry `last_verified` + `applies_to` noise-guard
  fields and a `disposition` slot (extract / reverse-engineer / adapt
  / clean-build; unset by default, never fabricated). Candidates are
  marked resolved when their task goes green.
- HANDOFF output gains a ROADMAP section (% green, current phase,
  next open task, live attempt with elapsed time, recent lessons);
  `--update-memory` refreshes roadmap counts into `bloch-summary.md`
  and snapshots roadmap state; `--diff` reports roadmap movement
  (tasks turned green, new tasks, new failed attempts).

### Added
- `bloch memory read`: bounded session-start read of INDEX.md + current.md
- `bloch memory inbox`: timestamped inbox entries (`<epoch>-<agent>-<topic>.md`)
- `bloch memory promote`: inbox -> curated file (decisions/patterns/current) + archive
- `bloch todo`: add/list/done/drop on `.ai/todo.md`
- `bloch git status`: branch + ahead/behind + session state for agents
- `bloch todo sync`: scan repo for TODO/FIXME/HACK/XXX/BUG markers, add new
  ones as todos, mark resolved ones done (manual todos untouched)
- `bloch git wip`: per-file diff stats for uncommitted changes
- Initial release as `bloch` (renamed from `repomap`)
- Ranked, budgeted codebase maps for coding agents
- Probability normalization: `p(d) = max(score(d), 0) / Σ max(score(d′), 0)`
  (ordinary simplex normalization, not Bloch-vector normalization)
- ASCII Bloch sphere visualization (`--sphere`, `--sphere-points`)
- Persistent agent memory (`--update-memory`, `--diff`, `bloch memory` subcommands)
  - Atomic writes (temp file + rename, no corrupt cache on crash)
  - Path traversal protection
  - Typed errors for corrupt cache (`BlochError::JsonError`)
- Skill-aware ranking (`--skill`, `--no-skill-boost`)
- Tree-sitter extractors for Rust, Lua, Python, Nix, Markdown, Bash,
  TypeScript, TSX, and Kotlin
- `--scip` flag: opt-in SCIP index reading for precise definitions and references
  - Reads `.scip/index.scip` or `index.scip`
  - Falls back to tree-sitter when no index exists, index is stale,
    or parsing fails
  - Staleness detection via file mtime comparison
- Public library API: `map_repo`, `MapConfig`, `RepoMap`
- `index.scip` and `.scip/` added to `.gitignore`

### Changed
- Renamed from `repomap` to `bloch` throughout (binary, output headers, file names)
- `#[command(name = "bloch")]` with working `--version`
- Swapped abandoned `tree-sitter-markdown` for maintained `tree-sitter-md`
- Swapped `tree-sitter-kotlin` (0.3, incompatible) for `tree-sitter-kotlin-ng`
  (1.1, compatible with tree-sitter 0.25+)
- Skill language detection now covers `tsx` and `markdown`
- `MapConfig` simplified to only `use_scip` (budget/skills are CLI concerns)
- CLI now uses public `map_repo` API instead of duplicating logic

### Fixed
- SCIP file count: was reporting `# 0 files` when using index
- Kotlin extractor enabled via `tree-sitter-kotlin-ng`
- Eliminated all production `unwrap()` calls
- Sphere visualization now uses independent axes (recency + visibility)
  instead of circular centrality derived from score

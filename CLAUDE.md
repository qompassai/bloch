# CLAUDE.md — Qompass/bloch

`AGENTS.md` in this repo is the primary instruction file. Read it
first, together with `.ai/memory/INDEX.md` and
`.ai/memory/current.md` at session start. This file only adds
Claude Code notes specific to bloch.

## What this repo is

Two faces of one name. The CLI (crate `blochs`, binary `bloch`)
emits ranked, budgeted codebase maps for coding agents — tree-sitter
structure extraction, ranking by qualified cross-file references
with recency weighting, SCIP integration, and a HANDOFF section
leading the output (git session state, `.ai/memory/` contents,
cached test/lint status) so a new session resumes where the last
stopped. The MCP face (`ai.qompass/bloch`, see `server.json`) is
the fleet memory server: cross-repo memory, trackers, idea
register, lessons, and roadmaps under Bloch lane law — records are
born classified (origin lane, content label, evidence), and
NSFW-pure lessons never reach Qompass callers.

## Claude Code notes

- The in-repo skill `skills/bloch` documents CLI map generation;
  `docs/` (an mdBook tree, `book.toml`) and `QUANTUM.md` carry the
  long-form explanation. Bloch is a classical tool — the Bloch
  sphere is a dimensional-reduction metaphor, not a computation
  model; keep that disclaimer intact.
- Workspace: the root crate plus `crates/blochs-derive`. Language
  support is uneven by design (full tree-sitter for Rust; lesser
  extraction for several languages; regex/metadata fallback for
  the rest) — do not claim parity a language does not have.
- Known blocker, recorded in `flake.nix`: `Cargo.lock` is
  gitignored and untracked, so the Nix package build cannot
  vendor; `nix flake check` (dev shell) is the flake gate and
  cargo on the host is the build path until the repo tracks its
  lock. Do not work around this by landing a generated lockfile
  as a side effect of unrelated work.
- Lane law is a hard boundary, not a labelling nicety: never
  promote or surface a record across lanes except through the
  governed promotion path.

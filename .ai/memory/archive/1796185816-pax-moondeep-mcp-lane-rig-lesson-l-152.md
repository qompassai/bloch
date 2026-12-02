---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-152 (ledger line 4183) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-152
Ledger line: 4183
Classification: SFW transferable mechanism (W1 census, 2026-12-01,
read in full; the ledger's own recorded label governs where present)
Origin lane: ntranch/moondeep-rig-programme
Content label: sfw
Migration: GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping
M-5 follow-on; gated path memory_propose -> memory_promote.
Note: the ledger entry below is reproduced verbatim, including its
own in-body origin_lane / content_label line, which is part of the
ledger record. This header is migration provenance only; it makes
no claim the entry does not make itself.
Corrections and addenda travel with their entries (Rule 13).
---

## L-152 — A new field on a widely-constructed struct breaks in the dependents' test targets, not the owner's tests — gate `--all-targets` across dependents before claiming the change compiles (2026-12-01)

**Finding.** Adding `exposure` to lumen-engine's `Pose` compiled and passed everywhere the engine's own suites ran; the break was in `lumen-render`'s *test* target, which constructs `Pose` literally (`crates/lumen-render/tests/render.rs`), and it surfaced only under `cargo clippy --all-targets` over the dependent set — after a full "green" test pass on the owning crate and its direct suites. A struct with literal constructors scattered across crates has as many break sites as constructors; the owner's gate cannot see them. The gate that sees them is mechanical: build/clippy with `--all-targets` over every workspace member that depends on the changed crate, run before the landing claim, not after.

**Applies to.** Any additive change to a shared struct/enum in a multi-crate tree (clip/pose/rig types especially): the acceptance run is the dependents' all-targets build, and a "tests pass" claim scoped to the owning crate is UNVERIFIED for the tree.

origin_lane: qompassai (lumen) · content_label: sfw

**Status.** Recorded 2026-12-01 — exposure-track lane (OpenToonz walk Item 1); evidence: clippy log `/tmp/item1-clippy.log` (E0063 at lumen-render/tests/render.rs:84) and the clean re-run `/tmp/item1-clippy2.log` (exit 0, zero warnings) after the one-line fixture fix. Full record: opentoonz-adaptation-20261201/ITEM1-RECORD.md.

---

Provenance: rig-lessons ledger entry L-152 at ledger line 4183 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-50 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-50 — A battery slot that invokes a missing script is a silent no-op: every slot must be able to fail loudly (2026-11-27)

**Lesson.** Every Prima stage battery (stage2/4/5) ends with a
"twin render" slot invoking `scripts/render_twin.py` — a file
that never existed in the tree. Blender exits 0 on a missing
`--python` file, the battery's grep finds no verdict line, and
nothing fails: the slot has been a no-op in every battery that
inherited it, while the batteries' records imply a twin-render
gate ran. The Stage 5 lane caught it only because it needed the
twin proof and went looking. A gate slot whose failure mode is
silence is worse than no slot — it manufactures confidence.
Comparators in particular must ship with a planted-difference
self-test (render, drive a key, re-render, require FAIL) —
a comparator that has never failed cannot be trusted to pass.

**Applies to.** All gate batteries and harnesses, all fleets:
audit every invoked path for existence; every slot prints a
verdict line or the battery fails on its absence; new
comparators land with their self-test evidence attached.

**Status.** Recorded — rig-laplace-programme-20261127,
rung2-battery/ (render_twin.py authored with TWIN_RENDER_ERROR
+ exit 3 on any infrastructure failure and a --self-test mode).

---

Provenance: rig-lessons ledger L-50 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
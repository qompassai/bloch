---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-12 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-12 — Full-scene AO bake blackouts interleaved shell constructions

**Lesson.** Prima's hair is interleaved shells 2–5 mm apart; a
typical lock surface's normal hemisphere is ~99% covered by a
sibling shell or a guide (two instruments agree: Cycles bake
and `scene.ray_cast` hemisphere probes). A naive full-scene AO
bake therefore renders the mass near-black (build v1: fixed-mask
p50 58.4, silhouette −19.0). The working policy is two-term:
per-object sibling-group AO (self + construction layer-group +
non-hair scene; covering shells and guide objects excluded),
plus full-scene AO used only compressed (0.80 + 0.20·A_full),
plus explicitly authored form terms (tube-edge falloff,
root→tip gradient) for the view-independent component a bake
cannot produce.

**Evidence.** Prima hair data pass, correction C3 + §3.3 —
`~/workspace/prima-hair-datapass-20261126/RECORD.md`
(73/73 hair objects baked under the two-term policy, zero
failures; gate series v1 blackout → v10 all-structure pass).

**Applies to.** Hair and layered-cloth bakes on any character
built from interleaved shells; any AO bake whose occluder set
has not been thought about.

**Status.** Adopted-into the Prima hair build
(`scripts/build_datapass.py`); recorded — pending adoption by
future hair/cloth passes.

---

---

Provenance: rig-lessons ledger L-12 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
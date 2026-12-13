---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-05 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-05 — Face UVs live in a V+6 tile: toon samplers must REPEAT, not CLAMP

**Lesson.** Prima's face UVs (and the rung-6 chassis's) sit in
an integral **V+6 tile** of the packed atlas. The engine's toon
samplers were `CLAMP_TO_EDGE`, which pinned every face read to
the atlas edge row — the face sampled one edge line regardless
of the parameter vector. The cure is sampler wrap: toon
samplers are now **REPEAT** (`backend/vulkan.rs`); the proving
suites stayed green after the change.

**Evidence.** Toon-layer rung-1 census, finding F3 —
`~/workspace/torogao-toon-layer-20261127/RECORD.md` (Deliverable
1; cure in commit `96b6a11` on `pax/toon-layer-20261127`;
toon_proving 1/1 and gapfix_proving 2/2 re-run green after the
sampler change).

**Applies to.** torogao-render3d toon sampling; every character
export whose UVs tile outside [0,1] — assume the canonical-base
family until censused otherwise.

**Status.** **ADOPT ESTATE-WIDE** — cured in the toon layer;
pending the artefact programme for any other sampler of the
same atlases.

---

Provenance: rig-lessons ledger L-05 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-06 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-06 — The estate `.rgba` extraction is V-inverted vs engine sampling; the face-SDF route was dead in every engine render

**Lesson.** The Blender-buffer-order `.rgba` extraction the
estate uses is **row-flipped** against how the engine samples
the same texture. Consequence: the face-SDF route (blush, nose,
lip shading) has been dead in **every engine render of a real
model to date**, including the R8 bundle evidence frames — they
were rendered with the route dead. The synthetic proving
fixture is engine-native and unaffected, which is why the
suites never caught it. Measured on Prima's fixture: the blush
probe pair was pixel-identical before the row flip and
separates after; the cheek-vertex mask hit-rate after the flip
matches the painted blobs (17.5% at G>100, forehead 0). Any
Blender-extracted fixture must carry **engine-order rows**;
the convention is written into the lane fixture's
`fixture/manifest.json`.

**Evidence.** Toon-layer rung-1 census, finding F4 —
`~/workspace/torogao-toon-layer-20261127/RECORD.md`
(Deliverables 1–2; probe-pair measurements as above).

**Applies to.** Every Blender→engine texture path (canonical
base, Fleet-A exports, R8 bundle); every past engine render of
a real model is suspect on the face-SDF route specifically.

**Status.** **ADOPT ESTATE-WIDE** — convention recorded in the
rung-1 fixture; pending the artefact programme. R8 bundle
evidence frames predate the correction and must be re-read
with this entry in hand.

---

Provenance: rig-lessons ledger L-06 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
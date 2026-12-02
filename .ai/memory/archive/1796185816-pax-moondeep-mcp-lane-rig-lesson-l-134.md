---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-134 (ledger line 3933) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-134
Ledger line: 3933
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

### L-134 — Packed-ID bakes: per-island rasterization, painter priority, and a 1-texel dilation for the flip fixed-point row (2026-11-30)

**Lesson.** A packed material-ID channel survives the engine census when it is authored as (a) per-island triangle rasterization in wrapped UV space — never bounding-box fills (Prima's bbox bake: face 65.1%, body read as hair); (b) an explicit painter priority where islands overlap (ascending ID/mesh/zone so garments paint over body); and (c) a 1-texel dilation of every island after painting. The dilation is not cosmetic: under the engine's effective addressing (row = P−1−floor(v·P) at exporter-flipped UVs), paint on exact texel-integer rows — above all v = 0.5, the flip's fixed point, where atlas cell centres love to sit — reads one row off, and a point-UV zone (a whole island on one texel row) reads as background entirely (Lana: Mouth 0.0, Pupil 0.93, Shoe 0.82 before dilation; 1.0000 on 38,666 samples after, controls tripping). A V-flipped sidecar is NOT the cure: measured, it inverts the census (F 0.9967 → 0.2022); the unflipped dump is the engine-correct pairing.

**Evidence.** Lana data-authoring tranche, 2026-11-30: `~/workspace/lana-data-authoring-20261130/RECORD.md` (blend census 1.0000/38,460; GLB census 0.9967 → 1.0000/38,666 across the dilation; probe of the disagreeing samples showing every miss at v = 0.5, row 511 vs paint 512).

**Applies to.** Every future packed-channel bake or re-bake (any girl, any atlas): rasterize per island, order the painters, dilate one texel, and census under the engine's addressing with planted flip/wrong-UV controls in the same session.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana data-authoring lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-134 at ledger line 3933 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
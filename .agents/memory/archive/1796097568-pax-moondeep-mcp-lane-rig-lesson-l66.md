---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-66 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-66 — A pure-axis upper-arm rotation does not project to its world direction; compensate on the measured yaw component, and aim from the shoulder (2026-11-27)

**Lesson.** Petra's inspection_point v3 re-author (MoonDeep
tranche 1, Owner verdict 2026-11-27: v2 NOT admitted, "re-author
the point dead-ahead") measured the mechanism behind L-62's
drift on her cured rig. A pure −x local rotation on the RightArm
rotates about the bone's local flexion axis, whose world
projection is not the facing plane: the reach lands rotated
about the vertical. The compensating component is a measured
delta-y on the same joint (≈8.9 mm of lateral hand travel per
degree on Petra; δy = −14° centred her reach from −122.8 mm to
+1.4 mm lateral, and levelled it, −26 mm → +13 mm vs shoulder
height, at 538 mm forward). The delta-z component is a twist
about the arm's own axis and is laterally inert (≤0.4 mm/°) —
it cannot fix drift, whatever its sign feels like.

**Refinement of the measure (extends L-62).** L-62 decomposes
the hand's displacement vs frame 0; that travel figure conflates
the arm's rest hang with the reach direction. Petra's rest hand
hangs 102 mm inboard of her shoulder, so her travel-lateral read
≈225 mm (≈26°) while the reach direction itself (shoulder →
hand) erred 122.8 mm (13.2°). For an AIMING judgement (a point,
a reach at a target), decompose shoulder → hand against the
straight-ahead line through the posed shoulder; keep the
frame-0 travel decomposition for travel gestures. Both numbers
belong in the pack; the gate binds the direction.

**Generality.** The trap is structural, not Petra-specific: it
follows from the shared template's RightArm rest orientation,
so any girl's dead-ahead forward reach authored as a pure −x
rotation should be expected to drift the same way — tranche 1
contains no other dead-ahead reach (Wrenna's wave is a sideways
raise by design; Solenne's vow and Vesper's salute are
raise-to-chest gestures whose direction proofs matched their
SHOULDs), so no other tranche-1 clip is implicated. The
compensation MAGNITUDE is per-girl: re-measure on the serving
rig before authoring (Rule 4) — Petra's −14° is hers, proven on
her rig only. Applies to the left arm symmetrically in
structure; no left-arm reach has been measured yet.

**Evidence.** Petra point v3 lane, 2026-11-27: probe on
petra_cured.blend (sha256 ce40bdbc…) reproducing the v2 bind
exactly (f28 hand (−435.6, −530.7, 1438.3) mm), candidate scan
(δy dominant, δz inert), solved δy −14° re-measured at
(−311.4, −545.3, 1477.5) mm; v3 frozen (freeze b75d0bd8…).
Record: ~/workspace/moondeep-animation-tranche1-20261127/
RECORD.md §12; verdict-packs-v1/petra/PACK-ADDENDUM.md. The v3
bind itself is HELD-UNTESTED (primo GPU wedge, §6 pattern) —
the probe numbers above are pose measurements, not renders.

**Applies to.** Every code-authored forward-reach or pointing
gesture on any estate rig sharing the template armatures.

**Status.** Recorded — applied in Petra inspection_point v3
(probe-verified; bind pending GPU recovery).

---

Provenance: rig-lessons ledger L-66 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-41 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-41 — The zone defect is cured at the builder: zones derive from the artefact's own rings, and zone truth on cured artefacts is read from the artefact's own morphs (2026-11-27)

**Fact.** The fleet builder cure owed by L-40 is done. Zones in
all four builder copies of record are now derived from the
artefact's own scaled loft rings — LIP = the front verts of the
two rings bracketing scaled mouth_z; LID = the rings from the
highest ring below the eye line upward, split at the eye line —
and the raw-frame constants moved into the scaled frame with
them (sculpt gaussian centres, teeth, mouth interior, forehead
brow-falloff band). Ported from the Lana rung-1 builder; the
changed zone block is byte-identical across the four copies
(sha256 2314831b…), and after the cure all four `build_head`
functions are byte-identical whole (9ef90c03…). Proof: Sable
(LIP 0 witness) rebuilt end-to-end — the uncured baseline is
byte-identical to her shipped GLB; cured, she reads LIP 0→6
(pattern-verified 6/6), LID_U 2→16/side, LID_L 4→4, with A10.1
and A10.2 identical to shipped on every figure. Katya (control,
LIP already full) reads LIP 6→6, LID_U 2→17/side — no
regression. The fleet is NOT rebuilt; per-girl cures are rung
work in the census order (Prima-Fleet-A + Lux first).

**Two instrument laws banked with the cure.** (a) A census
instrument that replicates a builder inherits that builder's
frame: the stock `census_zones.py` replicates the OLD frame and
reports LIP 0 on the cured witness — on cured artefacts, zone
truth is read from the artefact's own shape-key deltas in the
.blend by exact ring-slot membership, never from GLB position
replication (which also carries ±1-vert recovery dust: the
census's shipped-Sable LID_L 5/side vs the builder's own 4/side).
(b) "Byte-identical zone code" is not "byte-identical builder":
the strobe copy's `build_head` differed from the other three in
exactly one block outside the zone code — unscaled ear
constants — found only by hashing the whole function. The cure
syncs it; hash functions, not hunks, when copies must agree.

**Watch item.** The rescaled forehead brow-falloff band can land
entirely on lid-zoned rings (Sable: its SKIN population 8→0;
brow channels still fire from the BROW_ ribbons). Rung lanes
report the falloff population by name, per the cure procedure.

**Evidence.** `~/workspace/fleet-builder-cure-20261127/RECORD.md`
(cure, hashes, zone truth, gates) +
`~/workspace/fleet-builder-cure-20261127/CURE-PROCEDURE.md`
(per-girl rung procedure incl. frozen-clip re-bind rule) +
`proof/` in that directory (proof GLBs, blend zone-truth and
diff readings, battery/census JSONs).

**Applies to.** Every Fleet-A rung lane and any lane building
from the four copies of record; per-girl snapshot builder copies
are historical artefacts, not build sources.

**Status.** Recorded — builder cured and proven on one witness
+ one control; per-girl rebuilds outstanding in census order.

---

Provenance: rig-lessons ledger L-41 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
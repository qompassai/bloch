---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-102 (ledger line 3500) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-102
Ledger line: 3500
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

### L-102 — A bend battery that applies rotation about bone local X measures its own application, not the rig: the flexion axis must be measured and used (2026-11-30)

The A10.1 battery applied elbow/knee flexion as an euler
rotation about each bone's local X axis. On the estate's
exported rigs that axis is nowhere near the joint's flexion
axis: measured tilt of local X from the segment-plane normal
(rest joint positions, the battery's own triples) is
80.66–81.17° at the fleet elbow, ~87.6° at the knee, and
40.07° / 87.96° on Prima. A rotation about a tilted axis
closes the segment angle by less than the applied angle —
Rodrigues' formula predicts the achieved from-rest read from
the tilt and the rest bend, and the prediction matched the
measured read to **0.000° on all 20 joint-runs (10 rigs × 2
joints)**. Rotating about the measured axis instead, every
rig achieves the applied angle exactly (elbow 110.00°, knee
100.00° from-rest), and a planted-axis control armature
(local X planted 25°/28° off the true axis by bone roll)
reproduces the whole chain: old battery mis-scores it
102.53°/88.23° against prediction 102.55°/88.21°, corrected
battery scores it 110.00°/100.00°. The rigs were never short
of travel; the L-101 FAILs were an application artefact. Two
corollaries with their own teeth: (1) the local-X knee
rotation folds the shin **forward** on all ten exports (foot
Δy ≈ −0.37…−0.43 m at 100°) while the axis rotation folds it
backward — direction findings recorded against a local-X
application (e.g. L-37's "inverted sign law") are properties
of the application, and the corrected battery's flexion sign
is probed by a 10° closure test, never inferred from distal
displacement; (2) a mesh-centroid-derived axis agreed with
the skeletal axis at the elbow (≤3.5°) but its knee
displacement classification flipped on 3 of 10 rigs — the
skeletal segment-plane axis is the gate axis.

**Evidence.** Execution record
`~/workspace/a10-axis-20261130/RECORD.md` (method + error
budget, control assertions, per-rig axis table, sensitivity
analyses); corrected instruments of record: fleet
`measure_battery.py` sha256 `ee0ee035…`, Prima adaptation
`d1c16499…` (pre-axis copies retained as
`.pre-axis-20261130`); per-rig axis JSONs and corrected
battery JSONs on primo at
`~/.local/share/pax/a10-axis-20261130/out/` and copied to
`~/workspace/a10-axis-20261130/evidence/`; rule-13 re-issues
in `A10.1-PRIMA-CANONICAL.md`, `lana-rig-20261127/RECORD.md`,
`reverse-rig-estate-20261129/runs/sloane/RUN-RECORD.md`, and
the addendum in `a10-convention-20261130/RECORD.md` §7.

**Applies to.** Every bend/rotation battery and every
pose-application probe on exported rigs (GLB/VRM round-trips
especially, where bone rolls are whatever the exporter
wrote); any instrument that applies a rotation and reads an
angle.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Owner ruling (2026-11-30 05:28 PT)
executed 2026-11-30; the corrected battery is the instrument
of record and all ten rigs stand at A10.1 PASS (5/5, leak
0.0%). The seven MoonDeep rigs' §4 record re-issue remains
the named follow-on from L-101, now carrying PASS numbers.

---

Provenance: rig-lessons ledger entry L-102 at ledger line 3500 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
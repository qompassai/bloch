---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-09 (ledger line 2831) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-09
Ledger line: 2831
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

**2026-11-29 — L-45 adjudicated: the Rust clip evaluator reads segment-START interp; the Blender proof binders read segment-END and never evaluate Hermite.** A two-segment probe clip (cubic segments, final key step per format law) discriminates the readings mechanically: hand-computed start-key Hermite gives f12=132, f36=114; the bind_proof-lineage `sample_keys` gives f12=120 (linear), f36=240 (final segment held at its start value). `torogao-runtime::clip_eval` returned exactly 132/114. So the L-45 seam-hold defect is confined to the Blender proof route (which also flattens every cubic channel to piecewise-linear); the frozen format and the runtime evaluator were never defective. Rule: any proof render must name its sampler, and verdict renders go through an Appendix-C sampler twin-verified against the runtime evaluator. (LANA IDLE.T2 lane; probe + full record in `~/workspace/lana-model-animation-20261129/idle-t2/evidence/l45-adjudication.txt`.)

**Fritsch–Carlson tangents cannot be stored on rotation channels.** FC's limiting zeroes a key's tangent wherever adjacent secants change sign or a segment is flat — at every extremum and rest-adjacent key of a sparse euler table — and the format validator refuses any rotation value or tangent with norm² == 0.0 (TG-CLIP-ZERO-QUATERNION). Symmetric straddle keys fail identically (zero secant between them). Estate practice is consistent: all 72 Lana clips author joint channels linear-only; cubic lives on scalar channels. Where cubic rotations are required, the workable scheme is cyclic Catmull-Rom tangents (FC's initialisation, un-limited) with extremum keys shifted +1 f where symmetry would zero them, deviation against the unstorable FC reference measured and reported (this lane: 0.10–1.54°, worst on the channel whose rest boundaries FC distorts most). A channel that is flat across the loop seam additionally needs real (if micro) motion authored there — a step edge segment into a hold reads as a velocity snap under measurement (0.314 °/f trip) where a slow drift passes at 0.010 °/f.

**A velocity-continuity gate is cheap and catches what censuses cannot.** Sample the periodic curve at 8× clip rate; budget: join and seam velocity steps ≤ 0.25 × channel peak speed; a planted linear corner and a planted step must trip at > 0.50 × peak (this lane's control tripped at 1.000 × peak on both plants). The same gate on the linear-authored predecessor clip trips exactly where the eye would look: the glance onset (step = 1.00 × peak) and the seam. An integer-frame-only evaluator can still anchor fractional sampling: a bit-exact Python twin (digest equality over 194 ticks × 48 channels, both rates) proves the fractional path is the same mathematics.

**Applies to.** Every estate clip lane using torogao-motion-clip/2 (hand-animation programme, companion/ache surfaces, future rigs); the FC/validator interaction binds any girl's clips, the drift cure and glance numbers are Lana's.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/lana-model-animation-20261129/BUILD-LOG.md`; `idle-t2/evidence/` (l45-adjudication.txt, velocity_r24/r30/control/t1.txt, census_range_twin.txt); probe `idle-t2/probe/l45_probe.clip.json` (freeze f332b5d8…).

**Status.** Recorded.


---

---

Provenance: rig-lessons ledger entry U-09 at ledger line 2831 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
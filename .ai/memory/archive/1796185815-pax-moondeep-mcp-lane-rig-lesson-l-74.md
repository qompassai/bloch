---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-74 (ledger line 2387) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-74
Ledger line: 2387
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

### L-74 — Retarget channels are pose-local: solve with the parent-RELATIVE rest rotation, and gate on a synthetic fixture before trusting any trajectory (2026-11-27)

A world-space-delta retarget that converts to clip channels with
each bone's armature-space `matrix_local` double-counts every
parent's rest orientation: frame-0 channels come out holding
rest-orientation quaternions (Spine −90° X) instead of pose-local
rotations, and the bound frame 0 sits 528 mm of vertex displacement
away from where it should. The cure is one factor —
`R_rest_rel = parent.matrix_local⁻¹ @ bone.matrix_local` — plus a
fail-closed self-check inside the retarget (reset pose, re-apply
channels binder-style, frame-0 bone-head error ≤ 5 mm) and a
binder-faithful probe whose frame-0 vertex displacement must land
on the known authored-rest signature (≈57 mm mean for the MoonDeep
rigs) before any trajectory number is believed. Calibrate the
whole path on a synthetic BVH whose FK ground truth is analytic:
on the mocap-bridge fixture the corrected path measured planted-
ankle drift 0.0 mm, peak frame exact, and an amplitude ratio of
0.9614 that is exactly the hips/limb scale — rotation-exact
transfer means absolute reach scales by the target's limb ratio,
so judge technique clips in angle space. A planted +3-frame shift
control must move the phase metric by exactly +3 while drift and
peak height stay invariant; it caught a broken correlation
estimator (read +1/−4 on a 0/+3 truth) before it could certify
anything.

**Evidence.** Mocap-bridge spike, 2026-11-27 —
`~/workspace/mocap-bridge-spike-20261127/RECORD.md` §§2–3, with
`evidence/calibration_verdict.json` (measure.py) and the frozen
calibration clip (freeze `e3affe93…`) in the same folder.

**Applies to.** Any BVH/mocap retarget onto estate rigs
(mocap-authoring bridge, Descent technique clips); any channel-
space conversion that ends in pose-bone local rotations.

**Status.** Recorded at spike close — the back half is adopted
with the fixture as its standing gate (RECORD §6); the front
half (video → GVHMR) is unproven pending primo GPU recovery,
Owner SMPL-X provisioning, and an Owner go-ahead on the GVHMR
repo (execution-risk flag).

---

Provenance: rig-lessons ledger entry L-74 at ledger line 2387 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
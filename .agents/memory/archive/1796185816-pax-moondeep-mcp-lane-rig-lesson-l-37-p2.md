---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-37-post2 (ledger line 3022) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-37-post2
Ledger line: 3022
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

### L-37 — Pose records bind absolute, and hand-on-hip on a Fleet-A rig is a probed total, not an euler guess

**Lesson.** Two halves. (1) A one-frame pose record breaks both
delta conventions the clip binders use: delta-from-frame-0 hips
translation binds to zero (the pose's frame 0 IS the pose — bind
absolute against the authored clip-space rest [0, 0.98, 0], the
L-30 law), and delta-form parameter binding zeroes every state
parameter (bind absolute, the L-36 law: eyelid_aperture 760 ->
Fac_Eye_Close 0.24). (2) Hand-on-hip cannot be authored from
the sway/idle euler vocabulary: on Umbra's rig the left arm's
abduction is local **-z** (the clips' +z arm ease is inward),
forearm local **+x** swings the hand backward and **-x**
forward/up (the first unprobed authoring put the hand at
(0.128, -0.312, 1.272) m — forward and at chest height). The
probed totals that land the hand on the hip: LeftArm euler
(5, -40, -18), LeftForeArm (15, 0, 55) -> evaluated hand
(0.151, 0.054, 0.937) m, elbow x 0.309 m; mirrored to the right
arm as (5, 40, 18) / (15, 0, -55) and confirmed symmetric by
the bind probe (152.4 vs 152.9 mm hand-to-hips). Pose records
store such joints as totals (channel value = delta . rest =
total), with the probe cited in the op log.

**Evidence.** Umbra intake consumption lane, 2026-11-29 —
`~/workspace/torogao-hand-animation-20261126/intake/UMBRA-CONSUMPTION-20261129.md`
(sign-probe section, bind probes) +
`intake/consumption-20261129/{author_poses.py,bind_pose.py}`.

**Applies to.** Every pose record (DESIGN section 4) on every
rig; the sign law itself is per-rig until probed (L-29) — the
MoonDeep pair shares one body, so it is proven for both.

**Status.** Adopted-into the Umbra pose records; recorded —
pending adoption into the pose-library practice.

---

Provenance: rig-lessons ledger entry L-37-post2 at ledger line 3022 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
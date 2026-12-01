---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-49 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-49 — A gate measure calibrated on a construction dies with that construction: redefine against the surface the part seats on, and gate the differential (2026-11-27)

**Lesson.** Prima's check_face carried two measures whose
definitions encode the superseded hovering-dome iris: `iris
seating` reads the front-most face-plate vertex in the iris band
(the Stage 3-deleted bridge was that vertex's home), and `iris
depth` reads the iris bbox depth (the dome's own depth; on the
ball-seated patch the same statistic reads the *ball's* curvature
span). Result: the gate passes the dome (0.037 in band) and fails
the patch (0.071 OUT), and the seating number (−0.528 parent,
−0.543 candidate) does not move when the eye is rebuilt — it no
longer measures seating at all. The cure is to re-measure against
the surface the part actually seats on (the sclera's front
surface): rim/pole proud offsets separate the constructions by
millimetres, and the pole-minus-rim **differential** (patch
0.05 mm, dome 6.88 mm) is the gate-grade statistic because a
sampler's constant offset cancels in the subtraction. Absolute
bands centred on a build spec are not validated until the
sampler is calibrated against the build's own sampling code —
a ≈ −1.0 mm constant offset on the candidate, identical on both
eyes, is an instrument offset, not a construction property, and
must be reported as such rather than tuned around.

**Applies to.** Every gate measure on every fleet: when a
construction is superseded, audit each gated measure for
landmarks or statistics that only exist on the old construction
*before* trusting its verdicts on the new one; a measure that
cannot move when its subject is rebuilt is already dead.

**Status.** Recorded — rig-laplace-programme-20261127,
rung1-checkface/REDEFINE.md (probe reproduces both old measures
exactly on both blends; adoption delta proposed, gate of record
unmodified).

---

Provenance: rig-lessons ledger L-49 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
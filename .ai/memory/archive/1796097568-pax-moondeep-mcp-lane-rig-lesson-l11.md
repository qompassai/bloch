---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-11 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-11 — The weight-quality rung is geodesic assignment + joint sharpening + region masks (the F1 definition)

**Lesson.** Raw proximity weights are too soft across joints
(battery under-rotation 5–9°: elbow −5.0°, knee −8.8°, hip
−8.5°, shoulder −4.6°) and bleed where limbs touch the body
(arm→belly leak 2.65% — an A10.1 FAIL). The fix is defined,
not yet built, as canonical-fit rung **F1**: (i) geodesic-aware
assignment — distance through the mesh, not through air;
(ii) joint sharpening — renormalisation biased to the nearest
segment until under-rotation ≤ 2°; (iii) region masks as hard
constraints, so the named leak is impossible by construction
rather than tuned away. Gate: battery PASS on the spike mesh —
leak 0.0% by the mask definition, all five angles within ±2°.

**Evidence.** Autorig spike — `~/workspace/autorig-20261127/SPIKE.md`
§§Results, F1 (gate stated in the rung definition).

**Applies to.** Canonical-fit autorig (its F1 rung); any
future proximity/geodesic weighting route. Not applicable to
the Fleet-A builder (analytic weights, L-10).

**Status.** Recorded — rung scoped, unbuilt.

---

Provenance: rig-lessons ledger L-11 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
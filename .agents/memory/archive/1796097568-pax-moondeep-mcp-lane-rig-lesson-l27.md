---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-27 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-27 — The battery's z_scale recovery misplaces the bust band for any girl taller than ~1.71 m

**Lesson.** measure_battery.py recovers z_scale as
`height / 1.68`, but the artefact's true maximum z is the
hair-cap pole (1.7006 unscaled), so the recovered scale is
biased ×1.0119 and every measurement band centre lands
1.235 · zs · 0.0119 too high. The whole prior fleet shares
zs_true = 1.0119 and survived on a **0.13 mm window margin**;
for zs_true ≳ 1.02 the ±0.015 m bust band misses the bust row
entirely and reports circumference 0 (Petra, zs 1.0476: bust
row at z 1.2938, band window [1.2942, 1.3242] — a 0.4 mm
miss, verified by GLB ring census). A zero from this band is
an instrument miss until the ring census says otherwise.
Cure discipline (L-15): do not edit the fleet instrument
mid-fleet; carry a supplementary at-row instrument that
replicates band_circ exactly with centres at the true section
rows (row z × the build's recorded z_scale), and flag the
figure wherever it is used. The supplementary's at-row hip
is contaminated by the thigh-top ring — scope it to bust.

**Evidence.** MoonDeep party rigs lane 2026-11-27 —
`~/workspace/moondeep-party-rigs-20261127/build/band_at_row.py`;
at-row figures equal the primary's to the printed digit on
all three girls where both land (Wrenna, Sable, Vesper);
RECORD.md §Instrument findings.

**Applies to.** Estate-wide — every future Fleet-A build
whose spec height differs from the 1.70 m frame, and any
re-measurement of the existing girls at a new scale.

**Status.** Recorded; fleet instrument unmodified by design.
A repair to the battery's scale recovery (use the build
record's z_scale, or the hair-cap pole) is proposed for the
canonical-base programme to adopt deliberately, not lane-side.

---

Provenance: rig-lessons ledger L-27 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-53 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-53 — A luma-based pixel-diff count has a blind spot exactly where shadows live (2026-11-27)

**Lesson.** The tranche's first pixel-gate instrument counted
differing pixels through an ITU-R luma conversion. A pure
blue-channel diff of (0,0,8) converts to luma 0 — invisible to the
count — while the RGB diff bbox (which is channel-true) showed
pixels the count denied: Umbra's blink_look bbox reached y 324
while the "below-neck" luma count read 0. Deep-shadow and hair-edge
diffs are precisely the small blue-heavy diffs luma erases, so a
confinement gate built on luma can certify confinement that is not
there. The cure is a channel-max differing mask (per-pixel max over
R/G/B channels); re-running with it moved counts (Solenne blink
peak 6,494 → 7,301 px) and surfaced the true below-neck figure
(Umbra: 2 hair-edge px). No verdict changed; every count did.

**Applies to.** Every pixel-diff gate on every fleet: differing
masks are channel-max (or per-channel reported); a bbox/count
disagreement between two reductions of the same diff is an
instrument defect until explained.

**Status.** Recorded — moondeep-animation-tranche1-20261127/
RECORD.md §7 (instrument: build/compare_tranche1.py, chanmax()).

---

Provenance: rig-lessons ledger L-53 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
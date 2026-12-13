# Bloch inbox candidate — A/B-verify a paint pipeline's canvas orientation against the target format's image orientation before its first consumer render

- origin_lane: solenne-uv-reauthor-20261212 (carried verbatim in its record's P3; filed by solenne-albedo-rerun-20261212 per its brief)
- content_label: tooling/process (SFW text)
- proposer: solenne UV re-authoring lane (subagent), propose-only
- filing note: `memory_propose` on /opt/bloch/bin/bloch 0.5.0 requires a bloch root repo session; the lane seat is not a bloch root, so the candidate is handed over as this file for Pax to file.

## Candidate

LESSON (verbatim from the UV lane's record, P3): a paint
pipeline's canvas orientation must be A/B-verified against the
target format's image orientation before its first consumer
render, because a self-consistent census cannot see a storage
flip.

Evidence: the paint pipeline's canvas convention (row 0 = v≈1)
vs glTF image storage (row 0 = the v=0 side) — PNGs saved
row-for-row are sampled V-flipped by consumers; the injectivity
census cannot see it because its sampler shares the canvas
convention. The identical bake with PNG rows reversed rendered
(0.954, 0.925, 0.915) vs the COLOR_1 control
(0.949, 0.925, 0.916). The albedo re-run lane's orientation
control (colour = f(the texel's own v), both writes rendered in
one session) confirmed the cure direction on the full paint
path: reversed write renders the authored orientation
(cheek-band R−B −0.214), plain write renders it flipped
(+0.209). Records: `~/workspace/solenne-uv-reauthor-20261212/RECORD.md`
(sealed `25beb77b…`), `~/workspace/solenne-albedo-rerun-20261212/RECORD.md`.

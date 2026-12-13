---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-22 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-22 — Face-kit data UVs unauthored: the eye kit samples one constant texel

**Lesson.** On Prima's current export the face kit's data UVs
are largely unauthored: Iris/Sclera/Pupil/Film each sample
**one constant packed texel (spec 0.5, ID 2)**; the eye-cover
group (lash/lid/film/socket/double-eyelid) samples scattered
texels and renders as a navy mosaic, worst exactly where
expression peaks. Consequences beyond the mosaic: no fragment
carries ID 5/6/11, so `eye_gloss` and `tear_sheen` have no
landing IDs and are render-unverifiable on this artefact
(their mechanisms are implemented and unit-verified at the
uniform level). This is an **artefact defect class**, not a
shader defect: any export whose data UVs were never authored
will show it. The cure is artefact-side: author the face kit's
data UVs (canonical-base programme), which also unblocks the
two parameters.

**Evidence.** Toon-layer rung-1 census, finding F5 —
`~/workspace/torogao-toon-layer-20261127/RECORD.md`
(Deliverables 1–2: 9 of 13 parameters Full, pupil_dilate
Partial, eye_gloss + tear_sheen not verifiable on this
artefact, both fixtures' pairs pixel-identical).

**Applies to.** Canonical-base artefact programme; every
character export entering the toon layer (census the data UVs
before blaming the shader).

**Status.** Recorded — cure owned by the artefact programme.

---

Provenance: rig-lessons ledger L-22 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
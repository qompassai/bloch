---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-147 (ledger line 4116) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-147
Ledger line: 4116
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

## L-147 — Attribution is a fit, not an elimination; nuisance inside the fit or the covariances lie (dimensional attribution lane, 2026-12-01)

1. **Nuisance parameters belong INSIDE the least-squares fit, jointly with the parameters of interest.** Fitted as a preprocessing step (align first, attribute second), the same machinery understated every covariance: clean-rig control chi² ran to 351. With the similarity nuisance (log-scale + 3 rotation axes) appended as columns of the joint design, the identical controls collapsed to chi² ≈ 14.5. Any pipeline that aligns, normalizes, or registers before it measures inherits this: the alignment consumes degrees of freedom and correlates the residuals, and a covariance computed after the fact does not know.
2. **Fixed-axis synthetic motion fabricates degeneracies real motion does not have.** Rotating every joint about one fixed axis made adjacent segment scales exactly collinear (rank loss 1 per adjacent pair, proven by bisection and by applying an SVD null vector: 0.0000 mm joint motion vs 8.67 mm for a random direction) — the fitter reported absurd cancelling deltas (±hundreds of mm) that were pure null-space. Synthetic control motion must compose at least two sinusoids about two different axes per joint, or the control certifies a degeneracy the real data never had.
3. **Zero-weight rows counted in the degrees of freedom silently shrink every standard error.** Gated-out observations (visibility < 0.5) carried weight 0 but still counted in dof; s² was diluted, SEs understated, chi² inflated ~1.55×. dof = (count of w > 0) − npar. Any weighted fit with gating has this bug until proven otherwise.
4. **Blender bone frames are not the glTF document's rest rotations conjugated.** Replicating the Phase-2 replica solver from the rig doc (B-conjugation) put every landmark 200–400 px out; the shipped blend's `matrix_local` values replicate the record exactly (0.00003 px on the by-construction landmarks). The importer's bone frames carry their own convention (Hips `matrix_local` is the B matrix itself, where the doc's Hips rest rotation is identity). Estate rule 4 in its sharpest form: read rest frames from the serving artefact (`matrix_local`), never derive them from the interchange document.
5. **A residual can be solver-caused even when a dimension-shaped knob exists.** Lana's toe residual fires a length clamp at every phase and a "required length" can be computed (0.1075 m vs the rig's 0.0807 m) — but a per-phase foot-length scan shows even the optimal length leaves 7.8–15.9 px of the 9.3–19.4 px residual, because the toe tip is over-constrained by the solver's construction (sphere about an ankle anchored by a different read; a photographic read gives a ray, not a point, so the along-ray depth is unobservable). The counterfactual battery (vary the knob, recompute exactly) is what separates a dimensional cause from a dimensional-looking symptom. Price the counterfactual before proposing the dimension.

**Evidence.** `~/workspace/mocap-transposition-test-20261130/DIMENSIONAL-ATTRIBUTION-RECORD.md`; tools + results in the phase2 toolchain (`dimfit.py`, `dimfit_results/`): controls A1/A2/B1/B2/C all PASS (forearm −10.60 ± 4.01 mm recovered vs −8 mm injected; clean max|t| 2.58; degradation trend share 0.4496 vs 0.25 bound); Prima dimensional share ≤ 16.1% with every candidate failing the joint-recompute gate (sheet empty, honestly); Lana ankle proven solver-caused by counterfactual (reach 1.00 → 0.00 px at all phases).

**Applies to.** Every attribution or rig-adjustment proposal from photographic tracks; every weighted least-squares fit with gating or pre-alignment; every synthetic control rig; every Blender-vs-glTF rest-frame question.

origin_lane: ntranch · content_label: sfw

**Status.** Recorded 2026-12-01 — measured on the validity test's own artefacts; fitter control-validated before either rig was judged.

---

---

Provenance: rig-lessons ledger entry L-147 at ledger line 4116 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
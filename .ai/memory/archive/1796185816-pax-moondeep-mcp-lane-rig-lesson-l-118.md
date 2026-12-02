---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-118 (ledger line 3741) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-118
Ledger line: 3741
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

### L-118 — Separate material colour from pipeline colour with a flat-drive probe (2026-11-30)

**Lesson.** A rendered colour that disagrees with canon has three possible homes — the material's constants, the node chain's mixing, and the render pipeline (lights + view transform) — and they are separable in one sitting: (1) sample the constants in the saved file against canon samples (h-5's iris centre was 2.5–3.7× too desaturated in G/R at the constant level); (2) drive the BSDF base colour with a flat RGB node at the target colour, bypassing the whole chain — if it still renders washed, the chain is innocent; (3) dose the suspected BSDF term (Specular IOR Level 0.25 → 0.0 moved G/R only 0.348 → 0.316: not the sheen). What remained was the stage's AgX view transform: its channel cross-talk scales with the red channel's HDR value, so bright saturated reds render salmon/pink no matter how pure the albedo (flat (0.80, 0.008, 0.045) rendered sRGB (248, 157, 158)). Consequence for art-directed constants: pick them by the rendered artefact through the estate's own pipeline (deepen albedo, and dim bright accents — cross-talk ∝ HDR red), and record the raw canon samples beside the compensated constants so the compensation stays auditable. A census mask calibrated on flat art (B−G > 8) may also miss the rendered feature (rendered heart B−G = +6): measure with the render's own hue separation and say so in the pack.

**Evidence.** `~/workspace/prima-eye-cure-20261130/VERDICT-PACK.md` colour section (probe scripts `work/probe_spec.py`, `work/probe_vt.py`, `work/probe_flat.py`; flat-drive and dose-response numbers as recorded there).

**Applies to.** Any colour verdict on a rendered artefact estate-wide — face states, costume colours, prop paints — whenever a render disagrees with its source art.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Prima h-6 eye-cure lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-118 at ledger line 3741 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
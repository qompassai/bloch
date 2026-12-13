---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-103 (ledger line 3561) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-103
Ledger line: 3561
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

### L-103 — A GLB-only rig cannot be bound by material-carrier binders: rebuild the blend as builder-blend + transferred morph deltas (2026-11-30)

**Lesson.** Every estate GLB carries only ExportVC + Hair materials; the material carriers the binders depend on (Skin flush/sheen MixRGB, the Denim D3 shell filter, Thong/Metal/Nipple slots) exist only in builder blends. When a rig's artefact of record is a GLB with no builder blend — Lana's rig of record `8ca58a48…` (the limb-aware dial candidate) is the first — the binding route is: take the nearest builder blend (same basis, untouched) and transfer the GLB-only morph targets into it as new shape keys. Transfer mechanics that matter: (1) match verts by nearest position (KD window 4e-5 m), NOT by exact position key — after a build pipeline re-exports, ~3% of verts (108/3505 on Lana's Body) straddle a rounding bucket and exact-key matching fails on them while their true neighbours sit ≤0.0008 mm away; (2) among position neighbours, prefer the vert whose skin signature (top-3 group/weight pairs) matches — a limb-aware warp is a skin-weight blend of per-bone fields, so position alone is not a safe key where signatures diverge; (3) verify in the same session by evaluated comparison against the GLB artefact itself at every dial state the transfer claims (Lana: ≤0.0005 mm max deviation at dial 0 and dial 1, all four meshes, silhouette width identical to the micron). A transferred blend that has not been evaluated against its source GLB is a claim, not a twin.

**Evidence.** `~/workspace/lana-tranche1-ror-20261130/RECORD.md` §1 + `work/make_ror_blend.py` + `work/evidence/ror_blend_report.json` (match counts, max match distance 0.0008 mm, verify block); the failed exact-key first attempt is recorded in the same record.

**Applies to.** Any GLB-only rig entering bind work — dial candidates, meshfit outputs, future admitted candidates whose builder blend was never saved.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on Lana's rig of record, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-103 at ledger line 3561 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
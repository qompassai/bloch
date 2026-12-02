---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-130 (ledger line 3885) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-130
Ledger line: 3885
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

### L-130 — A toon-bundle bake is an extraction, not an authoring: census the blend's image list before commissioning one (2026-11-30)

**Lesson.** The R8 bundle bake (export_prep_r8.py) creates nothing: it extracts four data textures the character's build already authored (PackedData / Ramp / FaceSDF / SphereMap) and re-carriers the materials. A character whose shading architecture is constant-Principled material zones + shape keys has nothing to extract — the bake's inputs do not exist, and no honest bundle can be produced until a data-authoring pass (packed UV set + PackedData bake, painted FaceSDF island, palette ramp/sphere) has run on that rig. The tell is mechanical and cheap: the blend's image list is empty and every mesh carries a single UV layer. Census `bpy.data.images` + per-mesh UV layers BEFORE commissioning a bundle bake for any character; a zero-image census closes the question in one headless run. Per-girl register fact (Lana only): every blend in her lineage — rung-1 baseline/build, rung-2, rung-3 RoR and successor, tranche-1 RoR, the admitted retopo — carries zero images; her face detail is material bands (Blush/Freckle/Brow/LipShadow…) plus Fac_* shape keys, by the design her admission ratified.

**Evidence.** L-1 bundle-bake lane, 2026-11-30: capstone model census RECORD.md, L-1 appendix (headless censuses of seven Lana blends, all `images: []`; admitted GLB carries TEXCOORD_0 only, no TEXCOORD_1; planted pin control REFUSED/MATCH).

**Applies to.** Any future bundle bake or toon-contract staging for a character not built through the canonical-base data programme (Fleet-A girls first): run the image/UV census at commissioning, and price the data-authoring pass as its own tranche when the census comes back empty — never let a bake lane discover it mid-flight, and never fill the gap with borrowed or synthetic sidecars (a borrowed ramp/sphere restyles the character; a synthetic SDF is the G1-fixture failure mode).

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the L-1 lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-130 at ledger line 3885 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
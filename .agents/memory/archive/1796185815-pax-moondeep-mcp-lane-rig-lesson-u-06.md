---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-06 (ledger line 2795) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-06
Ledger line: 2795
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

**2026-11-28 — Baking a post-Armature Subsurf into shape keys: per-configuration evaluated captures carry every morph exactly; judge a GLB's binding by its peak, not its mean.** Wrenna's promoted smoothing needed the Catmull-Clark surface baked into the base mesh AND all 36 Fac_* keys (the glTF exporter drops morphs when it applies a Subsurf itself). The route that works: for each key configuration (Basis, then each key solo at 1.0), capture the evaluated surface with the Armature modifier disabled — pure Subsurf(cage+key) — take the Basis capture's full mesh as the new base, and write each key's captured positions as that key's data. Vertex order held by construction (fixed cage topology → identical CC ordering per configuration) and was *proven*, not trusted: per-morph displacement statistics against the live-stack surface gave max-displacement ratio 1.000 for all 36 morphs on both the baked blend and the re-imported GLB, with read-back deviation 0.0 and weight sums exactly 1.0. Three corollaries: (1) baking a post-Armature modifier reverses the skinning/subdivision order (LBS now acts on the subdivided verts instead of subdividing the skinned cage) — measured negligible here (bind max identical at 222.7 mm, mean −0.04 mm) but it must be named and measured, never assumed away; (2) a GLB's proof-binding mean drops ~9–13% through the export/import round trip (top-4 influence truncation + split-vert distribution) while the max stays exact — the rig-of-record GLB as control showed the same drop (56.79 → 51.44 mean, max 223.4 exact), so a GLB is judged by peak displacement and its mean ratio to its own blend, never by raw mean against cage figures; (3) Blender's glTF exporter writes all-white COLOR_0 when no material consumes vertex colour — the rig of record's GLB is identically white, so white COLOR_0 is parity, not a bake defect; the real `Col` data lives in the blends.

**Applies to.** Any promotion-grade GLB bake on estate rigs (all MoonDeep girls, canonical-base exports): modifier stacks sitting after the Armature, morph-carrying exports, and any GLB binding verification.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/moondeep-finished-render-20261128/smoothing/RECORD.md` (PROMOTION section) + `smoothing/promoted/gates/` (bake_report, census_blend_promoted, census_glb_promoted, probe ×3, zone ×2 + lip_slots, bind_check ×3 incl. the rig-of-record GLB control).

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-06 at ledger line 2795 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
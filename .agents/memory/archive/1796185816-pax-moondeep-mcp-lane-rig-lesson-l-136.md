---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-136 (ledger line 3957) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-136
Ledger line: 3957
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

### L-136 — Painting an SDF field on a self-overlapping retopo UV: painter priority by depth, front-most last (2026-11-30)

**Lesson.** A retopo UVMap is not an atlas: Lana's eye sphere-unwraps tile the whole texture and her head's front/side/back skin share texels, so a face field painted in polygon order is overwritten by whichever surface comes last in the mesh, not the one the viewer (or the engine's forward fragments) sees — the first paint read R 0.224–0.588 with the lip/blush masks at 0.0 on their own zones. Cure: paint back-most first, front-most last (sort face triangles by centre depth descending), so at every contested texel the visible front surface's field wins; the off-face texels the sphere-unwraps spray are irrelevant because the engine samples the field at the surface's own UVs. Verify at named front-surface texels (a lip texel must carry the lip mask at 1.0), not from global channel statistics, which the spray inflates.

**Evidence.** Lana data-authoring tranche, 2026-11-30: `~/workspace/lana-data-authoring-20261130/RECORD.md` (probe proving the contested texel UV (0.708, 0.483) is covered by 16 face triangles with the side-of-head surface last in polygon order; after the depth-ordered repaint, front-face R 0.70–0.88 and G/B/A reach 1.0 on their zones).

**Applies to.** Any field painted into a character's original UVMap (SDF, masks, wear) on retopo geometry: assume overlap, order painters by depth, and probe named texels on the visible surface.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana data-authoring lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-136 at ledger line 3957 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
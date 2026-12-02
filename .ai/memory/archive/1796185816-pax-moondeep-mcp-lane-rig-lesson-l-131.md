---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-131 (ledger line 3897) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-131
Ledger line: 3897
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

### L-131 — Patch-carrier winding is per-construction, and a carrier can be probe-alive yet render-occluded (2026-11-30)

**Lesson.** Two facts from Sloane's S-2 carrier graft (blush/tear/dilate/tongue patch carriers, L-35 pattern). (1) Triangle winding for radial patch fans is NOT uniform across the patch: on a face whose front is −Y, the centre-fan triangles (centre, ring[k], ring[k+1]) and the tear-strip rows need one order, while the ring quads (inner[k], outer[k], outer[k+1]) / (inner[k], outer[k+1], inner[k+1]) were already correct in the opposite order. A blanket flip "to fix the normals" fixed the fan and broke the quads — an evaluated-mesh normal census by material read 20 front / 40 inward on the intermediate blend; the split winding reads 60/60 front. Census the normals per material after any graft; never trust a uniform winding rule. Wrong-wound patches render pale/washed under the bench sun instead of taking their palette. (2) A carrier can pass every geometry probe (emergence 0→1, centre crossing the cavity plane) and still be invisible in every render: Sloane's tongue lozenge moves correctly but the template face's mouth is a flat lip-coloured trapezoid with no oral aperture, so the lozenge is occluded from all frontal views (forced-max diagnostic pixel-identical to carrier-off). "The sculpt admits a carrier" splits into admits-the-geometry vs admits-the-visibility — a verdict pack must test visibility with a carriers-off pixel pair at the judged frame, not infer it from the probe.

**Evidence.** Sloane S-2 carrier rung, 2026-11-30: `~/workspace/sloane-s2-carrier-20261130/RECORD.md` §4–§5 (normal censuses, winding cure with rule-13 strikes on the two superseded grafts, tongue forced-max diagnostic); primo lane `~/.local/share/pax/sloane-s2-carrier-20261130/` (build_carriers.py, probe_carriers.py, diag_tongue.py).

**Applies to.** Every patch-carrier graft (L-35 family) on any rig, and any Rule-10 expression verdict that rests on a probe alone.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Sloane S-2 carrier rung, 2026-11-30 (self-reported; the rung's admission is the Owner's pending eye act).

---

Provenance: rig-lessons ledger entry L-131 at ledger line 3897 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
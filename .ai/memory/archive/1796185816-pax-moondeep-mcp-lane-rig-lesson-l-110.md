---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-110 (ledger line 3645) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-110
Ledger line: 3645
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

### L-110 — Check the material node tree before painting vertex colours: in this lineage, materials carry the render and Col is inert (2026-11-30)

**Lesson.** The Lana Body materials are bare Principled BSDFs with flat base colours — no attribute or vertex-colour node anywhere — so the mesh's `Col` corner attribute, however carefully painted, changes nothing in any estate render (it still exports to GLB as COLOR_0 for downstream consumers). A mouth line painted into Col produced zero visible change across two render iterations; the same line as a material band (groove-adjacent triangles reassigned to a dedicated LipShadow material, over a real geometric groove) read immediately. Rule: before any colour-space sculpt, read the target materials' node trees and name the channel that actually reaches the render; if the answer is "material base colour", the sculpt instrument is material assignment + geometry, and vertex-colour work is recorded as export-only garnish, never as the fix.

**Evidence.** `~/workspace/lana-retopo-20261130/RECORD.md` §Method stage C + `diag_col.py` node-tree dump (Lip/Skin: Principled + Output only) in the lane's primo work dir; A/B renders in the lane's primo evidence (`stills_sculpt/sc2` vs `stills_strip/st1`).

**Applies to.** Any colour/detail work on rigs of this lineage, all girls; the check is one node-tree dump and costs a minute.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana re-topology lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-110 at ledger line 3645 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
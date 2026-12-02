---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-03 (ledger line 2759) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-03
Ledger line: 2759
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

**2026-11-28 — Subdivision vs appliqué geometry: uncreased Catmull-Clark melts authored motifs into ovals; full-strength creases on the motif-material edges hold them.** On Wrenna's dressed rig, shade-smooth + Subsurf L1 (live modifier after Armature, cage untouched) smoothed every body/dress surface cleanly but destroyed the outfit's flat appliqué: hem diamonds lost both points (read as red ovals), the cuff zigzag collapsed to a band with dots, the belt buckle rounded into a blob. The cure was not excluding the motif meshes — it was setting `crease_edge = 1.0` on every edge of the motif-material faces (TrimR diamonds/zigzag, Buckle plate, Belt strap) before subdividing: diamonds, zigzag teeth and the buckle plate all held at judging size while the fields between stayed smooth. Two corollaries: (1) judge a smoothing pass on the *motif crops*, not the full frame — the melt is invisible at full-frame size and total at 3×; (2) a GLB exported with the Subsurf modifier applied silently loses ALL morph targets (Blender glTF exporter), so the live-modifier .blend is the candidate of record and a promotion-grade GLB needs a bake-subdiv-into-shape-keys pass. Proof binding survived untouched by construction and by measurement: cage frame-0 displacement reproduced the rig of record exactly (56.79 mm mean / 223.4 mm max), LIP 6/6.

**Applies to.** Any smoothing/subdivision pass over rigs carrying flat appliqué, trim, insignia or plate geometry (all MoonDeep girls' outfits, armour decals, emblem plates) — crease the motif edges first, and never treat an apply-modifiers GLB export as rig-complete without a morph-target census.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/moondeep-finished-render-20261128/smoothing/RECORD.md` + `applique_evidence_f048.png` (orig/v1/v2 crops) + `gates/` (bind_check, zone, census JSONs).

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-03 at ledger line 2759 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
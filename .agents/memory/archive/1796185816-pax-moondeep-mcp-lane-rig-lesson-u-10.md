---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-10 (ledger line 2848) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-10
Ledger line: 2848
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

**2026-11-29 — A Blender glTF round trip inflates morph censuses; a no-edit round-trip control is required before any census delta is attributed to an edit.** Exporting Lana's admitted rig through Blender 5.3 with zero edits changed moved-vertex counts on 15+ morphs (Fac_Eye_MidUp/Down 792→985, Fac_Ebr_* 64→84, Fac_Tear_Sheen 64→96, Hair_Swing_* 2256→2945, Bust_* 852→1188): Blender's exporter re-encodes morph targets densely through the evaluated path, lifting sub-epsilon delta entries at multi-bone vertices over the census threshold, and splits vertices at UV/normal seams (Body 15355→16680 exported verts). Basis positions survive to ≤2e-7 m. In the proportion-dial build, every candidate count increase except one (+8 split verts on Bust_*, the intended propagation) was round-trip artefact, isolated only because the control existed. Rule: any census comparison between an authored GLB and a Blender-exported GLB runs a zero-edit export of the source in the same session and diffs against THAT baseline, never against the authored file. Corollary found the same session: Blender's glTF importer generates a unit "Icosphere" object that is absent from the GLB binary (no node, no string) — instruments that sum over all mesh objects (the crate bend battery's area) silently include it; it is pose-invariant so it cancels in deltas, but absolute area figures carry it. Exclude by name in renders; delete before export.

**Applies to.** Every estate rig lane that censuses morphs across a Blender boundary (meshfit gates, facestate censuses, factory intake), and any area-summing Blender instrument.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/lana-proportion-dials-20261129/BUILD-LOG.md` (round-trip control + census artefact isolation); `census-roundtrip.json` and `lana_roundtrip_control.glb` in the same tree.

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-10 at ledger line 2848 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
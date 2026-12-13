---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-155 (ledger line 4213) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-155
Ledger line: 4213
Classification: SFW transferable mechanism, RECLASSIFIED from the
ledger's recorded nsfw label by Owner ruling (tap, 2026-12-02
06:38 PT) on W11 dossier evidence (EXTRACTABLE at the gate).
Origin lane: ntranch/moondeep-rig-programme
Content label: sfw
Migration: GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping
M-5 follow-on via W11 dossiers; gated path memory_propose -> memory_promote.
Note: the text below is the W11 dossier's proposed extract,
reproduced verbatim. The original ledger entry remains of record
in the ledger under its recorded label; this extract is what the
Owner's ruling reclassifies. This header is migration provenance only.
Corrections and addenda travel with their entries (Rule 13).
---

Three rig-measurement traps. (1) Measure shape keys against the
Basis key block, never raw mesh positions: a measured pin's raw
vertex positions diverged from its Basis shape-key data on 26,576
verts (max 38.1 mm), so deltas computed against raw positions
report a phantom whole-body 38 mm offset on EVERY key — the rig is
fine (it evaluates from the Basis key); the instrument was wrong.
(2) Land GLB-native rigs by binary append, not re-export: a Blender
GLB re-export of a GLB-native rig splits seam verts (measured
13,915 → 14,541 rows) and breaks pin vertex indexing; the cure is
direct binary append of the new morph accessors to the pin GLB —
every pre-existing byte preserved, identity by construction (vertex
order first proven identical per-index, ≤ 4.4e-7 m). (3) GLB parsing
for gates: exporters split meshes into per-material primitives
(aggregate ALL primitives or the census silently reads a fraction
of the body), sparse accessors use uint8 indices too, and
position-keyed comparisons need canonicalised keys (float −0.0 vs
+0.0 differ as bytes; NaN-position verts — one measured rig carries
551, all faceless orphans — are dropped by exporters and must be
excluded NaN-aware, not chased as mismatches).

---

Provenance: rig-lessons ledger entry L-155 at ledger line 4213 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
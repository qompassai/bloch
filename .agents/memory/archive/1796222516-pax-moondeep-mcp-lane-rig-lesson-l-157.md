---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-157 (ledger line 4233) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-157
Ledger line: 4233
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

Two silent weight-transfer failure modes. (1) Blender's Data
Transfer operator reports success while writing NOTHING when the
target mesh lacks pre-created vertex groups (measured 0/10,243
verts weighted; pre-creating the 54 groups first gave
10,243/10,243). Any transfer script must create the groups
explicitly and verify coverage by count, never by the operator's
return. (2) Nearest-surface correspondence is only valid where the
two bodies' rest poses coincide: where the source's rest hands lie
against its thighs, a target's hand/forearm verts mapped onto the
source's thigh surface and took leg/hip weights (hand+finger mass
exactly 0.0 on the target while coverage read "0 zero-weight
verts" — full but wrong). The tell is per-joint weight-mass
comparison against the source (measured hand mass 349.7 source vs
0.0 target). The cure is region-scoped deterministic
segment-proximity weights (inverse-square over the fitted chain,
capsule region, smooth blend band at the boundary), plus
re-transfer of any garment that inherited the broken region.
Applies to every weight-transfer pass and any coverage gate that
counts weighted verts without comparing per-joint mass.

---

Provenance: rig-lessons ledger entry L-157 at ledger line 4233 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
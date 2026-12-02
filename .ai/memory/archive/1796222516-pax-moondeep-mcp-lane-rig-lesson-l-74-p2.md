---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-74-post2 (ledger line 2531) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-74-post2
Ledger line: 2531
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

Duplicating an armature + skinned mesh in Blender leaves the
duplicate mesh's Armature modifier pointing at the ORIGINAL
armature object: the second body deforms by the first skeleton's
pose, and posing its own armature moves its evaluated vertices by
0.000 mm (measured; a +30° spine pose on the duplicate).
Retargeting the modifier to the duplicate armature restores
deformation (356.6 mm max displacement under the same pose).
Compounding mechanism: binders that resolve armatures by
first-match or by name pose the first armature with both actors'
channels when two rigs carry identical object and bone names
(measured 54/54 identical). Vertex groups are NOT implicated: they
travel per-mesh and deform correctly once the modifier target is
right. Proven route for multi-actor binds: independent GLB imports
per actor + per-actor explicit armature references in the binder
(partner channels under a namespaced prefix); the
duplicate-in-scene route is retired, not fixed.

---

Provenance: rig-lessons ledger entry L-74-post2 at ledger line 2531 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
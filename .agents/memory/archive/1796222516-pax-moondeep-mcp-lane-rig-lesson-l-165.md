---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-165 (ledger line 4323) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-165
Ledger line: 4323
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

A placement-switch frame constant living in two places half-applies
silently. A staged scene switched segment placements at a clip
frame; moving the switch meant editing the threshold inside the
placement function — but the rotation-keyframe sampler carried its
own hardcoded copy of the same frame number, so after the edit the
armatures' locations stepped to the new placement while their
rotations stayed on the old one. Nothing errored: the downstream
search ran and returned a self-consistent result against a target
derived from the half-applied staging. The tell was the target
itself: its height coordinate was impossible for the placement it
claimed (a reclining figure's waist target at standing height).
Cure: single definition for the constant; after the fix the target
re-derived identical to the pre-change search's target — the
cross-check that proved the staging was whole again. Rule: any
switch/threshold constant that more than one code path samples gets
ONE definition, and after any staging change the derived measures
(targets, contact points) are re-derived and checked against the
scene's own geometry before results are believed.

---

Provenance: rig-lessons ledger entry L-165 at ledger line 4323 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
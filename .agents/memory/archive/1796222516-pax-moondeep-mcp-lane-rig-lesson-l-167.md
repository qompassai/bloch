---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-167 (ledger line 4343) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-167
Ledger line: 4343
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

PIL affine warps: `solve(D, S)` returns the transpose of the
dst→src map, and a translation-only probe cannot catch it.
Per-triangle texture warping with `Image.transform(..., AFFINE,
...)`: with D the destination point-rows and S the source
point-rows, the coefficient matrix PIL needs is `solve(D, S).T`,
not `solve(D, S)`. The untransposed form still passes a
pure-translation unit probe (the matrix is symmetric there) and
then samples empty space for every rotated/sheared triangle — the
failure reads as "most attachments missing" while geometry, draw
order, and UVs all verify. Probe any affine-warp helper with a
rotated triangle, never only a translation.

---

Provenance: rig-lessons ledger entry L-167 at ledger line 4343 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
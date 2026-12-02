---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-160 (ledger line 4273) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-160
Ledger line: 4273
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

The glTF exporter hides unskinned vertices behind a `neutral_bone`:
a GLB zero-weight count alone never carries the export-census
verdict. Planting 50 zero-weight vertices in a produced blend and
exporting showed the mechanism: Blender's glTF exporter binds
unskinned vertices to an added joint named `neutral_bone` (skin
grows 162 → 163 joints) with real weight, so a GLB-side WEIGHTS_0
sum reads 0 zero-weight vertices on an artefact that is
planted-bad. The census trips on the pair of signals — blend-side
zero count (50/50 detected) and GLB joint-count mismatch vs the
blend (163 ≠ 162) — never on the GLB weight sums alone. (The
produced artefact itself reads clean on every signal: 0 zero-weight
both sides, 162 = 162 joints, target counts equal.)

---

Provenance: rig-lessons ledger entry L-160 at ledger line 4273 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
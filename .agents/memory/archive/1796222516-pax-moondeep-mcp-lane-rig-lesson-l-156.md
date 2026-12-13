---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-156 (ledger line 4223) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-156
Ledger line: 4223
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

Hand adjustments to hash-bound fitting inputs belong in the record
as commands. Where fitting inputs are plain documents and hand
fitting lives in a GUI outside the record, provenance forks
silently. The cure wraps the UNCHANGED documents in an envelope
whose adjustment log is a command stack (named data commands,
captured prior state, per-step result hashes). Two traps, both
measured by planted controls: (1) a prior-state payload carrying
only the replaced VALUE cannot restore a document byte-for-byte —
vectors are ordered, so undo must capture the vector INDEX
alongside the value, or an honest record's hash chain diverges
after an undo even though every value is right; (2) a single
top-level self-hash does not convict a rewritten log — editing an
entry and re-sealing the top hash passes a naive verify; what
convicts it is replaying the chain from the genesis state
(reconstructed by inverting the log) and recomputing every step
hash. Equivalence rule: provenance lives in the envelope, never in
the consumed documents — a hand adjustment that lands exactly on
the code value exports documents byte-identical to the code path's
own files (gate-proven).

---

Provenance: rig-lessons ledger entry L-156 at ledger line 4223 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
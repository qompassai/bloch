---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-169 (ledger line 4363) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-169
Ledger line: 4363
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

Measure transition duration as last-exit → first-arrival span;
10–90% crossings are corrupted by plateau events and in-ramp
overshoot. The first form of a transition gate (10%/90% crossing
width between beat plateaus) failed correct clips twice over: an
event sitting on the settle plateau (a blink) crosses the *next*
segment's levels and reports a 0.3f "transition", and an emphasis
overshoot inside a 32f ramp pulls the 90% crossing early (19.95f
reported). The robust measure is span: the last exit from the start
plateau (1%-of-delta tolerance) to the first arrival at the end
plateau. Under it, authored ramps measure 31.4/15.7/23.6f against
their 32/16/24f authoring, and a 12f baseline still fails every
band — the control separation survives the instrument fix. Applies
to any gate that measures performed transition durations from
sampled channels.

---

Provenance: rig-lessons ledger entry L-169 at ledger line 4363 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
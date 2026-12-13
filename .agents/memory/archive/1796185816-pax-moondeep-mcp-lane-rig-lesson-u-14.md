---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-14 (ledger line 2896) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-14
Ledger line: 2896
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

**2026-11-29 — A census that drives shape keys must exclude every dial key and save/restore driven values.** The first tier-1 gate run drove all non-tier-1 keys — including tranche 1's Bust/Hip_Proportion — to 1.0 and back to 0.0 during the evaluated census; at the all-1 state that silently reset the tranche-1 dials to 0, and the all-1 renders then showed a state that was never requested (hip width read back at its dial-0 value, 0.2788 instead of 0.3928, which is how the bug was caught). Fix, now standard: census name lists exclude ALL dial keys (the dials are held at the state's baseline and verified by their own reads), and every driven key's prior value is saved and restored, never assumed 0. Any gate script that mutates the state it later renders must treat state-restoration as part of the measurement.

**Applies to.** Every evaluated-census / gate script over dial rigs (and any Blender gate that drives keys before rendering).

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/lana-proportion-dials-20261129/tier1/BUILD-LOG-TIER1.md` (gate history in measurements-tier1.json narrative + this lesson); `tier1/scripts/gate_dials_tier1.py` (fixed form).

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-14 at ledger line 2896 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
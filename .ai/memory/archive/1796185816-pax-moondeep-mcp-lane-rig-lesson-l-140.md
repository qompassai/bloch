---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-140 (ledger line 4005) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-140
Ledger line: 4005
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

### L-140 — Transposition measurement findings: distal ASF convention, Prima cloth scale noise, proportion–skate tradeoff (2026-12-01)

**Lesson.** Three findings from the Mocap Transposition Programme's accuracy battery (record: `~/workspace/mocap-transposition-20261130/RECORD.md`, Phase C), each rig-relevant:

1. **Acclaim/ASF joint positions are DISTAL** — the joint named by a bone sits at that bone's far end (lfemur's position is the knee, lfoot's the toe). Any leg-length or proportion figure derived from an ASF/AMC source must use the lhipjoint→ltibia pair for hip→ankle (0.8399 m on CMU subject 02); the lfemur→lfoot pair reads knee→toe (0.4601 m) and silently inflates a retarget root scale ×1.83. The estate's generated ASF mapping carried the wrong pair; corrected in lumen-ingest asfamc.rs (2026-12-01). The same trap waits in any oracle/BVH conversion of an ASF skeleton: the estate's BVH fixture inherited the distal convention in BVH clothing — proportion pairs follow the profile's construction, not the file format's label.
2. **Prima's GLB carries decomposition-noise rest scales on 24 cloth nodes** (worst deviation 2.6e-5 from unit, Cloth_Skirt chain). Harmless to rendering, but the retarget core refuses non-unit rest scale by name (LMN-ING-RIG-SCALE) — rig documents derived from inverse bind matrices should snap near-unit scales (≤1e-4) to exactly 1.0 at extraction; Prima's document was snapped and re-verified (FK worst error 0.0162 mm vs the 1 mm gate). Per-girl fact: only Prima's document carried scale fields; the other twelve extracted rig documents carried none.
3. **Proportion differences surface as either pose error or skate — pick consciously.** World-delta rotation transfer (the core's mode) preserves contacts (added skate ≤ 0 mm vs re-expression across the battery) at the cost of limb-direction error on differently-framed rigs (legs ~33°, arms ~57° mean vs CMU source directions). A direction-faithful transfer prototype removed the direction error (legs 0.9°, foot reach 0.46 m → 0.03 m) but exposed 149 mm mean contact-interval skate on the left foot, because Prima's femur:tibia proportions differ from the source subject's: direction matching preserves directions, not foot paths. A contact-locking (IK) stage is the priced cure; per-girl femur:tibia ratios from the Phase A rig documents are its input. Per-girl fact: Lana's skeleton is node-for-node identical to Solenne's, so proportion findings transfer between those two rigs by identity, not by analogy.

**Evidence.** Mocap Transposition Programme, 2026-11-30/12-01: RECORD.md Phase C (battery tables, planted controls, direction-prototype numbers); primo `~/.local/share/pax/mocap-transposition-20261130/phasec/work/` (results-asf.json, results-part2.json, post-analysis.json).

**Applies to.** Every future mocap/transposition lane, any ASF/AMC or converted-corpus intake, and any rig-iteration tranche whose proportions change (a figure cure that alters segment lengths re-prices that girl's transposition skate).

origin_lane: qompassai · content_label: sfw

**Status.** Recorded — measured on the transposition battery, 2026-12-01.

---

Provenance: rig-lessons ledger entry L-140 at ledger line 4005 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
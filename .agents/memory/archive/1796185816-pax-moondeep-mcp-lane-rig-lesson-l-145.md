---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-145 (ledger line 4083) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-145
Ledger line: 4083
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

### L-145 — Drop lists govern target driving, never source kinematics; the "twist degradation" of L-144 finding 4 was a frozen source FK (2026-12-01)

**Lesson.** Four findings from the retarget remainders lane (W2 bound replacement + W1 cure; record: `~/workspace/mocap-transposition-20261130/RECORD.md`, "Retarget remainders" section; landed lumen main `8dd12dfb`):

1. **Freezing a drop-listed joint in the SOURCE FK deletes its motion from every descendant's world transform — and the error masquerades as a downstream solve defect.** lumen-ingest's source sampler read a joint's channel only when the joint was mapped; the ASF mappings drop-list the articulated `upperback`/`lowerneck`, so their locals froze at rest. The result presented exactly like L-144 finding 4's "twist degradation": arm error growing with amplitude (walk 7–8.6°, dance 22.7–24.4°), legs clean. It was neither twist nor solve: the core's humerus segment direction sat 7.317° off the oracle's (the clip's measured segment error to two decimals) because the source skeleton being measured never moved its upper back. The drop list's own reasons stated the correct semantics ("folds the back into spine/chest"; a sibling entry: "its rest offset still contributes to source forward kinematics") — a drop is a statement about which TARGET joints are driven, never about the source's own kinematics. Cure: the source FK samples every channel; drops govern driving + the loss census only. Under the cure, trajectory against the independent oracle reads 0.0 mm mean / 0.0 p95 on all 14 ASF cells and arm segment error 0.0°. **L-144 finding 4's mechanism is superseded by this entry** (its numbers stand as measured; its attribution and priced cure do not).
2. **A path-dependent measure (parallel transport) is a divergence amplifier — use it as a forensic instrument.** The commissioned PT twist reference changed no arm number, but core-vs-instrument phi series under PT localized the defect exactly: legs/spine Δ = 0.00° (sd 0.00, 1,123 frames) while the upper body diverged 15–55°, and the segment-direction comparison under a fitted basis (det +1.0) pinned the first divergent segment. When two implementations of one algorithm disagree, compare their intermediate series per joint, not their outputs: the boundary between exact agreement and divergence is the defect's address. (Corollary: delta-mode locals are ancestor-invariant — an ancestor's rotation cancels between parent and child world deltas — so a frozen ancestor shows in delta mode only at boundary channels; direction mode, which reads FK positions, takes the full error. Know which mode your gate exercises before pricing a defect's blast radius.)
3. **A proportion-scaled bound needs a self-re-expression calibration check, and the floor can grow superlinearly.** The Owner-ruled hand bound (150 mm × chain ratio, Prima the calibration character) was checked per character against her own re-expression floor: Prima adopts (+8.8 mm margin); Lana/Sloane/Maren/Wrenna stop — their floors exceed their scaled bounds by 55–57 mm because the floor ratio (1.66) outgrows the chain ratio (1.195). Rule: any scaled bound ships with the calibration check as a standing gate; where the floor exceeds the bound, stop that adoption and report — never silently widen, and never gate a character on a bound she cannot pass against herself.
4. **Two-segment chord error is conserved under placement.** Measured on {upper, fore, chord} directions, the proportion error of a bent two-segment chain only redistributes: segment-exact placement reads chord 18.10° / segments 0.00°; the elbow-pole (chord-aimed) placement reads chord 0.00° / segments 18.10° (exact simulation on the gated expectation). `arms_max` is invariant at the chord angle. Before commissioning a solve to close a chord-inclusive gate, run the conservation check in the measuring instrument's own space — a solve that cannot move the max should not be ported into the core on spec.

**Evidence.** Remainders battery 2026-12-01: PT-only run (arm error unchanged, dance trajectory degraded 36.0–71.0 mm — the divergence that exposed the freeze) and FK-cure+PT run (trajectory 0.0/0.0 all cells, segments 0.0°, chord-only remainders: walk 6.9–8.6°, run 11.1–13.3°, dance 16.2–18.1°), planted controls tripped both runs, workspace gates 797/0 (+3 remainders tests over the 794 baseline); primo `~/.local/share/pax/mocap-transposition-20261130/phasec/work-rem/` (results JSONs incl. the PT-only snapshot, instruments `expect_dir_pt.py`, `run_battery_rem.py`).

**Applies to.** Every ingest/retarget lane with a mapping drop list (all source conventions), every core-vs-oracle battery, every proportion-scaled error bound, and every two-bone chain gated on segment+chord directions.

origin_lane: qompassai · content_label: sfw

**Status.** Recorded — measured on the remainders battery, 2026-12-01. Finding 1 supersedes L-144 finding 4's attribution (rule 13 cross-reference; L-144's text stands as written).

---

---

Provenance: rig-lessons ledger entry L-145 at ledger line 4083 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
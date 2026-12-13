---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-144 (ledger line 4065) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-144
Ledger line: 4065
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

### L-144 — Direction transfer cures delta retarget reach; its failures are twist-at-amplitude and chord geometry, and its instruments have their own traps (2026-12-01)

**Lesson.** Five findings from the mocap retarget cure (lumen-ingest direction mode + IK contact lock; record: `~/workspace/mocap-transposition-20261130/RECORD.md`, Phase C cure section; landed lumen main `da64df64`):

1. **World-delta transfer is the wrong default between mismatched bone-frame conventions; segment-direction transfer is the cure for limbs.** Solving each joint's world rotation so its segment takes the source segment's direction (alignment ∘ delta-twist about the current segment axis) took leg direction error from ~33° to ≤3.6° on every measured cell and foot reach from 427–663 mm to 25–50 mm (walk/run/jump), on all five characters. The mode needs the profile's segment convention stamped (distal: segment ends at the joint — ASF/AMC; proximal: starts at the joint — BVH/Mixamo-style); refuse unstamped profiles by name rather than guessing.
2. **Direction matching preserves directions, not foot paths — the skate it introduces is concentrated, and a foot pin removes it.** The prototype's 149 mm skate was ONE mid-swing window (frames 86–93) where the direction ankle dips low+slow while translating. Pinning the ankle to its window-open position during contact intervals (two-bone IK, pole = unpinned knee, ankle rotation preserved) read 0.0 mm skate on walk — but only with single-sample half-weight ramps: a two-sample ramp leaked one frame of drift into the measuring window (56.6 mm). Contact intervals must be detected on the TRANSFERRED tracks (source foot points roll heel-to-toe and satisfy contact constants only sparsely), unioning the stance-of-record mode's windows with the shipped mode's.
3. **A chord-expectation reach metric prices limb bend as error, and the price scales with chain length.** Expected effector = chain root + chord direction × FULL chain length, so a correctly-directed bent limb reads length−chord. Proven intrinsic by measuring the re-expression against itself (Lana walk hands 218.6/234.4 mm; the shipped clip read 215/244). A reach bound calibrated on one character's proportions (Prima's 0.449 m arms → 150 mm) does not transfer to longer-armed rigs (0.537 m). Direction-error metrics (degrees) are the proportion-fair gate; reach bounds must be proportion-scaled or per-character.
4. **The single-reference twist decomposition degrades with arm amplitude.** Legs ≤3.6° everywhere; arms 7–8.6° at walk, 12.6–14.8° run, 22.7–24.4° dance. The rest-direction twist reference, rotated by the joint delta and re-projected, can swing through the segment axis at large rotations. The priced cure is a parallel-transport reference or an elbow-pole two-bone arm solve — not a tolerance loosening.
5. **Instrument traps, both directions.** (a) A clip freeze hash that covers the profile-document hash re-freezes every clip when a profile field is stamped — channel equality, not freeze equality, is the durable no-regression gate. (b) An oracle that roots top-level bones at a virtual root silently delta-transfers the spine in the EXPECTATION while the core direction-solves it — a 35–58 mm phantom upper-body divergence with legs at exactly 0.0 mm. When core and re-expression disagree on one chain only, suspect the instrument's hierarchy before the core.

**Evidence.** Cure battery 2026-12-01: 14 ASF/AMC cells + BVH + 2 mocap, planted controls tripped (mis-scaled 160.0 mm, elbow↔knee swap 34.0 mm vs the 20 mm bound), workspace gates 794/0; primo `~/.local/share/pax/mocap-transposition-20261130/phasec/work-cure/` (results JSONs, instruments `expect_dir_lock.py`, `run_battery_cure.py`).

**Applies to.** Every retarget/transfer lane (any source convention onto any rig family), every chord-style reach gate, and every core-vs-re-expression battery in the estate.

origin_lane: qompassai · content_label: sfw

**Status.** Recorded — measured on the cure battery, 2026-12-01.

---

Provenance: rig-lessons ledger entry L-144 at ledger line 4065 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
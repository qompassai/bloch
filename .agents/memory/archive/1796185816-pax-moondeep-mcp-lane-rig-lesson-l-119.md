---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-119 (ledger line 3753) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-119
Ledger line: 3753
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

### L-119 — An upper-arm angle check cannot discriminate Arm vs clavicle shoulder mappings (2026-11-30)

**Lesson.** When a clip's shoulder channel has two candidate target bones (the arm bone vs the clavicle), measuring the UPPER-ARM direction change does not decide it: the clavicle drags its child chain, so both mappings rotate the upper arm by the authored magnitude (Sloane probe: 52.0° vs 51.99° for an authored −52°). The discriminating evidence is downstream: (1) the HAND's displacement direction (mapping A moved Sloane's hand +0.129/−0.244/+0.099 — forward toward her front; the clavicle mapping moved it −0.398/+0.153/+0.144 — backward behind her, wrong for every staged arm use in the set), and (2) forearm composition (the elbow's authored +38° stayed a clean flexion under A; under the clavicle it composed onto a re-axed joint and the forearm direction rotated 56.92°). Rule: a mapping probe must assert on the END EFFECTOR's displacement direction and the child joint's composition, never on the mapped bone's own angle alone.

**Evidence.** Sloane gating tranche, `~/workspace/sloane-gating-tranche-20261130/RECORD.md` §2 (probe scripts `probe_sloane.py` / `probe_gaze2.py` on primo `~/.local/share/pax/sloane-gating-20261130/work/`; official Blender, cured rig).

**Applies to.** Any interpretive joint-name mapping in a clip bind (shoulder/clavicle is the fleet's recurring case; the same trap shape applies to spine/chest segment choices).

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Sloane gating tranche, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-119 at ledger line 3753 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
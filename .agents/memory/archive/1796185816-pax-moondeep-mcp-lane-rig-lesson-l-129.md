---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-129 (ledger line 3873) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-129
Ledger line: 3873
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

### L-129 — Flexion planes degenerate on axis-aligned and exactly-straight skeletons (2026-11-30)

**Lesson.** The axis-corrected battery (L-102) derives the flexion axis from the joint chain's own segment plane. On synthetic/data skeletons that plane can be degenerate or unanatomical, in three named ways: (1) an exactly straight chain (rest included 180.0°) has no segment plane — the cross product is zero and a normalized noise vector becomes the axis (here f32 rounding landed on the vertical; a different artefact could land anywhere). Give the instrument a deliberate fallback axis for the degenerate case (for a straight lateral arm: the vertical, door-swing plane) with the closure probe still choosing the sign. (2) `seg × forward` degenerates to the vertical when the segment is lateral: a shoulder "overhead" application about that axis is a yaw — and a direction-delta read still reports the full applied angle (165.0°), so the gate passes while nothing was raised. The overhead application must rotate about the forward axis itself (frontal raise plane), sign-probed by upward hand travel. (3) When every rest offset sits in one coordinate plane (all z = 0), the chain's segment plane IS that plane: the knee folds frontally, not sagittally. That is the convention's honest output on such a rig — name the plane in the verdict pack rather than letting a front-view frame imply a sagittal fold that never happened.

**Evidence.** C-03 GLB-pack lane, 2026-11-30: `C-03-GLB-PACK-RECORD.md` §3 (incident 3 + plane note); battery adaptation `measure_battery_refrig.py` on primo (`~/.local/share/pax/c03-glb-pack-20261130/`); post-cure gate reads unchanged (elbow 110.0, shoulder 165.0) with frames showing the named poses.

**Applies to.** Any battery run against a generated, synthetic, or data-rig skeleton (ingest reference rigs, template rigs before art pass), and any adaptation that derives application axes from cross products.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the C-03 GLB-pack lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-129 at ledger line 3873 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
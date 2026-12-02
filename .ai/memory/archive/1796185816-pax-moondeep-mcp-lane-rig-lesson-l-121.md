---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-121 (ledger line 3777) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-121
Ledger line: 3777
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

### L-121 — Pose-bone `matrix.translation` is armature space; partner/staging measures need `matrix_world` (2026-11-30)

**Lesson.** `pose.bones[x].matrix.translation` ignores the armature OBJECT's transform. For a staged partner armature placed by an object offset, armature-space readouts misreport world placement in both directions: Sloane's XIII partner read hips z 0.928 ("floating at standing height") when its world height was already 0.648, and a correction computed from the armature-space number then over-shifted the origin. Rule: any measure of a bone on a non-origin armature is `(armature.matrix_world @ pb.matrix.translation)`; state which space every staging number in a bind report is in.

**Evidence.** Sloane gating tranche RECORD.md §4 (XIII partner staging corrections (a)).

**Applies to.** All multi-armature bench binds and staging measures.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Sloane gating tranche, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-121 at ledger line 3777 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
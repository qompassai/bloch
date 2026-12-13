---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-141 (ledger line 4021) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-141
Ledger line: 4021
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

### L-141 — Photographic pose estimation on multi-body and reclining figures: measured failure shapes (2026-11-30)

**Lesson.** Three findings from the Scene Transposition Test's Phase 1 estimator probes (record: `~/workspace/mocap-transposition-test-20261130/RECORD.md` §7.5), each measured on the estate pipeline (`tools/mocap`, MediaPipe PoseLandmarker Heavy, single-subject) against an Owner-uploaded stylized-3D three-body scene (854×480, 60 fps, 30 s):

1. **A full-frame single-subject run on a multi-body scene does not fail — it merges.** A pose was returned in 895/900 frames, but the tracked landmarks sat BETWEEN the two girl bodies (nose at image (0.490, 0.367) vs the two heads at ≈ (0.28, 0.23) and ≈ (0.73, 0.45)), with ankles/heels/feet visible < 5% of frames. Any consumer that checks only "was a pose found" will ship a merged skeleton. The identity probe — tracked-landmark mean positions vs each body's actual position — is the minimum verification for any multi-body source.
2. **Per-role crops isolate the standing body cleanly and do not save the reclining one.** The standing role's crop returned her track (head/shoulders/hips 99%+ visibility, wrists 77–98%, 66 channels). The reclining role's crop returned a pose in 80.8% of frames whose body axis was misread ("nose" on her torso). Rotating the crop 90° either way returned the SAME misread skeleton (positions within ~0.01 between rotations) at LOWER detection (59% / 41%) with face/finger channels gone — the CW rotation serving as the control that proves the failure is the estimator's person model on reclining figures, not image orientation. Do not spend iterations rotating inputs for a reclining subject on this estimator; the route is hand-authored observed motion for that role, labelled as such.
3. **Occlusion losses are source properties and read directly off visibility rates.** The standing role's ankles were visible 3.6% / 3.3% even in her clean crop (dark lower frame, bed edge) — a finishing work order, not an estimator defect. Per-landmark visibility tables belong in every extraction record so the finishing scope is priced from evidence.

**Evidence.** Scene Transposition Test, 2026-11-30: RECORD.md §7.5a–c; primo `~/.local/share/pax/mocap-transposition-test-20261130/analysis/` (run-full, run-cropA, run-cropB, run-cropBccw, run-cropBcw — clips, loss reports, stage arrays).

**Applies to.** Every future observed-motion extraction from multi-body or non-upright sources; any lane tempted to treat estimator detection rate as track validity.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — measured on the transposition test's Phase 1 probes, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-141 at ledger line 4021 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-128 (ledger line 3861) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-128
Ledger line: 3861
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

### L-128 — Battery bookkeeping: probe resets wipe sibling applications, and renders re-pose from the clip action (2026-11-30)

**Lesson.** Two bookkeeping traps in bend-battery adaptations, both producing confident wrong artefacts while the gate numbers look plausible. (1) A sign-probe loop that calls `reset_pose()` between probes wipes any sibling bone application already in place: a two-bone spine application (15° + 15°) read headframe 15.0° for an applied 30° and gated FAIL on a healthy rig. Rule: in any multi-bone application, probe every sign first, then apply all — never interleave probe and apply across bones. (2) On an animated GLB, Blender's render evaluates the imported clip action over pose-bone script state, so battery pose frames show the clip's frame pose (or rest), not the applied battery pose — while the measures, taken through `view_layer.update()` in the same session, read the script poses exactly. Pose frames from an animated artefact are only honest after the action is stripped for the render section; measures need no such cure, and the proof is a no-action control GLB reading identically.

**Evidence.** C-03 GLB-pack lane, 2026-11-30: `C-03-GLB-PACK-RECORD.md` §3 (incidents 1–2; first-run spine FAIL recorded and struck as an instrument artifact; post-cure measures byte-identical, control GLB identical on every read).

**Applies to.** Every A10.1 battery adaptation and any lane rendering battery poses from an animated export.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the C-03 GLB-pack lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-128 at ledger line 3861 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
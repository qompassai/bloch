---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-146 (ledger line 4102) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-146
Ledger line: 4102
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

## L-146 — Estimator blindness on template bodies; cadence instruments fold; arm mirrors lie (Solenne × Sable scene lane, 2026-11-30)

1. **The estate pose estimator cannot see the untextured template-body rigs.** Run over the replica render, landmark visibility ≥ 0.5 held for 0.3% of frames (vs 60.6% on a textured source's front role). Replica-side per-joint px residuals via the estimator are therefore NOT RUN-able on construction-class bodies — plan FK read-back + in-scene 3D measures instead, and do not report an estimator residual you could not measure.
2. **A mean-|frame-diff| autocorrelation cadence instrument reads T/2 for sinusoidal content.** Two planted synthetic controls of known period T = 1.25 s (oscillating square; brightness pulse) both read 0.633 s — the |diff| folds any sinusoid. Calibrate the fold with a known-period control before citing any cadence from this instrument; the full-cycle claim is read × 2.
3. **Arm-mirror intuition failed twice on the same rig family.** The left arm's (z, forearm-x) response was opposite to the mirrored right-arm guess in two successive hand-tunes (0.239 m → 0.304 m from the waist target). Cure: FK grid-search inside Blender against the posed target point (found 0.112 m in one pass). Never hand-tune the second side of a two-body contact pose; search it.

**Evidence.** `~/workspace/solenne-sable-scene-20261130/RECORD.md` (cadence controls + read-back 0.0°, contact/ear measures); primo `~/.local/share/pax/solenne-sable-scene-20261130/` (analysis runs, control clips, arm_search.py).

origin_lane: ntranch · content_label: sfw (mechanism extract; the scene's worked example stays in-lane)

**Status.** Recorded 2026-11-30.

---

---

Provenance: rig-lessons ledger entry L-146 at ledger line 4102 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
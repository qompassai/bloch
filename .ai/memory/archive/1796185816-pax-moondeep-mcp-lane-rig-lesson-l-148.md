---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-148 (ledger line 4134) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-148
Ledger line: 4134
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

## L-148 — When the retarget is exact, a reach gate compares floors, not errors (floor-aware bound lane, 2026-12-01)

1. **A reach reading can be identical to the self-re-expression floor.** With trajectory at 0.0 mm (the retarget reproduces the locked expectation to measurement precision), the hand reach reading on every one of the 14 ASF cells equalled the cell's own self-re-expression floor to within 2×10⁻⁶ mm (full-precision comparison, not rounded). The reading is not "error plus floor" — it IS the floor. Any reach gate on an exact retarget therefore discriminates only by floor arithmetic: cell floor vs bound. Before treating a reach failure as a retarget defect, compare the reading against the cell's self floor; if they agree to measurement precision, the retarget contributed nothing measurable and the gate is judging the ruler.
2. **A bound calibrated on one motion class gates other classes on their floor elevation.** The floor-aware hand bound (walk floor + Prima's 8.8 mm margin, Owner ruling 2026-12-01) passes every walk cell at exactly +8.8 by construction, passes dance for the four template characters (their dance floors sit ~35 mm BELOW their walk floors), fails dance × Prima by 2.02 mm (her dance floor is 10.8 mm above her walk floor), and fails both run cells outright (run floors 231.6 / 294.8 vs walk-calibrated bounds 150.0 / 243.2). Floors are class properties, not character constants: a single-class calibration silently becomes a class filter. Calibrate per class, or gate the reading-minus-floor — and say which one the ruler does.

**Evidence.** `~/workspace/mocap-transposition-20261130/RECORD.md`, section "W2 floor-aware bound — implementation + battery (2026-12-01)": in-run floors/bounds table, per-cell margins, the full-precision reading-vs-floor comparison, and the mechanical old-vs-new diff (non-hand check diffs 0, numeric field diffs 0) against the remainders battery. Artefacts: primo `~/.local/share/pax/mocap-transposition-20261130/phasec/work-floor/results-floor-all.json`, instrument `run_battery_floor.py` (sha256 `b2cdfb7e…`).

**Applies to.** Every reach/endpoint gate in the retarget battery and any future endpoint gate over an exact (trajectory-0.0) reproduction; every bound calibrated on a single motion class.

origin_lane: qompassai (lumen) · content_label: sfw

**Status.** Recorded 2026-12-01 — measured on the floor-aware battery run over lumen main `d0b5685`'s core; controls tripped (mis-scale 158.77 mm, joint swap 29.02 mm, Prima-bound assertion 150.007 vs 150.0 target).

---

---

Provenance: rig-lessons ledger entry L-148 at ledger line 4134 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
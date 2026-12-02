---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-101 (ledger line 3450) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-101
Ledger line: 3450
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

### L-101 — The A10.1 gate reads rotation-from-rest: the anatomical convention was carrying the Fleet-A template's passes (2026-11-30)

**Lesson.** Owner ruling 2026-11-30 04:28 PT: in the A10.1 bend
battery, **rotation-from-rest is the gating measurement** (skeletal
rest-included − posed-included, against the applied angle ±2°);
the anatomical read (180° − posed included) stays in every record
as a **diagnostic only**. The two reads differ by exactly the
joint's rest bend (anatomical = from-rest + rest bend), so the old
convention's verdict on any rig was a verdict on its rest pose as
much as its articulation. Mechanically re-derived across every
recorded battery, the from-rest shortfall is systematic: the
applied local-X rotation closes the included angle by ~7.3° less
than applied at the elbow and ~11.7–12.3° less at the knee, on
every rig measured. The anatomical convention masked that
shortfall wherever the rest bend was large enough to cover it
(Fleet-A template: elbow rest bend 8.32°, knee 11.09°) and
fabricated a failure where the rest bend was small (Prima's
elbow, 5.11°). Consequences, all from the records' own numbers:
Prima (canonical base) stays 4/5 but the failing pose changes —
elbow PASS (108.76°), **knee FAIL (87.74°)**; Lana and Sloane flip
PASS → **FAIL (3/5)**; the seven MoonDeep rigs compute to the same
3/5 shape from their battery JSONs (their record's re-issue is a
named follow-on). Rule: a gate read that adds a rest-pose term
into a motion measurement will pass and fail the wrong rigs in
opposite directions; gate on the delta, report the absolute.

**Evidence.** Execution record
`~/workspace/a10-convention-20261130/RECORD.md` (definition sites,
instrument amendment + hashes, the amended tool's own verdicts on
Prima and on the Lana control re-run, the nine-rig sweep table);
re-issued records: `A10.1-PRIMA-CANONICAL.md`,
`lana-rig-20261127/RECORD.md`,
`reverse-rig-estate-20261129/runs/sloane/RUN-RECORD.md`; tool
output on primo at `~/.local/share/pax/a101-convention-20261130/`.

**Applies to.** Every A10.1 battery run and every record citing
an A10.1 verdict, on every rig; any future gate whose read mixes
a rest-state term into a motion delta.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Owner ruling executed 2026-11-30; the
instrument of record (`measure_battery.py` /
`measure_battery_prima.py`) now emits the from-rest read and
computes the verdict itself. **[Superseded in part 2026-11-30
by L-102: the FAIL verdicts this entry banked were the local-X
application's geometry, not rig state — all ten rigs re-issue
5/5 PASS under the axis-corrected battery. The convention this
entry rules (rotation-from-rest gates) stands unchanged.]**

---

Provenance: rig-lessons ledger entry L-101 at ledger line 3450 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-60 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-60 — The A10.1 battery reports spine_bend under a different primary key: a gate that reads one key silently drops the pose (2026-11-27)

**Lesson.** `measure_battery.py` reports most poses' primary
skeletal measure as `achieved_skeletal_deg`, but `spine_bend`
reports `achieved_headframe_deg` (30.0 on the Solenne record
run). The mobile rig gate's first battery reader keyed only
on `achieved_skeletal_deg` and would have verdicted A10.1 on
four poses while the fifth — measured, in tolerance — never
entered the gate. A PASS computed over a silently shrinking
pose set is worse than no gate: it looks complete.

**Rule.** A gate reader over an instrument's output reads
every primary-measure key the instrument emits, by name, in
the open (the rig crate's `battery_gate` names both keys and
says why); a pose with an applied angle but no readable
achieved measure must fail the gate loudly, never vanish
from it. When an instrument gains a pose or renames a key,
the gate's key list is re-derived from the instrument, not
assumed.

**Evidence.** Commission C (mobile rig lane), 2026-11-27 —
battery JSON of engine job 9b2adfe9b531 (Solenne twin
derive): `spine_bend {applied_deg: 30, achieved_headframe_deg:
30.0, achieved_chord_deg: 20.3, ...}` beside four
`achieved_skeletal_deg` poses; gate fix in
`torogao-mobile-rig` `src/gate.rs` (`battery_gate`), proof
in `~/workspace/torogao-mobile-capability-20261127/RIG-RECORD.md`.

**Applies to.** Every gate/verdict reader over estate
instrument output (battery, census, bind proofs).

**Status.** Recorded — pending adoption into lane practice.

---

Provenance: rig-lessons ledger L-60 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
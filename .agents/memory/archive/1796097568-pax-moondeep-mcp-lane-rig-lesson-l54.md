---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-54 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-54 — A head-position probe cannot see gaze; prove look direction with quaternion deltas (2026-11-27)

**Lesson.** The binder's pose probe reports evaluated bone
POSITIONS (mm). For blink/look clips it read "no movement" at the
look peaks — correctly: a yaw about the head bone's own pivot
barely translates the head's origin, so the position probe is
blind to the exact quantity a look clip exists to prove. The
working instrument reads the evaluated pose QUATERNIONS at two
frames from the saved proof blend and reports the bone-local
delta as euler degrees: Solenne f0→f20 Head (+2.0, −8.0, 0.0)°
and Neck (+1.0, −3.0, 0.0)° — the authored values exactly;
Umbra's drift lag read exactly the same way (Hips −3.0°, Head
+1.41° at f24). Caveat: under composition the euler readout
redistributes small pitch/roll components; the dominant axis
(the gaze yaw) reads exact.

**Applies to.** Any clip whose claim is a rotation about a bone's
own pivot (gaze, head tilts, hip roll): direction evidence is a
quaternion delta on the proof blend (build/probe_rotations.py),
never a position probe.

**Status.** Recorded — moondeep-animation-tranche1-20261127/
RECORD.md §3.

---

Provenance: rig-lessons ledger L-54 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-61 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-61 — In a builder-service, renders are failure-tolerant preview artefacts and measurements file before rendering (2026-11-27)

**Lesson.** The rig engine's first facade-driven derive
completed its twin builds, battery, and census, then hung
indefinitely in the face-stills step: its Blender sat in
D-state at zero CPU on primo's wedged NVIDIA driver (the
L-55/L-59 incident, same day). The gates never needed the
stills — but the job's design let a cosmetic render block
the whole derivation, and the pose bench wrote its
measurements only after rendering, so a wedged render would
have eaten gate-relevant numbers too.

**Rule.** In primo builder-services: (1) classify every step
as gate input or preview artefact; preview renders run
under a tight timeout (300 s in the rig engine) and their
failure degrades the job to "no stills", recorded in the
result as `stills_error` — never a hung or failed
derivation; (2) any bench that both measures and renders
files its measurements BEFORE the first render call
(`pose_render.py` now writes `result.json` immediately after
the displacement pass); (3) the service still refuses to
start on tool-hash drift — resilience is for runtime
weather, not for provenance.

**Evidence.** Commission C, 2026-11-27 — engine job
3dd8d9e3cb2b stalled at `face_stills.py` (Blender pid 12467,
07:03 elapsed, 00:00:00 CPU, D state) while primo's driver
was wedged estate-wide; cured in `tools/rig-engine/
rig_engine.py` (RENDER_TIMEOUT_SECS + stills_error) and
`pose_render.py` (result-first ordering); the post-reboot
rerun completed the full facade proof with stills in
~40 s (RIG-RECORD.md in
`~/workspace/torogao-mobile-capability-20261127/`).

**Applies to.** Every primo builder-service / job adapter
wrapping Blender instruments (rig engine today; gen seats
and future adapters by the same shape).

**Status.** Recorded — pending adoption into lane practice.

---

Provenance: rig-lessons ledger L-61 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
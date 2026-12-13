---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-09 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-09 — MediaPipe world landmarks are y-down: convert at ingest, as a named step

**Lesson.** MediaPipe's world-landmark frame is **y-down**.
Fed raw into cross-product construction frames it mirrors
every frame — a constant whole-body error (end-to-end error
68.4 cm before the conversion, 22.4 cm after, i.e. down to the
estimator's own noise floor). The y-down → y-up conversion is
a named step at ingest (`estimate.py`), never an implicit
assumption inside the solver.

**Evidence.** Mocap pipeline lane — `~/workspace/mocap-pipeline-20261127/RECORD.md`
§Phase 2, defect 2 + §Phase 3(a) error decomposition.

**Applies to.** The mocap pipeline; any future estimator
ingest (each new estimator's world-frame handedness is an
ingest-time census item, per this entry's pattern).

**Status.** Adopted-into the mocap pipeline.

---

---

Provenance: rig-lessons ledger L-09 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
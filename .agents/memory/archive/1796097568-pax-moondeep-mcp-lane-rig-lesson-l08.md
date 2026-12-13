---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-08 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-08 — A rig's rest pose is built from inverse bind matrices, never from GLB node transforms

**Lesson.** `prima-rung6.glb`'s node world transforms disagree
with its inverse bind matrices by up to **~1.9 cm** on arm and
foot joints — the nodes carry a posed offset, and Blender's
importer agrees with the IBMs. A canonical rig definition built
from node transforms bakes that offset into every retarget.
Build rest poses from the IBMs (the mocap lane's committed
`build_canonical162.py` does); the hierarchy identity hash is
over joint names/hierarchy and is unaffected (`a570e608…`).

**Evidence.** Mocap pipeline lane — `~/workspace/mocap-pipeline-20261127/RECORD.md`
§Phase 2, defect 1 (first canonical162.json built from node
transforms, rebuilt from IBMs).

**Applies to.** Canonical-base programme, mocap retargeting,
any GLB-derived rig definition or rest-pose calibration.

**Status.** Adopted-into the mocap pipeline
(`tools/mocap/retarget/build_canonical162.py`); recorded —
pending adoption by the canonical-base programme.

---

Provenance: rig-lessons ledger L-08 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
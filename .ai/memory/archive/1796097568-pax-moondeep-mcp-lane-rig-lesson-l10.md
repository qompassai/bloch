---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-10 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-10 — Blender bone heat fails silently on fleet-class meshes: verify coverage, fall back deterministically

**Lesson.** Blender's bone-heat weighting **warns and returns
success** while weighting **0 of 110,594 vertices** on the
Kaisa mesh. Any route that trusts the return code ships an
unweighted mesh. The spike's discipline: verify weight
coverage after the solve (0 zero-weight verts required), and
on failure fall back to deterministic proximity weights
(inverse-square distance to bone segments, top-4 influences,
normalised) — which weighted every vertex. The Fleet-A
parametric builder avoids the question entirely (analytic
z-band weights by construction; arm→belly leak 0.0% on all
seven girls under the same check).

**Evidence.** Autorig spike — `~/workspace/autorig-20261127/SPIKE.md`
§2–§3 (heat attempt 2.9 s, coverage 0/110,594; proximity
fallback 0 zero-weight, 0 over-4-influence); leak comparison in
`~/workspace/lana-rig-20261127/RECORD.md` §Gates.

**Applies to.** Canonical-fit autorig; any Blender weighting
step on any estate mesh.

**Status.** Adopted-into the canonical-fit spike; recorded —
pending adoption into the autorig build (F-rungs).

---

Provenance: rig-lessons ledger L-10 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
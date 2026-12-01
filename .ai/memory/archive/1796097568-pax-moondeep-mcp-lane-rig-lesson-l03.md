---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-03 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-03 — Gate on a fixed mask population taken from the base artefact

**Lesson.** When a fix intentionally changes the property an
instrument's mask selects on (luminance, saturation), the mask
rejects the improved output and the measured sample silently
stops being the thing under test. Prima's hair instrument mask
(L > 148, RGB spread < 46) fell to 37,354 px — 22% of baseline —
on the improved candidate. Gate values must be reported on the
**fixed mask population of the base artefact** (same geometry,
pose, framing), with own-mask values kept as diagnostics only.

**Evidence.** Prima hair data pass — `~/workspace/prima-hair-datapass-20261126/RECORD.md`
§5 (fixed painted-candidate mask, 168,172 px, used for the full
v1–v10 gate series; own-mask series filed separately).

**Applies to.** Every image-metric gate whose mask is defined
by the metric's own property — hair, face-state, toon proof
packs, any threshold-selected population.

**Status.** Recorded — pending adoption into the gate
instruments that select by threshold.

---

Provenance: rig-lessons ledger L-03 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
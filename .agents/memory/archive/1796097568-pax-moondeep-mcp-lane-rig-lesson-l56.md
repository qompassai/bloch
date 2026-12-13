---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-56 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-56 — A dormant kit flag can reference a material no palette defines: first enablement is the first test (2026-11-27)

**Lesson.** The party builder's glasses block had never been enabled
in any shipped spec. The first time a spec set `glasses: true`
(Petra, outfit re-pass), the build died with `KeyError: 'Glasses'` in
make_object: the block authors faces in a material named "Glasses"
that make_materials never created, because materials are
palette-driven and no palette carried the entry. Dormant code paths
in a spec-gated kit are untested by definition — every prior build
passing says nothing about them.

**Rule.** Before enabling a kit flag that has never been on in a
shipped build, grep the block for every material name it emits and
confirm each one is creatable (palette entry or a hardcoded
material). Treat the first enablement build as a probe: run it
alone, read its traceback as the flag's real debut, and only then
run the fleet.

**Evidence.** MoonDeep outfit re-pass lane, 2026-11-27 —
~/workspace/moondeep-outfit-repass-20261127/RECORD.md (BUILD
section, Petra) and evidence/out/build_repass_petra.log (the
KeyError) / build_repass_petra2.log (the cure: Glasses palette
entry (0.09,0.07,0.06) + Glasses added to the no-cull set; control
build still byte-identical to the cured GLB afterwards).

**Applies to.** Every spec-gated builder in the estate (party
builder today; the fleet builders share the pattern).

**Status.** Recorded — pending adoption into lane practice.

---

Provenance: rig-lessons ledger L-56 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
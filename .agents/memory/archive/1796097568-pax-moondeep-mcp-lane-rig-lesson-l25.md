---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-25 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-25 — Never compare packed colour bytes by float reinterpretation: NaN ≠ NaN

**Lesson.** A census compared two GLBs' UBYTE COLOR_0 arrays
by reinterpreting each 4-byte group as an f32 and testing
inequality. It reported **all 13,906 vertices differing** —
because 0xFFFFFFFF reinterprets as a NaN, and NaN != NaN is
true, so every vertex "differed". The byte-level comparison
was authoritative: 0 differing vertices. Any packed-data
comparison (colours, joints, packed normals) compares **raw
bytes**; a float view is only for values that were authored
as floats, and even then NaN payloads must be excluded
explicitly.

**Evidence.** MoonDeep rigs lane —
`~/workspace/moondeep-rigs-20261127/RECORD.md` §Build +
`build/census_glb.py` (the retained instrument compares raw
bytes; the defect and its cure are commented in place).

**Applies to.** Every GLB/accessor census or diff instrument,
every rig.

**Status.** Recorded — pending adoption into census practice.

---

Provenance: rig-lessons ledger L-25 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
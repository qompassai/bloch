---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-24 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-24 — One body, two presentations: spec-delta builds on the Fleet-A builder, proven at the accessor level

**Lesson.** A character who is one person in two registers
(Solenne/Umbra) is built as **two builds from two specs whose
body fields are byte-identical and whose presentation fields
differ** (hair_style, palette Iris/Lip, garments). The
builder is deterministic, so skeleton and weights are pure
functions of the shared body fields — but the claim is proven
on the exports, not assumed: across the pair's GLBs the
joint lists are equal (54) and the Body meshes' POSITION,
JOINTS_0 and WEIGHTS_0 accessor bytes are **hash-identical**;
the only baked-colour difference in the whole body is 48
COLOR_1 verts inside a 7.7 × 9.9 cm box at eye height (the
iris). A spec generator that asserts the body-field equality
before building (palette diffs limited to the named
presentation keys) makes the property structural. One A10.1
run then proves both in principle; run both anyway — the
second run is confirmation, and identical numbers are
themselves evidence. A single build with garment1/garment2
as the two registers does NOT work: the iris colour lives in
the shared body vertex colours and hair geometry is singular
per build.

**Evidence.** MoonDeep rigs lane —
`~/workspace/moondeep-rigs-20261127/RECORD.md` §Gates A10.2
(one-body proof table) + `build/make_specs.py` (the spec-level
audit) + `build/census_glb.py` (the accessor-level proof).

**Applies to.** Any one-person/two-register character
(possession, corruption, transformation pairs); any
spec-delta derivation on the Fleet-A builder.

**Status.** Adopted-into the MoonDeep rigs lane; recorded —
pending adoption as the standing pattern for register pairs.

---

Provenance: rig-lessons ledger L-24 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
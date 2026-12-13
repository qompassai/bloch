---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-65 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-65 — Wrapping a proven broker as a client preserves its fences; re-hashing its artefacts makes the wrap a verification seam (2026-11-27)

**Lesson.** Two mechanism facts from generalising the T2
pattern. (1) The gen broker validates edit documents by
calling the T2 broker's own parser as a library and
forwards the submitted document byte-for-byte — so the
T2 fences (Omni refused by name with its proof verdict,
unknown-field refusal, mask discipline) hold at the outer
surface verbatim, with no re-implementation to drift. A
wrap that re-implements the inner contract will diverge
from it; a wrap that calls it cannot. (2) The gen broker
recomputes the sha256 of every artefact the T2 broker
delivers and compares it against the upstream's reported
sha before delivering anything: the wrap is then a
verification seam, not a trust exercise. The stub
harness's BADSHA control (a deliberately wrong reported
sha) trips it by construction.

**Evidence.** Gen-seat broker Phase 1 lane, 2026-11-27 —
`~/workspace/gen-seat-broker-20261127/RECORD.md` (Phase 1);
contract tests `an_edit_document_is_validated_by_the_t2_parser`,
`omni_inside_the_edit_block_is_refused_with_the_t2_verdict`,
`omni_through_the_gen_broker_is_refused_and_creates_nothing`,
`an_edit_artefact_with_a_wrong_upstream_sha_fails_the_job`
in `crates/torogao-gen-broker/tests/contract.rs` (branch
`pax/gen-seat-broker-phase1-20261127` @ 446de6f).

**Applies to.** Any future broker/engine wrap in the
estate (facade registrations, seat generalisations,
builder-service adapters).

**Status.** Recorded — pending adoption.

---

Provenance: rig-lessons ledger L-65 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
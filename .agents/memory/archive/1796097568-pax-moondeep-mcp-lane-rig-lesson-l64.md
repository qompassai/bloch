---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-64 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-64 — A contract fixture must wait for EVERY upstream the worker can touch at job start (2026-11-27)

**Lesson.** The gen-broker contract fixture waited for the
broker and the stub gen seat to answer `/health` before
running tests, but not the stub edit broker. Under parallel
test load the edit stub's interpreter startup lagged, and
the broker's worker — which submits to the edit stub the
moment a job arrives — correctly reported "the edit broker
is unreachable: connection refused". The failures were
intermittent (2–3 of 18, varying by run) and read exactly
like a broker defect. The broker was right every time; the
fixture's definition of "up" was incomplete. A fixture is
up when every process the system-under-test can touch on
its first job is serving — enumerate them from the worker's
call graph, not from the test's own needs.

**Evidence.** Gen-seat broker Phase 1 lane, 2026-11-27 —
`~/workspace/gen-seat-broker-20261127/RECORD.md` (Phase 1,
Gates: harness flake note; failure text quoted there).
Cure: fixture waits for both stubs; after the cure, 3
consecutive full-suite runs green (18/18, ~3.4 s each,
against ~15 s with refusal retries before). Same family as
the T2 broker's harness flakes (T2-RECORD.md), which were
synchronisation gaps of the same shape.

**Applies to.** Every multi-process contract/stub harness
in the estate — brokers, seats, facades, builder services.

**Status.** Recorded — pending adoption into harness
practice.

---

Provenance: rig-lessons ledger L-64 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
---
name: ai-mcp-mcp-skill-over-mcp-async-operate-bloch
description: >-
  Operate bloch, the estate's fleet memory CLI+MCP: codebase maps
  plus cross-repo memory (propose / promote / reclassify) under
  Bloch lane law — birth metadata from birth, content labels from
  the closed set, the lane wall at memory_promote, hash-bound
  proposals, and signet principal attestation. Use when filing,
  promoting, or reclassifying a lesson/memory, when a candidate
  is refused by name, or when checking what may cross lanes.
  Mechanism only in this skill. Trigger keywords: bloch,
  memory_propose, memory_promote, lane wall, birth metadata,
  content_label, origin_lane, reclassification, owner tap,
  signet attestation, content_sha256.
compatibility: Requires the bloch CLI/MCP (estate build of record) and a lane identity with its birth metadata; promotion acts additionally require the signet principal attestation route.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: qompass
  content_label: sfw
---

# Bloch — fleet memory under lane law

Sources of record: primo `~/.GH/Qompass/bloch`; census
`~/workspace/mcp-conformance-20261019/SERVERS.md` §bloch;
hardening + signet records
`~/workspace/bloch-promote-hardening-20261202/RECORD.md` and
`~/workspace/bloch-signet-integration-20261202/RECORD.md`.
This skill states **mechanism** only — never worked
examples or lesson content from any lane.

## HOLD — read before touching the repo (2026-12-02)

Bloch main is at `ce0e1cd2` (promote hardening, suite 147/0).
The signet integration (commits `d856a70` + `62882f2`, suite
164/0) sits **local-only** on branch
`pax/bloch-signet-integration-20261202` (checked-out tree reads
version 0.5.0) and is **not pushed**: it path-depends on the
sibling signet checkout, so the GitHub tree would not build
standalone. Do not fork, bump, or build out bloch until that
landing resolves. Census and skill work proceed; code does not.

## The mechanism

- **Birth metadata from birth.** Every candidate carries
  `origin_lane` + `content_label` + evidence from creation.
  Unlabelled candidates refuse by name (`unlabelled_outcome`,
  `unlabeled_candidate`, `missing_verification`,
  `missing_result`); unclassified NTRanch-origin defaults to
  the restricted side.
- **Labels are a closed set**, carried as JSON Schema enums in
  the tool definitions (1.0.3 diet landing) — the enums were
  verified against the server's own parsers, including legacy
  read aliases; no value the server accepts is excluded.
- **Hash binding (hardening, main `ce0e1cd2`).**
  `memory_propose` returns `content_sha256` (also stamped as
  the `bloch:content_sha256` marker); `memory_promote` verifies
  it and returns an `attestation` object (`sha256`,
  `proposed_sha256`, `hash_verified`, `promoter`,
  `git_identity`, `os_user`, `at_epoch`), mirrored as a
  `bloch:promote-attestation` comment in the target file.
  Refusals: `proposal_hash_missing` / `proposal_hash_mismatch`.
- **Lane wall.** Sharing is governed by CONTENT label, not
  origin: NSFW-pure never crosses to qompassai; NTRanch-origin
  crosses only when it carries this lane's label (origin kept);
  this lane's material may flow into NTRanch. Reclassification
  across the wall is a gated Pax/Owner act.
- **Signet arm (branch, not main).** When a CA pin
  (`BLOCH_SIGNET_CA_PUBLIC_HEX`) is configured, `memory_promote`
  requires `principal_cert` — no per-call legacy fallback.
  Signet supplies WHO (principal `bloch-promoter`); `decide()`
  supplies WHETHER. The attestation then replaces
  `git_identity`/`os_user` with `principal`, `cert_key_id`,
  `attestation_sha256`, `decide_verdict_id`,
  `signet_attestation`.
- **Owner tap scope (Owner ruling 2026-12-02 19:20 PT).**
  Per-act Owner tap is required **only** for cross-lane and
  reclassification promotions; same-lane promotions flow on
  cert + `decide()` alone. Undeterminable lane movement fails
  closed to tap-required.

## Workflow

1. Propose with complete birth metadata; keep the returned
   `content_sha256`.
2. Read every refusal by name — a refusal is the gate working,
   not an obstacle to route around.
3. Promote only through `memory_promote`; never hand-copy a
   candidate into a target repo (that bypasses hash, wall, and
   attestation in one move).
4. Reclassification: declare `reclassify_to`, expect the tap
   scope to bind, and record the ruling that authorized it.

## The record is part of the deliverable

Lane law governs what may cross lanes; it starts from whether
there is anything to cross. A lane's record at its brief-named
path — carrying its gate verdicts — is part of the lane's
deliverable, not paperwork after it. A coordinator accepts a
completion only after the record gate (`fleet-record-gate-check`)
classifies that record PRESENT; a MISSING or HOLLOW verdict
leaves the lane incomplete by definition, whatever its seat
holds. A memory candidate whose evidence is a lane outcome
rests on that lane's record: where the record does not exist,
the candidate's verification is missing by shape — the same
ground as the `missing_verification` refusal — and it is filed
as such, never on the strength of the lane's artefacts.
(Evidence: the TSYOFT schema hunt, 2026-12-08 — the lane
finished and was marked complete, its record was never
written, and its gates are unclaimable.)

**Record-first (2026-12-11).** The record is created at the
lane's start, not its end: the lane's first act writes the
record skeleton (commission, success criteria, phase list) at
the brief-named path, and each phase appends + re-seals before
the next begins. A lane's final message quotes the record
path, its seal, and its gate numbers — a completion without
them is NO-RESULT and is resumed from banked state, never
accepted. Where the lane registry is in play, the commission
registers its expectation at dispatch (`lane_expect`: record
path, owner, phase list, hash-bound) and `records_census`
classifies every open expectation PRESENT / MISSING / HOLLOW
with age — the surfacing mechanism for a lane that ends
silently. (Freshness note, 2026-12-16: `lane_expect` and
`records_census` are **not** on the live /opt surface —
the 29-tool `tools/list` probed that day carries neither
name — so read them as the branch-side registry build's
tools, not as callable on the installed server until a
re-probe says otherwise. Registry build: branch
`pax/bloch-lane-registry-20261211`, package record
`~/workspace/lane-completion-integrity-20261211/RECORD.md`;
evidence for the clauses: the typed-plans and
all-uncensored-ai silent endings, 2026-12-11.)

## Gates

- Suite counts are version-stamped: 147/0 @ main `ce0e1cd2`;
  164/0 @ signet branch `62882f2`. Never quote one for the other.
- tools/list budget: 1.0.3 measured 2,154 tok on the canonical
  counter (assay form) — inside 2,500. The signet branch grows
  the surface; a diet pass is a separate, named act.


## Install status (/opt) — INSTALLED, refreshed 2026-12-16; hash refreshed 2026-12-21

(Supersedes the 2026-12-08 PENDING-INSTALL note that
stood here: the install has landed.) `/opt/bloch/bin/bloch`
is installed on primo (sha256
`ae3099a56f3c6d4536253e959c820090777db77ae2d42dbefff1b1876403a56e`,
binary dated 2026-12-17), version
0.5.0 (package `blochs`, face `bloch serve`), with the
registry pair at `/opt/bloch/specs/` (server.json
generated-from sourceCommit `8f746ef`, 2026-12-16 —
re-verified in the live pair 2026-12-21, where the stamp
rides in `_meta`). Superseded: the hash recorded at the
2026-12-16 refresh, `29cea71f…` — the binary was replaced
on 2026-12-17; version (0.5.0, server.json probed
2026-12-21) and the 29-tool set (agent-card count probed
2026-12-21; `gunsmith verify bloch`: agree) are unchanged.
Live probe 2026-12-16 (modern-era `server/discover` +
`tools/list`): **29 tools** — `artefact_resolve`,
`editrecord_add`, `editrecord_list`, `editrecord_match`,
`editrecord_remove`, `editrecord_replace`, `fact_query`,
`idea_lookup`, `idea_register`, `lessons_lineage`,
`lessons_search`, `memory_claims`, `memory_explain`,
`memory_get`, `memory_promote`, `memory_propose`,
`memory_search`, `memory_status`, `outcome_list`,
`outcome_record`, `roadmap_rollup`, `roadmap_state`,
`seat_census`, `seat_close`, `seat_overlap`,
`seat_register`, `tracker_rollup`, `tracker_state`,
`work_dedup`. The memory mechanism this skill describes
(`memory_propose` / `memory_promote`) is on that live
surface. Re-derive suite counts in hand rather than
citing the HOLD's 147/0 or the signet branch's 164/0.

## Guardrails

- Preconditions: the candidate carries its birth metadata from birth (origin_lane, content_label from the closed set, content_sha256) — a proposal without them is not filed and fixed later, it is refused by name.
- Forbidden: promoting across the lane wall without the Owner tap the wall exists to require; reclassifying a content label outside the closed set or to move content across the SFW/NSFW boundary on a lane's own authority; editing a filed proposal's content after its hash was bound (the hash is the proposal).
- Stop conditions: a candidate is refused by name — stop and report the refusal verbatim rather than rewording the candidate until it passes; or the repo state is under this skill's HOLD notice — read it before touching the repo.
- Owner-escalation acts: memory_promote across the lane wall and any cross-label reclassification are Owner-tap acts, never lane acts.

## Outputs

- Artefacts: the bloch acts of record — filed memory_propose candidates with their content hashes, promotion and reclassification outcomes, and the refusal records where a candidate was refused by name.
- Homes: the bloch store of record via the CLI/MCP; the calling lane's record home carries the pointers, not copies.
- Formats: the bloch tools' own result shapes; every proposal is identified by its content_sha256.
- Verification: a filed candidate reads back by its hash; a promotion is verified by the promoted record's presence and label in the store, not by the call's success alone.
- Failure output: the refusal by name verbatim (missing birth metadata, lane wall, label outside the closed set, hash mismatch), with the candidate it refused.

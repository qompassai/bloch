# The bloch journal — an in-repo, append-only record of promotions

Design of record for the journal build (Owner ruling 2026-12-10
19:02 PT, adopting the recommendation of record; SCIP anchor +
staleness addendum 19:03 PT; Nix flake addendum 19:05 PT). This
document is the design; the build record lives in
`~/workspace/bloch-journal-20261210/RECORD.md` (hatch workspace).

## 1. Problem and posture

Bloch's promoted memory lives in curated files
(`.ai/memory/decisions.md`, `patterns.md`, `current.md`,
`lessons.md`). Promotions append to those files, so two branches
that promote different memories concurrently edit the same tail
of the same file and conflict at merge. The derived views
(`bloch-summary.md`, `bloch-last.json`) were untracked for the
mirror-image reason (light-show `5f888cc`, 2026-10-08): a
regenerated monolith in git is churn that conflicts.

The journal gives bloch a record of the promotion act itself
that travels with the repo and merges cleanly:

- **One immutable file per promotion**, created by the promote
  act, never edited afterward. Concurrent promotions on
  different branches add different files; git merges pure
  additions without conflicts.
- **Derived views stay derived.** `bloch-summary.md` and
  `bloch-last.json` remain gitignored and are regenerated from
  the journal plus the codebase map, exactly as before — now
  with the journal as the memory section's source of truth.
- **No hook.** Nothing regenerates or amends anything on
  commit. The journal is written by `memory_promote` (and, in
  marked form, by the CLI promote face), never by git plumbing.

## 2. Entry format

Entries live in `.ai/memory/journal/` in the target repo.

### 2.1 Filename grammar

```
<YYYY-MM-DD>-<ULID>-<short-hash>.md
```

- The date is the promotion date (UTC) — human orientation
  only; ordering is by ULID.
- The ULID is 26 Crockford-base32 characters: 48 bits of
  millisecond timestamp + 80 bits of uniqueness. The uniqueness
  half is derived from SHA-256 over (content hash, previous
  entry hash, process id, a per-process counter), so no new
  dependency is introduced and same-millisecond promotions in
  one process still order monotonically via the counter.
- `<short-hash>` is the first 12 hex of the entry's content
  SHA-256 (§2.3). A filename that disagrees with its content is
  detectable at a glance and by `journal verify`.

Checkpoint entries (§5) carry `kind: checkpoint` in front
matter; their filename grammar is identical.

### 2.2 Front matter

A `---`-delimited block of `key: value` lines. List values are
single-line JSON arrays. The promotion fields mirror the
existing promote attestation object key-for-key, so the entry
is the attestation, filed:

```yaml
---
bloch_journal: 1
id: 01KC…ULID
kind: promotion
at_epoch: 1796…
date: 2026-12-10
target: lessons.md
sha256: <promoted content hash, attestation field>
proposed_sha256: <propose-time hash, attestation field>
body_sha256: <sha256 of the body bytes below the front matter>
promoter: pax
origin_lane: qompass
content_label: sfw
via: mcp            # mcp | cli
promote_commit: <git HEAD of the target repo at promote time, or "none">
prev_sha256: <sha256 of the previous entry file, or "genesis">
# legacy attestation arm:
git_identity: Name <mail>
os_user: phaedrus
# — or, signet arm (replaces git_identity/os_user, as in the attestation):
principal: bloch-promoter
cert_key_id: …
attestation_sha256: …
decide_verdict_id: …
signet_attestation: <hex>
# optional, §7:
anchors: ["scip symbol string", …]
anchors_verified: true
anchor_check: verified   # verified | no-index | stale-index | partial
anchors_unresolved: ["scip symbol string", …]
# optional, §9.2:
env_flake_lock_sha256: <sha256 of the target repo's flake.lock>
env_nixpkgs_rev: <locked nixpkgs rev from that lock>
supersedes: <entry filename>   # optional, §4
---
```

Rules:

- `via: cli` entries carry no attestation arm fields and are
  marked `attestation: none`. The MCP promote is the gated
  path of record; the CLI promote writes a marked entry so the
  journal stays *complete* (every promotion is journalled),
  without claiming an attestation it never produced.
- `env_*` fields are present only when the target repo has a
  `flake.lock` at promote time (§9.2). Identifiers that travel
  only: the lock file's SHA-256 and the locked nixpkgs
  revision — never `/nix/store` paths, which are
  platform-local.
- Unknown fields are ignored by readers (forward
  compatibility); missing required fields are a verify failure
  by name.

### 2.3 Body

The body is the exact candidate bytes `memory_promote`
verified and moved (the final inbox bytes, after any
reclassification re-stamp). `body_sha256` is the SHA-256 of
the body exactly as written. The attestation `sha256` is
recorded alongside it, and `journal verify` re-runs the
propose-time hash binding over the body (the body's own
`bloch:content_sha256` marker must verify against the
recorded `sha256`), so an edited entry is detectable two
independent ways (§3).

## 3. The seal chain

Entries form a hash chain in filename order: each entry's
`prev_sha256` is the SHA-256 of the previous entry *file*
(front matter + body, exactly as written). `journal verify`
walks the live journal in order and checks, per entry:

1. filename grammar, and short-hash == content hash prefix;
2. front matter parses; required fields present;
3. `body_sha256` == SHA-256 of the body;
4. `prev_sha256` == SHA-256 of the previous file (or
   `genesis` for the first);
5. checkpoint digests recompute (§5).

An edited entry fails (3) at itself and (4) at its successor:
tampering is detected, and the detection names the entry.
Folded entries leave the live chain; the checkpoint that
folded them carries their digest (§5), and the chain resumes
from the checkpoint entry.

## 4. Supersession

Entries are never edited. A promotion that corrects or
replaces an earlier one names it in `supersedes:`. Readers
(summary, session-start) present the superseding entry as
current and the superseded one as history; both remain in the
journal. This is rule 13 (append-only records, corrections by
addition) applied to memory.

## 5. Checkpoint / fold semantics

`bloch journal fold` bounds journal growth without deleting
history:

1. **Plan.** Live entries older than the keep window (default:
   all but the newest 32 live promotion entries) are the fold
   set. An empty fold set refuses: `journal_fold_empty`.
2. **Checkpoint.** A checkpoint entry is written naming the
   fold set: `folds_from`, `folds_to`, `folds_count`, and
   `folds_digest` — SHA-256 over the concatenated per-entry
   file hashes in order. The checkpoint is re-read and
   verified before anything moves.
3. **Move.** Only with a verified checkpoint in hand are the
   folded files moved to `.ai/memory/journal/folded/<checkpoint
   ULID>/`. The move API requires the verified-checkpoint
   token; there is no code path that moves an entry without
   one (adversarial gate: fold-without-checkpoint refuses by
   name, `journal_fold_without_checkpoint`).
4. **Nothing is deleted.** Folded entries stay in the repo
   under `folded/`, immutable as before. Removing them is a
   separate, deliberate, recorded act outside this design.

Summary and read paths treat a checkpoint as representing its
folded range: completeness (§6) counts folded entries through
their checkpoint's digest.

## 6. Derived views — regeneration algorithm

`bloch --update-memory` keeps its existing behaviour (codebase
map → `bloch-summary.md` + `bloch-last.json`) and gains the
journal as the memory record's source:

- **Summary** gains a `## Journal` section: live entries in
  filename order, one line each — date, target, label, short
  hash, the body's first heading line (bounded), anchor state
  (§7.3) — plus one line per checkpoint naming its folded
  range and digest. Every live entry is reflected; every
  folded entry is reflected through its checkpoint.
- **`bloch-last.json`** (`CachedMap`) gains an optional
  `journal` block: live entry count, checkpoint count, folded
  count, and `digest` — SHA-256 over the live entries' file
  hashes in order, chained with checkpoint digests. Old
  caches without the block still parse (serde default).
- **Byte-stability scope, stated plainly:** the journal
  section and the journal block contain no wall-clock data —
  entry dates come from the entries — and are byte-stable
  across twin runs over an unchanged tree. The legacy
  `Generated:` line and `timestamp` field are pre-existing
  volatility outside the journal's scope; the twin-run gate
  proves stability of everything else byte-for-byte.

## 7. SCIP anchors

### 7.1 Recording

`memory_propose` gains an optional `anchors` argument: SCIP
symbol strings (`scheme package descriptors`, e.g.
`rust-analyzer cargo bloch 0.5.0 bloch/journal#append().`)
the entry is about. Anchors are stamped into the candidate as
a `bloch:anchors` marker, so they are covered by the propose→
promote hash binding — an anchor altered after proposal is a
hash mismatch at promote, refused like any other tampering.

### 7.2 Promote-time validation — ruling: flagged warning

At promote, each anchor is checked against the target repo's
SCIP index (discovery per the existing `find_scip_index`:
`.scip/index.scip`, then `index.scip`):

- Index present and fresh (per the existing `is_scip_stale`
  mtime rule): anchors that resolve are verified. An anchor
  that does **not** resolve does not refuse the promotion; it
  is recorded in the entry (`anchors_unresolved`, 
  `anchors_verified: false`, `anchor_check: partial`) and
  named in the promote result.
- Index absent or stale: anchors are accepted unverified
  (`anchor_check: no-index` / `stale-index`).

Reasoning: the index is a *derived* artefact that lags the
tree by construction; refusing a gated, hash-bound promotion
because a derived file is stale or missing would let the
least-authoritative artefact in the system veto the most
gated one. But an unverifiable anchor never passes silently —
the entry itself carries the mark permanently, and the
staleness command (§8) re-checks anchors against fresh
indexes at any later time. Lane law, hash binding, and the
lane wall are untouched: anchors are metadata about the
entry, never a bypass around any promote gate — the journal
write itself happens only after every existing gate has
passed, inside the same act.

### 7.3 Indexer availability, named honestly

The index is per-language and regenerated per commit by the
language's indexer; bloch consumes, never generates (except
through the flake outputs, §9.3):

| Language | Indexer | Estate status |
|---|---|---|
| Rust | rust-analyzer (`rust-analyzer scip`) | available; nixpkgs |
| Lua | scip-lua | proven in diver (whole-tree cap raised to 100,000 files, branch `817f6a1`); not in nixpkgs — pinned as a flake input where used |
| Python | scip-python | exists upstream; not estate-proven |
| TypeScript | scip-typescript | exists upstream; not estate-proven |
| other | — | no indexer ⇒ anchors UNVERIFIED, never a block |

### 7.4 Summary reflection

When an index is available at regeneration time, each
anchored entry's summary line carries its anchor state
against the *current* index: `anchors: n resolved, m
unresolved`, or `anchors: unverified (no index)`. Full
two-commit verdicts are the staleness command's job (§8);
the summary reflects the present, the command reports
change.

## 8. The staleness command

```
bloch journal staleness --root <repo>
    (--base-index <path> --head-index <path>
     | --base-commit <rev> --head-commit <rev> [--indexer <cmd>])
```

Default form: HEAD's index vs each entry's promote commit is
expressible as `--base-commit <entry's promote_commit>
--head-commit HEAD` per entry; the batch form diffs two
indexes once and reports every anchored entry. In commit
mode without `--indexer`, verdicts are UNVERIFIED (indexes
are derived and untracked; a past commit's index exists only
if an indexer regenerates it — the command creates a
temporary worktree per commit and runs `--indexer` there).

Per anchor, comparing base index → head index, where a
symbol's state is (file, definition range) taken from its
Definition-role occurrence:

- **UNCHANGED** — same symbol, same file, same range.
- **CHANGED** — same symbol string, same file, different
  definition range (the definition's extent moved or grew;
  identity intact).
- **MOVED** — same symbol string, different file.
- **GONE** — symbol absent from the head index.
- **UNVERIFIED** — no index for one side.

**Signature-change ruling: GONE, with a successor candidate.**
A SCIP symbol's identity *is* its full string, descriptors
included; a signature change mints a new symbol. Reporting
CHANGED would assert a sameness the index itself denies. So
the anchored symbol is GONE — and when exactly one head
symbol differs from the anchor only in the final method
signature descriptor, the verdict names it as
`successor: <symbol>`, preserving the human-useful link
without falsifying identity. CHANGED is reserved for
identity-preserving definition change, above.

Adversarial posture: in commit mode the command accepts no
pre-built index at all — it generates each side's index in a
temporary worktree of the named commit, then validates the
index against that worktree (every document present, every
definition range inside its document's line count). An index
that fails validation — the shape a wrong-commit index
presented as current takes, since the other commit's deleted
files are absent and its ranges overrun shorter files — is
refused by name (`journal_staleness_index_mismatch`) rather
than diffed. In index-file mode provenance is the caller's
assertion; the command stamps both files' SHA-256 into its
output so a mix-up stays visible in the record.

## 9. Nix flake tranche

### 9.1 Bloch's own flake

Bloch's environment of record is its repo flake (Owner
standing rule 2026-12-09). The existing flake (devShell only;
package build blocked on the untracked `Cargo.lock`, as its
header records) is extended, not replaced:

- devShell gains the pinned SCIP indexers available in
  nixpkgs (rust-analyzer) alongside the Rust toolchain.
- The record-seal checker is pinned as an input where it has
  a fetchable home; where it does not, the flake records the
  gap by name and bloch's own `journal verify` is the
  seal-chain checker of record. (Census result is stated in
  the build record.)
- Anchor semantics are indexer-version-sensitive; pinning
  the indexers in the same lock as bloch is what makes an
  anchor verdict reproducible across machines and time.

### 9.2 The `env` field

At promote, bloch reads the *target* repo's `flake.lock` (if
any): `env_flake_lock_sha256` is the lock file's SHA-256 and
`env_nixpkgs_rev` is the locked nixpkgs node's revision from
that lock. A repo without a flake records neither field —
absence is data, not a failure.

### 9.3 The template / module

A wannier-style flake module (`nix/bloch-module.nix` in this
repo, vendored into consumer repos with its source +
version named) gives a repo the standard surface:

- **apps**: `promote` (the bloch MCP server over stdio,
  rooted at the repo), `summary-regen` (`bloch
  --update-memory`), `staleness` (`bloch journal staleness`).
- **packages**: `scipIndex` (the language indexer over the
  tree at the flake's revision) and `journalSummary`
  (summary + cache built from journal + source) — derived
  artefacts as flake outputs, built at a commit, never
  tracked.
- **checks**: `journalVerify` — entry hashes verify, seal
  chain intact, anchors resolve against the `scipIndex`
  built from the same tree. A corrupted entry fails the
  check *by name*.

### 9.4 Pilot: light-show

Light-show is the pilot consumer: its generated views are
already gitignored (`.gitignore` lines 61–62), it has a flake
and a SCIP index. The pilot vendors the module, wires the
apps/packages/checks, runs one hermetic promotion (inside
the flake environment, so the attestation path sees no host
toolchain variance), and lands as a local branch commit only
— no push. Observed deviation, recorded not silently fixed:
light-show currently *tracks* its root `index.scip`; the
derived-artefact discipline says it should not, and
untracking it is a separate act for the repo's owner lane.

## 10. Read path and migration

- **Read path.** Session start remains: curated `INDEX.md` +
  `current.md` (authored, tracked), then the journal — live
  entries in order, folded ranges via their checkpoints.
  `bloch memory read` appends a bounded journal tail (entry
  headers, newest last) after the curated files.
- **Migration.** Repos with an existing `.ai/memory/` need
  nothing: the journal directory is created by the first
  journalled promotion. Existing curated content is *not*
  back-converted — the journal records promotions from its
  adoption forward; back-filling would fabricate attestations
  for acts that never carried them. `~/menuwk` still tracks
  its generated views; it is report-only under this design
  and is not touched.

## 11. Acceptance proof (the gate that defines done)

On a scratch repo: two branches off one base promote
*different* memories concurrently (real propose→promote
cycles through the server); the branches merge — zero
conflicts, both journal entries present, the seal chain
verifies across the merged order, and summary regeneration
on the merged tree reflects both entries. Plus the tranche
gates: twin-run byte-stability (§6), fold refusals (§5),
anchor forgery + wrong-commit index (§§7–8), and the flake
gates (§9: `nix flake check` green on the pilot, twin-build
store-path equality for both derived outputs, hermetic
promote carrying the pilot's true lock hash, corrupted entry
failing the check by name).

---
origin_lane: bunker-o4-publish-20261212
content_label: sfw
---

# Candidate — bunker O4 discharged + the dev-shell toolchain trap, re-proven

**Gate verdict (evidence):** Bunker O4 executed 2026-12-12 —
L7 on-host permission audit PASS on the live OCI deployment
(all custody/config/token files 0600 under dedicated users,
PostgreSQL `cache.keypair` length 0 for every cache), and tag
`v0.1.0-pq1` SSH-signed at main `ba85dcb`, published, and
independently re-verified from a fresh clone (tag object
`f6242e7c…`). Records: `~/workspace/bunker-o4-publish-20261212/
RECORD.md`; programme append in
`~/workspace/bunker-readiness-20261212/RECORD.md`.

**Reusable lesson:** the landed bunker tree's OWN `nix develop`
yields cargo 1.80.x, which cannot even parse this tree's
edition2024 manifests (rc 101, zero tests run). Every gate of
record runs inside the ORIGINAL tree's `nix develop` (cargo
1.99.0, fenix) with cwd in the tree under test, plus
`LD_LIBRARY_PATH` at the nix 2.18.5 lib dir — the candidate
programme's Lane B finding, reproduced firsthand by this lane
(run 1 NOT-RUN environmental; run 2 green, 27/0). Any future
bunker build/test brief must carry this environment shape
verbatim; a lane that trusts the tree's own dev shell will
report a phantom build failure.

---
origin_lane: cyclops-blockout-landing-20261212
content_label: sfw
---

# Cyclops blockout adaptation landed on ardor main: b92b843 (2026-12-12)

Under the Owner's ruling of 2026-12-12 17:13 PT, branch
`pax/ardor-blockout-20261212` @ `3a42965` is landed into ardor
main: merge commit `b92b84350e6f801e4b2416cb2af7936b9e73ce6f`,
parents `06e6968` (main at merge time — it had moved one commit
past the branch's parent `a9cc88f`, a root `.mcp.json` §8 commit)
+ `3a42965`, pushed via the mirror's `ntranch` SSH remote.
Remote read-back: main tip `b92b843`, tree
`061467209f1fa43c818857af362962fa2faed24a` == the tested merge
tree; the `ardor/crates/ardor-blockout` subtree in the merged
tree is byte-identical to the branch tip's (diff = 0 lines).

Gates of record (brokered, job-id
cyclops-blockout-landing-20261212, verdicts counted mechanically
from in-log test output, all cargo aimed at the `ardor/`
subdirectory manifest): pristine-main baseline control 585
passed / 0 failed (failure set empty); merged tree 623 passed /
0 failed — exactly baseline + 38, failure set empty, the
blockout suite's 38 all passing; workspace release build,
clippy and fmt --check for the crate all RC 0.

Concurrency note: the ProtonScatter landing into the same main
was still in flight at push time (its branch was not yet in
main); the file sets are disjoint, and this merge was taken
onto the main of record at merge time. Ardor roadmap item
R-701 was already closed by the adaptation lane; the landing
adds no roadmap delta.

Evidence: ~/workspace/cyclops-blockout-adaptation-20261212/RECORD.md
(landing sections P0–P2); seat
/mnt/bulk2/pax-scratch/cyclops-landing-20261212/ (battery script
+ log, driver log) on primo.

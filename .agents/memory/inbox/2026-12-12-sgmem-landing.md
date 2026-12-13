---
origin_lane: sgmem-landing-20261212
content_label: sfw
---

# sgmem landed on bloch main: 436dd495 (2026-12-12)

Follow-on to the homing candidate filed by lane sgmem-home-20261212
(`2026-12-12-sgmem-homed-in-bloch.md` in this inbox). Under the
Owner's ruling of 2026-12-12 17:03 PT, branch
`pax/sgmem-home-20261212` is landed: bloch main moved
`7994adf` -> `436dd49541386a2b1b9790282ca05bba57f54bf3`
(fast-forward; the branch's single signed commit, unchanged).
Remote read-back: main tip `436dd495`, tree
`4e483d45e093227a59203201b782dba9c6903850` == the tested merge
tree.

Gates of record (brokered, verdicts counted mechanically from
in-log test output): pristine-main baseline 213/0, failure set
empty; merged tree 227/0, failure set empty — exactly equal,
the +14 being sgmem's own suite. /opt refreshed from the merged
tree: `/opt/bloch/bin/bloch` rebuilt (release, rc 0) and
installed (incumbent kept as `bloch.bak-20261212-sgmem-landing`),
smoke `bloch --version` -> 0.5.0; `gunsmith verify bloch`
AGREE (7/7 field diffs match, live surface 19 tools, protocol
2026-07-28) with the mutilated-card sentinel DISAGREE on the
mutilated field. The /opt card pair itself was not regenerated:
this merge changes no card content, and the pair in place is
another lane's refresh — regeneration is that work's follow-on,
not this landing's.

A landing is not an adoption. Part A stays opt-in per the
ratified ruling of 2026-12-12 15:39 PT; nothing is wired into
any consumer.

Evidence: ~/workspace/state-grouped-phase1-20261212/RECORD.md
(landing sections L0–L2); seat
/mnt/bulk2/pax-seats/sgmem-landing-20261212/ (battery script +
log) on primo.

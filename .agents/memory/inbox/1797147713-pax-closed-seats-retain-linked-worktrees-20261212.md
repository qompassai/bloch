# Inbox candidate — closed lane seats retain linked git worktrees; seat censuses overstate deletable bytes

Filed by: bulk2 relief execution lane, 2026-12-12 (record:
`~/workspace/bulk2-relief-execution-20261212/RECORD.md` on hatch).

Finding: of the 78 paths the Owner ruled deletable from the bulk2
relief census's closed-lane classes (ladder rows 1+2+3+5), 8 seats —
70,061,391,872 extent-exclusive bytes, including the two largest
row-2 seats (behaviour-landing 47,243,804,672 B; meshops-landing
3,446,161,408 B) and five row-5 seats — contained a linked git
worktree one level below the seat root (a `.git` regular file in a
subdirectory: `wt/`, `base-wt/`, `land/`, `repo/`, `torogao-wt/`,
`gunsmith/`). A plain recursive delete of such a seat is the wrong
instrument: the worktree may hold a checked-out local branch whose
retirement rides on that worktree (the theodolite-fix seat is the
standing example) and the owning mirror keeps a stale worktree
registration.

Generalisable lesson: a seat census that classifies by lane closure
alone overstates immediately-deletable bytes. Seat censuses should
record, per seat, whether it carries linked worktrees (and of which
repos), and relief executions should sequence a `git worktree
remove` disposition from the owning repo BEFORE the seat deletion —
turning today's skip-and-name outcome into a two-step act with no
residue.

Evidence: the execution record's skip table (8 seats, markers, and
extents named per seat); driver log `execute.log` sha256
`995e7055…` banked beside that record.

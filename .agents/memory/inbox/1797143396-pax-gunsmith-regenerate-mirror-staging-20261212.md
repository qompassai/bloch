---
origin_lane: theodolite-closeout-20261212
content_label: sfw
---

# Candidate: gunsmith card_regenerate stages into the live mirror checkout, ignoring --mirror-root

Evidence (theodolite-closeout lane, 2026-12-12): running the
installed gunsmith 0.7.0 `regenerate theodolite` with
`--mirror-root <scratch-root>` (a scratch clone of the member
at the intended commit) still resolved the member's mirror to
the default `~/.GH/Qompass/theodolite` — whose worktree was
checked out on another lane's branch
(`pax/theodolite-godot-resource-20261204`, HEAD `2bce54c`) —
stamped the regenerated card with THAT checkout's HEAD as
sourceCommit, and staged the regenerated repo copy into that
worktree (`.well-known/agent-card.json` and `server.json`
left modified; a 0-byte `.bacon-locations` also appeared at
the mirror root from the probe). The lane restored the mirror
byte-identical (checkout + hash proof) and corrected the
stamp surgically.

Lesson shape: a fleet write that stages into "the member's
mirror" must resolve the mirror through the operator-supplied
root or refuse when the checkout is on a non-main branch /
dirty — staging into whatever checkout happens to be live
repeats the §9 incident pattern (a regeneration overwriting
another lane's work in the real mirror). Until then, lanes
running card_regenerate should expect to restore the mirror
afterwards and re-check the stamp.

Pointers: ~/workspace/theodolite-closeout-20261212/RECORD.md
(P2 section); gunsmith src/ops.rs card_regenerate +
fleet::find_mirror (mirror of record, main 8a20a2d).

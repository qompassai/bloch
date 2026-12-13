---
origin_lane: gunsmith-profile-cards-20261212
content_label: sfw
---

# A staged cure that was never compiled is a hypothesis, not a cure (2026-12-12)

The gunsmith launch-profile cure (the fathom card cure: params.profiles
cards, verify_profiles, regenerate --profiles) sat written but
UNCOMPILED through two lane sessions because its battery was blocked
on primo disk headroom. The first battery run after the space-clear
found, in seconds, a plain E0308: `fetch_with_args(member, d.args)`
passing a Vec<String> where &[String] was required in
verify_diffs_for (src/ops.rs) — a one-token cure (&d.args).

Lesson: the battery is part of the cure, not a formality after it.
A lane that cannot run its battery reports the cure as UNVERIFIED in
those words; a resumption lane treats the first compile as a real
gate with a real chance of red, and budgets the cure-and-rerun loop
into its sequence instead of discovering it mid-landing.

Evidence: ~/workspace/binary-currency-20261211/RECORD.md (fathom
card cure resumption section, 2026-12-12); gunsmith branch
pax/gunsmith-profile-cards-20261212 @ 39ce82a, landed on main as
b0de6c7; battery of record: run 1 TEST/CLIPPY/BUILD rc 101 (E0308),
run 2 test 94/0, clippy 0, build rc 0, sentinel pair PASS/FAIL as
engineered.

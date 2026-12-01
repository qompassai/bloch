---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-51 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-51 — A probe that hardcodes its subject measures the parent and overwrites the parent's evidence (2026-11-27)

**Lesson.** `stage5/scripts/springs_stage5.py` hardcoded both its
subject (the stage4hairfix parent blend) and its output path (the
parent's gates directory), while the stage5 battery invoked it as
`blender -b "$CAND" … springs_stage5.py` — Blender opened the
candidate, the script re-opened the parent, and the Stage 5
"springs PASS" of record measured the parent and wrote over the
parent's evidence file. The defect class is worse than a wrong
number: the evidence file's location *asserts* a subject the
measurement never touched. The cure has three parts, all cheap:
subject and output are **required arguments with no default** (a
missing argument is a loud exit, never a substitution); the
evidence carries the subject file's **sha256** (not only a params
hash), so a mis-target is visible in the evidence itself; and the
verdict line prints the subject it measured. Proven on controls:
the parameterised probe reports the Stage 5 candidate's hash
(8b8cbb22…) when pointed at the candidate and the parent's
(14524b06…) when pointed at the parent, and exits 3 with a usage
error when given no subject.

**Applies to.** Every probe/gate script on every fleet: grep for
hardcoded subject paths in any script a battery invokes with a
different subject; a script that opens its own file inside a
battery run is a defect until proven parameterised.

**Status.** Recorded — rig-laplace-programme-20261127,
rung2-battery/RECORD.md (finding first recorded in
stage5-integfix/STATUS.md 2026-11-25 per Rule 13; this lesson
generalises it and lands the cured instrument).

---

Provenance: rig-lessons ledger L-51 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
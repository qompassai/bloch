---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-91 (ledger line 3330) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-91
Ledger line: 3330
Classification: SFW transferable mechanism (W1 census, 2026-12-01,
read in full; the ledger's own recorded label governs where present)
Origin lane: ntranch/moondeep-rig-programme
Content label: sfw
Migration: GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping
M-5 follow-on; gated path memory_propose -> memory_promote.
Note: the ledger entry below is reproduced verbatim, including its
own in-body origin_lane / content_label line, which is part of the
ledger record. This header is migration provenance only; it makes
no claim the entry does not make itself.
Corrections and addenda travel with their entries (Rule 13).
---

### L-91 — Softbody solver step rate is a dynamics parameter: per-step drag compounds at 120 Hz and creeps the overshoot out of band (2026-11-29)

**Lesson.** The torogao-rig softbody solver steps at a fixed 1/60, not 1/120. At 120 Hz the spec's per-step drag (~0.5) compounds twice as often and the regions creep: buttock and the large-breast configuration measured 0% overshoot — outside their declared bands. At 60 Hz (the estate frame rate, and the rate the reference implementations step at) all five fleet regions land inside their bands. Rule: a per-step (not per-second) drag or damping constant makes the step rate part of the tuned dynamics — changing the rate without re-deriving the constants silently retunes every region.

**Evidence.** `~/workspace/softbody-reaction-20261129/BUILD-LOG.md` (design correction 1: `FIXED_STEP = 1/60`, PLAN §2.2/§4 amended in place; figures re-read at Pax's gate 2026-11-29).

**Applies to.** The torogao-rig softbody solver and any fixed-step Verlet/spring solver with per-step constants, on every rig.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Pax-gated 2026-11-29 from fleet lane D candidates (see `~/workspace/fleet-animation-drafts-20261129/PAX-GATE-20261129.md`).

---

Provenance: rig-lessons ledger entry L-91 at ledger line 3330 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
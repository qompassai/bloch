---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-117 (ledger line 3729) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-117
Ledger line: 3729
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

### L-117 — Shader-field features: state variables clip, they never scale (2026-11-30)

**Lesson.** When a face feature is a shader field (B-5 eyes: almond, iris, pupil as distance fields on the head's faces), any animated state variable that enters the feature's own distance divisor rescales the feature whenever the state moves. Prima h-5 divided the iris's vertical coordinate by the aperture (vv = z/(0.105 × aperture)), so the iris was stretched ×1.90 horizontally at the 0.85 baseline and would have re-stretched at every blink depth — the bug-eye was a construction identity, not a tuning miss. The cure pattern: compute each feature's field in fixed object units around the feature's centre (iris Ø constant at every aperture, proven analytically and by rendered width 238 px at apertures 1.00–0.25), and let state variables act only through clip/extinction masks (almond, lash, fade) that cut the field without rescaling it. Gaze travel is preserved by mapping the old normalised gains through the old divisors once, at build time.

**Evidence.** `~/workspace/prima-eye-cure-20261130/VERDICT-PACK.md` items 1–2 (analytic field control aspect 1.000–1.003 across the sweep; census aspect 0.992 vs h-5's 1.85); build `h-6/build_h6.py` on primo.

**Applies to.** Any shader-field face feature (eyes, blush fields, mouth fields) on any estate head built with the B-5 method, and any field-based feature whose size must survive its own animation state.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Prima h-6 eye-cure lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-117 at ledger line 3729 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
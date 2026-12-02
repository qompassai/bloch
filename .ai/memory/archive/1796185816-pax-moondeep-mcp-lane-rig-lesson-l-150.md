---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-150 (ledger line 4165) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-150
Ledger line: 4165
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

## L-150 — A cured measure is verified two ways before its numbers are published: agreement with an independent computation of the new form, and exact identity with the old instrument on everything it does not touch (2026-12-01)

**Finding.** The hand-measure cure (L-149's direction: congruent chains + position comparison) was verified in the same session, before and during the battery re-run, by two independent clamps. (1) NEW-FORM AGREEMENT: the cured module's self floors reproduce the investigation's independent numpy computation of the position form (`floor_posform.py`, written before the cure existed) on all 28 hand chains to ≤ 1.44×10⁻⁷ mm, λ identical — the cure implements the specified form, not a nearby one. (2) UNTOUCHED-FORM IDENTITY: the cured module's feet values equal the old module's exactly (Δ = 0.0, mean and max, all cells) pre-flight, and the full-battery mechanical comparison against the previous run shows 0 non-hand diffs across all 19 shared cells (trajectory, direction, feet reach, skate, root cosine, freezes, checks). A change to one measure that silently moves another is indistinguishable from a finding; these two clamps are what make the cured table publishable.

**Applies to.** Any instrument/measure change whose output feeds a gate or a published census: redefinitions, unit or chain changes, replacement implementations. The pattern generalises the planted-control rule from gates to measures themselves — the control for a cure is the old instrument, run on the same inputs, over the measures the cure claims not to touch.

origin_lane: qompassai (lumen) · content_label: sfw

**Status.** Recorded 2026-12-01 — measure-cure lane under the Owner's 06:03 PT ruling; evidence primo `phasec/work-cured/results-cured-all.json` + `phasec/battery-cured.log`; cured measure sha256 `8a090f06…` preserved at primo `~/.local/share/pax/mocap-measurecure-20261201/transposition_measure_cured.py`. Full record: mocap-transposition-20261130/RECORD.md, "Measure cure + battery re-run" section (2026-12-01).

---

Provenance: rig-lessons ledger entry L-150 at ledger line 4165 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
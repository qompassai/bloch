---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-84 (ledger line 2961) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-84
Ledger line: 2961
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

### L-84 — A freeze can be blocked by document shape, not rig status: pre-H0 draft clips convert with only wrap tangents dropped

**Lesson.** Sloane's Kama batch-2 clips sat authored-unfrozen for
two days behind a stated rig blocker (no A10.1), but when the freeze
was finally attempted the rig gate was already satisfied (Fleet-A
battery on file, H2 relabel) and the actual remaining blocker was
**document shape**: the clips were written in the DESIGN-draft shape
(`target_rig.hierarchy_hash`, string channel targets, `scalar`
property), which the H0 validator does not accept at all. The
conversion to H0 shape is mechanical and lossless in-range: keys,
values and in-range tangents verbatim; the only data dropped is the
loop-wrap tangent pair (key 0 `in_tangent`, final key `out_tangent`)
— a segment the H0 model does not carry and the lane validator never
evaluated — plus the final key's interp becoming `step`. The wrap
pairs were in general **not equal** in the authored documents
(e.g. ponytail_sway −0.25 vs +0.125), proving they were never
load-bearing. After conversion the H0 evaluator reports loop
closure **exactly 0.0 on every channel** and evaluation agrees with
the lane validator to ≤5.2e-07 (inside the Tier 2 band) at every
frame. Discipline: when a clip set is "blocked on the rig", check
the document shape against the current validator before re-queuing
rig work — the two blockers age independently.

**Evidence.** Sloane freeze lane 2026-11-29 —
`~/workspace/kama-batch2-sloane-anim-20261127/FREEZE-RECORD.md`
(conversion rules in `tools/convert_h0.py`; dropped pairs in
`clips-frozen/conversion-log.txt`; freeze hashes II `b6b2c539…`,
XIII `7715ead5…`, VI `3e24c63b…`; rig identity `d76d55e7…` over
`sloane-kama-hierarchy.json`, whose shipped/cured GLB hierarchies
were census-verified identical).

**Applies to.** Every clip set authored before the H0 validator
landed (DESIGN-draft shape), estate-wide; any future format-shape
migration.

**Status.** Recorded — adopted-into the Sloane freeze; the
conversion pattern is the template for other draft-shape sets.

---

Provenance: rig-lessons ledger entry L-84 at ledger line 2961 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-127 (ledger line 3849) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-127
Ledger line: 3849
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

### L-127 — A binder diagnostic transform can be promoted into clip data exactly, and proven by re-render (2026-11-30)

**Lesson.** When a binder diagnostic (a binder-side transform added to expose a staging defect) proves the intended read, the cure is to compose that exact transform into the clip's channels — not to keep the binder patch and not to re-derive an approximation. The promotion is mechanical when the binding law is known: Sloane's binder assigns clip quaternions to pose bones verbatim, so the diagnostic's pre-multiplied constant (aa((1,0,0), −80°) on the hips) composes key-for-key into the hips rotation channel in the same order, and the re-bind at diagnostic 0° reproduces the diagnostic frame to within render rounding (113 of 589,824 px, max channel delta 2/255 — the documents' 6-decimal value rounding at silhouette edges). Two disciplines make it a proof rather than a claim: (1) render the cured bind from the diagnostic's exact camera with the binder transform REMOVED, and pixel-compare against the original diagnostic frame; (2) re-check the document invariants the transform could plausibly touch (here the grip invariant, channel-level, deviation 0.0 — a staging rotation about the hips origin moves no contact channel). A constant composed into every key of a channel also stages the whole loop, not just the judged frame — verify the loop point carries it too.

**Evidence.** Sloane VI S-1 cure: sloane-gating-tranche-20261130/RECORD.md §8 (derivation, gate table, cure-check comparison); verdict-pack addendum Items 5R/6R.

**Applies to.** Any clip cured after a binder-diagnostic exposure (staging rotations first of all); any lane tempted to leave a proven diagnostic as a permanent binder-side patch.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Sloane VI staging-cure lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-127 at ledger line 3849 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
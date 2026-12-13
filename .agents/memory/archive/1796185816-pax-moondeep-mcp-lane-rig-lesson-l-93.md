---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-93 (ledger line 3354) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-93
Ledger line: 3354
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

### L-93 — PSD-by-contact-depth saturates at max_depth: beyond the envelope every press is the same press (2026-11-29)

**Lesson.** The adopted PSD-by-contact-depth deformation weights by `clamp(depth / max_depth)`, so any contact at or beyond max_depth (25 mm on the proof carrier) produces identical deformation: a 40 mm probe (1.6× the declared envelope) behaved exactly like the 25 mm press and left 13.34 mm residual penetration inside the probe sphere, while in-envelope the single per-region weight over-indents by up to +4.7 mm and clears only ~0.12 mm at the surface. This is structural, not a tuning miss: a depth-clamped scalar weight cannot match curved indenters or grade beyond its envelope. Rule: treat max_depth as a hard validity envelope — contacts beyond it must be reported as out-of-envelope, never read as deformation error the weights can be tuned to fix. (Tranche 2's production PSD keeps the method and adds surface-patch falloff for the separate seat defect; the saturation property stands.)

**Evidence.** `~/workspace/softbody-reaction-20261129/trials-bc/COMPARISON.md` (press + probe tables: 13.34 mm probe residual, +4.7 mm over-indent; figures re-read at Pax's gate 2026-11-29).

**Applies to.** Every PSD-by-contact-depth softbody region and any contact instrument reading beyond a declared envelope.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Pax-gated 2026-11-29 from fleet lane D candidates.

---

Provenance: rig-lessons ledger entry L-93 at ledger line 3354 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
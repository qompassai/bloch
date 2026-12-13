---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-85 (ledger line 3092) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-85
Ledger line: 3092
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

### L-85 — A skeleton carry for a lateral band belongs at the band surface point of the joint's z, not at the joint

**Lesson.** Carrying a limb segment by a warp field evaluated
at the bone head on the band's gated (x-scaling) branch
overshoots whenever the joint sits outside the band's surface:
Lana's Hand head (x 0.273) lies beyond the hip band's surface
half-width (0.1733), so the gated branch scaled it by interior
mass it does not sit in — carry 0.1481 m against the hip
surface's own translation of 0.0939 m. The cure that prices
correctly: evaluate lateral-band carries at the band surface
point of the joint's z (the non-gated translation branch),
which is exactly the displacement the body surface the limb
hangs against actually undergoes. With that evaluation point,
the limb-aware field (vertex displacement = skin-weight blend
of per-bone carries) removes the dial-1.0 arm shear exactly:
max |d − carry| over pure arm verts 0.93e-6 m, vs 0.1481 m for
the sheared field.

**Evidence.** Lana rig-iteration tranche 1, Lane C —
`~/workspace/lana-rig-iteration-tranche1-20261129/rig-cure/BUILD-LOG-CURE.md`
gate 6 (both carry variants built in full and gated; surface
variant delivered as candidate sha256 8ca58a48…).

**Applies to.** Any warp-field / morph-dial construction on
any rig where a carried joint can sit outside a band's
surface (hanging limbs beside widening torso bands, all
Fleet-A girls' proportion dials).

**Status.** Recorded — adopted-into the Lana candidate;
pending adoption into the dial builder pattern.

---

Provenance: rig-lessons ledger entry L-85 at ledger line 3092 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
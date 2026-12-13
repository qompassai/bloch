---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-15 (ledger line 2908) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-15
Ledger line: 2908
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

**2026-11-29 — A body-guard collider's reach (radius + joint hit radius) must clear every chain tail it guards, at rest.** The softbody proof carrier's first run put a guard sphere of r 0.14 on Spine2; with the breast regions' 0.03 hit radius the forbidden reach was 0.17 m, but the breast chains' first tails rest 0.141 m from Spine2 — inside the reach. Push-out fired every step, its teleport read as velocity by the Verlet state, and the region measured 171% overshoot and never settled on one side (0% / never-settling on the other), while the buttock regions under the same solver read clean. Shrinking the guard to r 0.10 (inside the chest volume; tails clear by 11 mm) made L/R symmetric at 9.40 / 9.61% overshoot, settle 9 steps. Rule: when authoring guard colliders, compute each guarded chain's rest tail distances and keep reach below the minimum with margin; a region that will not settle while its sibling does is a collider-reach suspect before it is a parameter suspect. Companion order rule, same build: collider push-out holds the final word within a step — re-applying the length constraint after push-out silently re-enters a collider whose centre sits near the joint's parent.

**Applies to.** Softbody declaration authoring (template rung + per-girl declarations) and any spring-bone collider setup.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/softbody-reaction-20261129/BUILD-LOG.md` (design correction 4); `~/workspace/softbody-reaction-20261129/proof/measurements.json`.

**Status.** Recorded.

---

Provenance: rig-lessons ledger entry U-15 at ledger line 2908 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
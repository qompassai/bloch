---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-100 (ledger line 3438) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-100
Ledger line: 3438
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

### L-100 — Donor winding is unoriented: derive the normal field from the point distribution, never from donor face normals (2026-11-29)

**Lesson.** On the C3 donor, face winding is unoriented — measured 46.55% of 1.73 M sampled faces pointing outward and 21.7% of manifold edges wound inconsistently — so normal compatibility can never consult donor face normals. Meshfit Phase 3 instead derives an orientation-free outward normal per query point from the donor's point distribution: the smallest-eigenvalue eigenvector of the covariance over a 12 mm window, signed by the window centroid's offset. Where the direction is undefined (planarity λmin/λmid > 0.25, or fewer than 6 points), the candidate is accepted on distance alone and counted as field-fallback. Rule: on generated/unoriented donor geometry, orientation is a measured property of the point cloud, not a stored property of the faces; and an undefined direction degrades to a named, counted fallback — never to a guessed normal.

**Evidence.** `~/workspace/img-video-mesh-pipeline-20261129/BUILD-LOG.md` (46.55% / 21.7% winding census, NormalField definition, field-fallback rule; figures re-read at Pax's gate 2026-11-29).

**Applies to.** torogao-meshfit on every generated donor; any tooling reading normals from unoriented generated geometry.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Pax-gated 2026-11-29 from fleet lane D candidates.

---

Provenance: rig-lessons ledger entry L-100 at ledger line 3438 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
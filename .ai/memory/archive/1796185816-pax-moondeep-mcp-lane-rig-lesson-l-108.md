---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-108 (ledger line 3621) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-108
Ledger line: 3621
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

### L-108 — Index-preserving subdivision is a rig succession with a bit-exact transfer proof (2026-11-30)

**Lesson.** A mesh can be re-topologised without re-deriving a single morph if the subdivision preserves indices: keep every original vertex at its index, append edge midpoints in a deterministic order, let unselected faces that share a split edge gain the midpoint (watertight), and fill every per-vertex datum of a new vert — all shape keys, group weights, UV loops, corner colours — by exact barycentric interpolation of its parents. The transfer then admits a mechanical proof, not an argument: original-index data bit-identical across all keys (max deviation 0.0), midpoint data exactly the parent interpolation, evaluated probes (smile corners, pupil, blink) bit-identical, sampled surface deviation at tessellation noise (mean 0.0007 mm), and control binds differing only by flat-shading shimmer (≤ 0.10% px) with twins pixel-equal. On Lana this carried 50 morphs, the full weight paint (leak test bit-identical afterwards) and the clip evidence base onto a 3,505 → 4,919-vert head in one step; the census (joints, morph names/order) came through identical, so the succession is recorded as a substrate change, not a morph change.

**Evidence.** `~/workspace/lana-retopo-20261130/RECORD.md` §Method/§Gates + primo evidence `retopo_build.json`, `probe_transfer.json`, `surface_transfer.json`, `cmp_control_*.json` in the lane tree.

**Applies to.** Any topology upgrade on a rig with a live morph/clip evidence base — all girls; the alternative (re-derive every morph on a new vert set) spends the evidence base for nothing.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana re-topology lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-108 at ledger line 3621 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
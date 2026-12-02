---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-12 (ledger line 2872) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-12
Ledger line: 2872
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

**2026-11-29 — A vertical proportion dial that must move a silhouette landmark is a monotone warp, never a bump.** A z-bump at the waist (amplitude 0.094 H at the centre, smoothstep falloff) moved the waist cross-section up correctly in geometry but the silhouette's waist argmin read only 0.6517 of the 0.6989 target and the profile's narrow row vanished: a bump is non-monotone, so the translated waist row lands inside wider unmoved material at its destination height and the silhouette minimum does not follow. The working form is a strictly increasing warp dz = A·R(u)·(1 − F(u)) (smoothstep rise from the hip line through the waist, smoothstep fall from the waist to the crown): cross-sections keep their order, the waist row stays the profile's unique minimum at its new height, and two fixed-point iterations on A landed the argmin exactly (0.6989). Corollary for any fixed hip + crown: a waist move of Δ arithmetically forces ~Δ absorption above the waist and/or midriff stretch below it — state which, in the record. Field-check every dial field against the actual gate instrument (render + read) before building the dial blocks; the bump failure cost one render round, not a build.

**Applies to.** WaistHeight / HipHeight / Leg_Proportion and any vertical-placement dial in the fleet-standard set, on every rig; any lane authoring fields whose verdict is a silhouette statistic.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/lana-proportion-dials-20261129/tier1/BUILD-LOG-TIER1.md` (field-check rounds r2–r4, mechanism, warp constants); `tier1/scripts/field_tier1.py`, `field_check_tier1.py`.

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-12 at ledger line 2872 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
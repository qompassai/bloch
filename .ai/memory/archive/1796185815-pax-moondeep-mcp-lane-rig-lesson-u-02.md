---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-02 (ledger line 2747) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-02
Ledger line: 2747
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

**2026-11-28 — Finger-gun authoring: after a ~85° arm pitch, child-bone local-x rotations act as world yaw; verify aim on the evaluated mesh, not the tight crop.** On Lana's rung-2 rig the finger-gun aim (RightArm Euler x−85, proven numerically: upper-arm direction (−0.20, −0.97, −0.16), forward = −y) read as "sideways" in the standard tight binder framing — foreshortening plus the forearm's local-x bend swinging it in the frontal plane. The measurements that settled it: pose-bone matrix directions *and* evaluated-mesh vertex centroids per bone (hand centroid (−0.52, −0.51, 1.38), forward of the chest), plus one wide-angle render where the gun shape (thumb up, index extended, three curled) is unambiguous. Authoring corollary: keep forearm/hand pitch small on a fully-raised arm, and judge a pointing gesture from a wide shot + centroids before re-authoring.

**Applies to.** Any large-pitch arm gesture authored in delta-Euler clip space (pointing, waving, reaching) on estate rigs.

origin_lane: NTRanch (ache Lana companion spike) · content_label: sfw

**Evidence.** `~/workspace/ache-lana-ui-20261128/RESULTS.md` (Rule 10 section); clips `lana/companion/finger_gun.t1` freeze `ce7b6617…`; audit `tools/audit_companion_clips.py` PASS.

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-02 at ledger line 2747 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
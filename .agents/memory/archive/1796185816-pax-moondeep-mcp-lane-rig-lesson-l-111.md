---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-111 (ledger line 3657) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-111
Ledger line: 3657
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

### L-111 — A rig extension is proven per-node, never by digest: pose hashes serialize the whole node set (2026-11-30)

**Lesson.** Adding a leaf node to a rig (the hand-segment lane's `a_wrist`/`b_wrist` distal to `a_hand`/`b_hand` on the C1 two-body rig) changes every frame's pose hash and every sequence digest *by construction*, because `Pose::canonical()` serializes all rig nodes — even when the extension is behavior-preserving. Backwards compatibility for a rig extension is therefore claimed and proven in per-node form: (1) the baseline sequence digest reproduced on the *unextended* rig; (2) on the extended rig, every pre-existing node's world translation+rotation **bit-identical** (f32 `to_bits`) at every frame, with the channel absent, flat, and authored (a leaf channel cannot move anything else); (3) the new nodes ride their parents rigidly at rest (world rotation bit-equal to the parent's, origin offset by the rotated rest offset). The enabling condition on the transfer side: a mapped leaf node whose rest local rotation is identity is behavior-preserving by construction, because the Blender transfer composes unmapped bones as parent-desired × rest-local — the same product the evaluator produces for the node at rest (hand-bone transfer error measured 0.000°). Corollary for authoring: one distal node buys *orientation* of everything beyond it, never *shape* — Prima's wrist node pronates the whole hand (99.74°, ~97° of it pronation roll that anatomy puts in the forearm) but cannot curl a single finger; a true index point is a 15-node-per-hand finger extension, measured and named, not faked.

**Evidence.** `~/workspace/hand-segment-20261130/RECORD.md` §§3–6 + `VERDICT-PACK.md`; harness `crates/lumen-engine/tests/dump_poses_v3.rs` on local branch `pax/hand-segment-20261130` @ `a3ce57e` in the C1 worktree (7/7 tests: baseline digest `26cb2426…` reproduced, three bit-identity controls, `LMN-BLD-UNKNOWN-TARGET` refusals both directions); posed measures on Prima's finished rig (hand-vs-forearm axis 2.95° → 0.01°, palm-vs-down 119.0° → 29.7°).

**Applies to.** Any rig node-set change on any rig with frozen clips or pinned digests — hands, ankles, tails, props; and to any future compatibility claim that reaches for a digest first.

origin_lane: qompassai (lumen) · content_label: sfw

**Status.** Recorded — proven on the hand-segment lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-111 at ledger line 3657 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
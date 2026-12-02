---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-89 (ledger line 3231) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-89
Ledger line: 3231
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

### L-89 — Two-rig contact authoring: transform the armature only, set its quaternion, and never trust a single-vert surface target (2026-11-29)

**Lesson.** Four stacked findings from the first measured
two-rig contact lane (Lana + Solenne, hand-on-shoulder loop,
`~/workspace/two-body-proof-20261129/RECORD.md`). (1) **glTF
meshes are parented to their armature**: setting the same object
transform on armature AND meshes double-applies it (π + π =
identity rotation, translations cancel) — the mesh sat at the
origin while joint math placed the rig correctly, and every
mesh-based read silently measured the wrong scene. Transform
the armature only; children follow. (2) **Imported objects are
in QUATERNION rotation mode**: `rotation_euler = π` stores the
value and changes nothing in `matrix_world` — the facing-pair
rotation never applied, and the resulting cross-body reaches
masqueraded as a CCD convergence failure (residuals grew with
distance, the tell). Set `rotation_quaternion`, and verify
`matrix_world`, never the stored euler. (3) **A single max-z
vertex is a discontinuous contact target**: across a sway cycle
the pick jumped between verts 70 mm apart (x −0.158 ↔ −0.228),
and BVH face normals flip on ridge verts (one side read
(0.94, −0.26, 0.20) on a shoulder top). The stable form is a
z²-weighted centroid of the top band with smoothed vertex
normals — binder re-derivation then agrees to 0.006 mm.
(4) **Parity penetration depth is two instruments, not one**:
parity-inside verts split into near-surface (nearest wall
≤ 15 mm — true solid penetration; here the rigid palm's
back-lateral corner against the shoulder ridge, max 14.97 mm,
irreducible without floating the palm ~30 mm) and pocket verts
(nearest wall > 15 mm — fingertip verts in the open concavity
behind the shoulder, parity-inside but in air; renders show
fingers draped on the back slope). Report both bands
separately or the pocket figure (29.99 mm) will be read as
solid sink. With the target frozen as data and an analytic
two-bone solve, contact error measured 0.007 mm mean /
0.012 mm max and loop closure was exact (0.0 mm, all joints,
both rigs) — the authoring ceiling is the rigid palm corner,
not the contact lock.

**Applies to.** Every multi-rig Blender scene (contact,
co-render, retarget staging), every contact-target author,
and every penetration instrument on estate rigs.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/two-body-proof-20261129/RECORD.md`
(attempt history §§1–5, gate table) + `evidence/` (binder and
checker JSONs, attempt logs) + frozen channel data sha256
`23f34cff…`.

**Status.** Recorded.

---

Provenance: rig-lessons ledger entry L-89 at ledger line 3231 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
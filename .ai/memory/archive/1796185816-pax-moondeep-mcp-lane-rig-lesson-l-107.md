---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-107 (ledger line 3609) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-107
Ledger line: 3609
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

### L-107 — Background-mode shape-key edits leave Mesh.vertices stale: work in key space, or the pre-edit geometry answers (2026-11-30)

**Lesson.** A .blend saved after headless (background) shape-key edits can carry mesh-space vertices that differ from the Basis key — on the rung-3 Lana blend, exactly 465 verts (max 6.34 mm) held the PRE-sculpt positions in `Mesh.vertices` while the sculpt lived only in key data. Evaluation, probes, binds and GLB export all read key data, so published gates were unaffected; but any script that selects, measures or subdivides from `me.vertices` silently works on the wrong surface (this lane's preflight selected 912 faces in mesh space where key space has 936, and read the chin ring 2.8 mm low). Rule: on any blend produced by key-editing scripts, treat the Basis KEY as the mesh of record — snapshot, select and measure from `key_blocks['Basis'].data` — and run a mesh-vs-Basis divergence check before trusting mesh-space reads.

**Evidence.** `~/workspace/lana-retopo-20261130/RECORD.md` (discovery + the 465-vert / 6.34 mm measurement, `diag_basis.py` in the lane's primo work dir) on `lana_rung3.blend` sha256 `b21f190b…`.

**Applies to.** Every lane that opens a predecessor's blend and computes from vertex data — sculpt, retopo, census and repair work on all girls.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana re-topology lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-107 at ledger line 3609 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
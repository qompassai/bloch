---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-143 (ledger line 4053) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-143
Ledger line: 4053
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

### L-143 — The empty-morph-accessor defect (L-138) is export-shape-dependent: census accessors on every export (2026-11-30)

**Lesson.** The Lana figure-cure tranche's export (subdivision-baked meshes, shared-vertex smooth export — the exact shape that produced 117 empty morph accessors in the figure tranche) contains **zero** empty accessors in 2,102 (1,666 sparse, every morph target populated), verified by a mechanical accessor census of the shipped GLB. Its `lana_r8_fixed.glb` is the raw export byte-for-byte. The difference from the figure export: the subdivision bake writes evaluated surface positions into every key, so no prim's targets are all-zero in the exporter's encoding. Rule: never assume L-138 applies or doesn't — run the accessor census (count accessors with neither bufferView nor sparse) on every export and record the count; a "fixed" file that is byte-identical to the raw export is evidence the cure was unnecessary, not that it was applied.

**Evidence.** Lana figure-cure tranche, 2026-11-30: RECORD.md figure-cure section (accessor census, twin export from the B blend byte-identical at `7c5668f1…`); primo `~/.local/share/pax/lana-figure-cure-20261130/out/`.

**Applies to.** Every glTF export lane in the estate, and any post-export cure pass whose necessity is asserted rather than measured.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — measured on the cure tranche's export census, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-143 at ledger line 4053 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
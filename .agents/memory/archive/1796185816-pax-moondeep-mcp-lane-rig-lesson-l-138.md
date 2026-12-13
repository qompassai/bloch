---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-138 (ledger line 3981) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-138
Ledger line: 3981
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

### L-138 — Shared-vertex (smooth) exports emit EMPTY morph accessors that the gltf crate rejects (2026-11-30)

**Lesson.** Blender's glTF exporter splits vertices per loop under flat shading and shares them under smooth shading. Under flat shading, loop-split rounding noise gives every morph target at least one nonzero delta (~1e-9), so all-zero targets export as sparse accessors and parse fine. Under smooth/shared-vertex export the same targets are honestly all-zero, and the exporter writes them as **empty accessors — neither bufferView nor sparse** — which the engine's gltf parser rejects ("bufferView: Missing data"). Lana's figure export carried 117 (all Lana_Body targets on small prims). Cure: a deterministic post-export pass that gives each empty accessor an explicit zero-filled bufferView (asserting min/max are zero first); decoded data is unchanged — the GLB census output was byte-identical before and after. Any estate rig that gains shade smoothing or any other vertex-sharing change must expect this encoding step in its export pipeline.

**Evidence.** Lana figure tranche, 2026-11-30: `~/workspace/lana-data-authoring-20261130/RECORD.md` (encoding-cure section; admitted Lip prim target 0 = sparse count 1 of 42 vs figure empty accessor, count 16; fix_empty_accessors.py; census totals F 1.0000 / 18,434 identical pre/post cure).

**Applies to.** Every estate GLB export where shading or vertex sharing changes, and any consumer-side parse failure mentioning missing bufferView data on morph accessors: check for empty accessors before suspecting the data.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana figure lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-138 at ledger line 3981 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
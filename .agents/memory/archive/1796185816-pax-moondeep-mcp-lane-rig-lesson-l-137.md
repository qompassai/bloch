---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-137 (ledger line 3969) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-137
Ledger line: 3969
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

### L-137 — Shape-key writes via kb.data do NOT sync mesh.vertices on Blender 5.3: probe all three buffers (2026-11-30)

**Lesson.** Writing shape-key coordinates with `key_blocks[i].data.foreach_set("co", …)` updates the key-block buffer only; `mesh.vertices` keeps the old positions as a separate, stale buffer. Evaluation (depsgraph, renderer, glTF exporter) follows the **key block**, so an export can be correct while every direct reader of `mesh.vertices` — measurement instruments, centroid probes, census helpers that sample `me.vertices[vi].co` — silently measures the *old* geometry. On the Lana figure build the first probe read the admitted bob (z-min 1.008) on a blend whose evaluated hair already reached 0.676. Cure: after writing key blocks, write the new Basis into `mesh.vertices` as well, and verify with a three-way probe (mesh.vertices / Basis kb.data / evaluated mesh) that all three agree before any measurement is trusted.

**Evidence.** Lana figure tranche, 2026-11-30: `~/workspace/lana-data-authoring-20261130/RECORD.md` (figure-tranche section; probe_buffers.py output: mesh.vertices z-min 1.0079 vs Basis kb.data 0.676 vs evaluated 0.676 on the unsynced build; all three 0.676 after the sync write).

**Applies to.** Any lane that authors geometry by writing shape-key data programmatically (fields, dials, cures) on this Blender build: sync both buffers, probe all three, and treat a measure instrument that reads mesh.vertices as unproven until the probe passes.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana figure lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-137 at ledger line 3969 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
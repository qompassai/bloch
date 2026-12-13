---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-132 (ledger line 3909) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-132
Ledger line: 3909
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

### L-132 — Pixel edits to a packed Blender image are lost on save unless re-packed; save_render is not paint of record (2026-11-30)

**Lesson.** Two image-buffer traps from the P-1 merge bake, both caught only because a buffer hash was taken before and after. (1) A packed image (`packed_file` set, SOURCE FILE) whose pixels are edited via `img.pixels.foreach_set` keeps the edit in-session — a same-session hash read-back shows the new buffer — but `save_as_mainfile` writes the ORIGINAL packed bytes; on reload the edit is gone and renders come back pixel-identical to the pre-edit artefact. The cure is `img.pack()` after the edit, before saving; the proof is a RELOAD hash in a fresh process, never the in-session hash. (2) `img.save_render()` writes the image through the scene's display transform (AgX), shifting every value — the file it produces is a display copy, not the paint of record. A paint-of-record PNG must be dumped from the raw buffer with the sRGB encode done explicitly (the R8 sidecar `.rgba` dumps already work this way). Corollary: a blend whose packed image was re-packed is not byte-twin-stable across save sessions (packed-block placement varies) even when its decoded content is bit-identical — pin such artefacts by file sha + decoded-buffer hash, and prove build determinism at the buffer level.

**Evidence.** P-1 merge lane, 2026-11-30: capstone model census RECORD.md, Appendix P-1 (first bake lost: reloaded atlas hash `6b1b0f06…` = pre-bake; after the `img.pack()` cure: `942f0e1c…` across four independent builds and after reload; save_render copy read (205,71,72) where the buffer's paint reads (250,26,38)).

**Applies to.** Every lane that edits image pixels inside a .blend (atlas bakes, texture cures, SDF repaints) and every stage record that cites a textures/ PNG as paint of record.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the P-1 merge lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-132 at ledger line 3909 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
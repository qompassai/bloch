---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-142 (ledger line 4037) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-142
Ledger line: 4037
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

### L-142 — Byte-backed packed textures: fidelity floors and flat-value gates live in the code domain (2026-11-30)

**Lesson.** Three findings from the hair re-authoring programme's Phase 2 (record: `~/workspace/hair-reauthoring-programme-20261130/PHASE2-RECORD.md`; PLAN.md §14), measured on Prima's rung-6 artefact family, whose Prima_PackedData image is byte-backed end to end:

1. **A canonical gradient baked into a byte-backed packed image plateaus at 1/255 steps, and that — not the authoring geometry — sets the max fidelity error.** The strip-space gradient (K = 61, 8.07-texel strips) measured within-0.02 = 100.00% / off->0.05 = 0.00% against its baseline, but the max error was 0.00216, attained on a plateau at the gradient extreme (rows 0–5 share one texel value: 207/255 stored vs the float ideal 206.54/255), stacking byte rounding on the texel-centre offset. The float-ideal expectation (0.000363) is unattainable on a byte texture at any K, because the gradient is constant across the strip width. Judge such bakes on band fractions; derive any max-error expectation in the stored domain.
2. **Flat-value gates on byte-backed images are exact only as code equality.** Blender's byte→float readback of code 204 is 0.8000000715 (204 × float32(1/255)) — one float32 ulp above literal 0.80 — so a float-equality gate false-fails a perfect artefact whose every cap texel is exactly code 204. The exactness criterion for a flat region on a byte texture is: the code at every sample + one uniform buffer value. (The same readback puts spec 0.50 at a uniform 0.00196 offset — code 128 — which reads as a phantom bias in float stats.)
3. **Compose a new channel law with an admitted texture cure by surgical island-only edit, never by re-running a full packed stage.** The derivative's packed texture is the admitted base's own image with only the HairBase rectangle rewritten in place (persisted via the L-135 incantation, proven by fresh-process reload and census): packed bytes differing outside the island = 0, so the alpha-ownership cure carried untouched by construction. A full stage re-run regenerates the pre-cure bake and would have destroyed the admitted cure while still passing naive ID checks on the edited island.

**Evidence.** Hair programme Phase 2, 2026-11-30: gates.json (gates 4/5/6/10 numbers, both sampling arms), census-hairv3.json (instrument of record: hair 63.63% → 100%, non-hair regions identical to admission), primo `~/.local/share/pax/hair-phase2-20261130/` (artefact, scripts, evidence).

**Applies to.** Every lane that bakes or gates a packed/byte texture (Prima and every girl on the template), any fidelity gate written against float ideals, and any derivative that must compose with an already-admitted texture state.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — measured on the Phase 2 gate battery, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-142 at ledger line 4037 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
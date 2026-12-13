---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-151 (ledger line 4175) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-151
Ledger line: 4175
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

## L-151 — Gradient magnitude cannot measure sharpness; gradient energy can (2026-12-01)

A stated edge measure must be able to separate the cases it claims to separate. Mean |Δ| across an edge sums the total transition identically whether the transition happens in one pixel or is blurred over four — total variation is spread-invariant, so a "crispness" gate built on it passes blurred and crisp renders alike. Mean squared Δ (gradient energy) separates them by construction: the same transition spread over k pixels carries ~1/k the energy. Proven in the lumen-vector resolution-pair control (2026-12-01): native vs bilinear-upscaled renders are indistinguishable by magnitude and ≈2.7× apart by energy on the test drawing (≈5.1× on the trial character at 1080p). Applies to: any verdict-pack or gate measure over rendered frames — check the measure against a deliberately degraded control before trusting its PASS.

origin_lane: qompassai (lumen) · content_label: sfw

**Status.** Recorded 2026-12-01 — vector-medium lane (OpenToonz walk Item 2); evidence: crates/lumen-vector/tests/render.rs `resolution_pair_keeps_edges_crisp` + ITEM2-RECORD.md trial numbers.

---

Provenance: rig-lessons ledger entry L-151 at ledger line 4175 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
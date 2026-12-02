---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry U-07 (ledger line 2807) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-07
Ledger line: 2807
Classification: SFW transferable mechanism, RECLASSIFIED from the
ledger's recorded nsfw label by Owner ruling (tap, 2026-12-02
06:38 PT) on W11 dossier evidence (EXTRACTABLE at the gate).
Origin lane: ntranch/moondeep-rig-programme
Content label: sfw
Migration: GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping
M-5 follow-on via W11 dossiers; gated path memory_propose -> memory_promote.
Note: the text below is the W11 dossier's proposed extract,
reproduced verbatim. The original ledger entry remains of record
in the ledger under its recorded label; this extract is what the
Owner's ruling reclassifies. This header is migration provenance only.
Corrections and addenda travel with their entries (Rule 13).
---

Fluid-simulation / procedural-scene trial lessons (two engines
compared). (1) Guarded optional-parameter sets are a silent-failure
class in node APIs: a parameter accessed through the wrong handle
type returns None, a guarded set silently no-ops, and the trial
simulated against a 1.0 m collider instead of the specified 0.34 m,
producing plausible counts and hashes while the flow was blocked by
the invisible collider. Only a contact metric against a known-bad
control plus first-hand stills exposed it. Rule: after building any
procedural scene, assert the resulting geometry bounding boxes
against spec — never trust parameter values. (2) Bake path is
manifest data: one cache mode does not persist bake output (files
appear only when frames are stepped) while another persists
everything, and the two paths yield geometrically different,
individually self-consistent surfaces for the same shot. Cache
type, seed, solver identity/version, and the full parameter set
belong in every shot manifest. (3) Geometry freeze ≠ file freeze,
on both engines: rebakes reproduce surface geometry identically
(ordered and sorted per-frame hashes equal) while cache file bytes
differ — artefact-level freeze (ship the cache files bit-frozen; a
rebake is a new artefact) is the strongest honest determinism rule.
(4) A contact metric needs a known-bad control: surface vertices
within a fixed radius of the animated obstacle's centre, run on a
known-bad cache (reads 0), is a cheap mechanical aiming/deflection
gate for any future fluid shot. (5) A limited licence tier may
refuse a interchange export (Alembic) — the fallback path is
geometry sequences, and the receiving importer may keep the source
axis convention verbatim: the frame conversion is a manual vertex
swap verified by a centroid assert.

---

Provenance: rig-lessons ledger entry U-07 at ledger line 2807 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
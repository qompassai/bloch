---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-163 (ledger line 4303) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-163
Ledger line: 4303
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

Authoring-side presentation flags do not cross glTF; the consuming
renderer needs its own contracts. Three measured cases from
rendering one admitted pin in a second renderer. (1) `hide_render`
has no glTF carrier — twelve hair guide meshes exported as ordinary
meshes and occluded the face; the durable fix is a name contract on
the consuming side (a `Guide` name segment = construction geometry,
hidden by default, printed, overridable), not an asset edit. (2) A
mesh authored inside-out (winding and normals inverted together;
measured agreement 1.000, closure 1.000, signed volume negative)
looks correct in the authoring tool because double-sided materials
flip the shading normal per fragment, but an engine whose facing
contract is winding shades its whole visible surface as back faces;
the cure is loader-side orientation normalisation gated on decisive
evidence only (self-consistent winding + negative volume + closure
≥ 0.9), which provably abstains on open shells and on deliberately
reversed winding. (3) "Vertex paint carries the colour" is a
per-asset convention, not a law: one fixture's paint literally
equals its material factors, while pipeline pins carry
constant-white paint with the colour in the factors — a backend
that drops the factor whenever paint exists renders the pins'
garments white. Measure the paint (constant-white vs
coloured/varying) and key the factor rule on the measurement.
General form: before rendering any newly admitted asset in a second
renderer, census the presentation conventions the asset actually
uses (visibility, orientation, colour carriage) against the
renderer's contracts — the asset will not tell you where they
diverge; a control render against the authoring renderer's own read
will.

---

Provenance: rig-lessons ledger entry L-163 at ledger line 4303 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-162 (ledger line 4293) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-162
Ledger line: 4293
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

Heights beyond a parametric chassis's authored range: bake at the
ceiling, post-scale uniformly, verify the bake first. The chassis
height multiplier is authored over a bounded range (measured
0.94–1.075, i.e. 1.557–1.780 m on a 1.6721 m chassis); a spec height
of 1.82 m sits outside it. The honest route: bake at the range
ceiling, run composition verify on the bake (it checks the bake's
own height factor — post-scaling first would void the identity),
then apply a uniform post-scale P as a separate recorded step —
mesh vertex data including every shape key ×P, object locations
×P, armature object scale ×P — and verify the produced artefact by
read-backs (measured: P = 1.0125124; height 1.81996 vs 1.82 target;
ring measurements on spec to 0.0003 cm). Two headless traps rode
along: `bpy.ops.pose.*` polls fail in background mode (reset pose
bones by writing rotation_quaternion/location/scale directly), and
a script's mode word after `--` occupies an argv slot (slice past
it, or the script opens a file named after the mode).

---

Provenance: rig-lessons ledger entry L-162 at ledger line 4293 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
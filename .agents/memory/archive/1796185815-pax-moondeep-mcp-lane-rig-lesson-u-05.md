---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-05 (ledger line 2783) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-05
Ledger line: 2783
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

**2026-11-28 — Census instances, not DLL class presence, decide what a Unity build uses; moc3 v5 parameter ranges are readable and prefab-verifiable.** From the WaterRing F-C structural census. (1) Live2D.Cubism.dll ships the whole SDK in every build — MonoScript class lists showed CubismPhysicsRig, expression and breath classes present, yet the build instantiates ZERO physics rigs, has all 12 expression controllers carrying null lists, and no breath/blink/look controllers: its secondary motion is entirely clip-authored. Any "does this title use physics/expressions" question is answered by MonoBehaviour *instance* census, never by DLL contents. (2) moc3 v5 carries no header count table; its parameters section is parallel arrays (ids 64B×n | max | min | default, f32×n) with each float array starting at the next 64-byte boundary, locatable by the ParamAngleX/ParamEyeLOpen anchor signature (−30/0, 30/1, 0/1) and verifiable three ways: id set vs raw scan, count vs component census, and defaults byte-equal to the prefabs' CubismParameter Values (822/822 on this build). A title's full ScalarParameter binding table (id/min/max/default) is therefore recoverable from the raw assets files alone, with the rung census as its verifier.

**Applies to.** Any future Cubism/Unity RE census (fathom annex work, C-6-class titles); any rig-binding work that needs parameter ranges from a held reference build.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/study-corpus-harvest-20261128/WATERRING-STRUCTURAL.md` + `waterring-parameters.json` + `moc3_params.py`; rung artifacts on primo at `~/.local/share/pax/assetripper-r1-20261110/{census,exports,payloads}/waterring-zzz*`.

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-05 at ledger line 2783 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
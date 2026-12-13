---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-68 (ledger line 2190) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-68
Ledger line: 2190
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

### L-68 — A pose state machine is a scene state machine: author scene state and game state as one machine (2026-11-27)

**Lesson.** In The Censor's scene layer, the Spine panel's pose
states (Normal → High → HighEnd) are not a presentation layer
synchronised with the game — they ARE the game state: the
HighEnd transition handler is where climax exp, act-type
counters, and the egg state machine fire, and the config panel's
post-climax handler is where heroine level-ups route. The
portable law for MoonDeep's Route C scenes: a scene's escalation
states and its bookkeeping (Ledger writes, track/fixation
changes, gallery unlocks) are one state machine owned by the
sequencer — a scene authored as "clips plus a separate script
that watches them" reintroduces the synchronisation defect this
shape exists to avoid. The proof obligation follows: the scene
gate exercises every state transition and counts the bookkeeping
hook firing exactly once per climax transition.

**Evidence.** Censor adaptation study 1 of 3 —
`~/workspace/moondeep-scene-adaptation-20261127/ADAPT-CENSOR.md`
§§2.1–2.2, 4; mechanism measured in the Censor decompile study
(primo `~/.local/share/pax/censor-build-20261123/STUDY-NOTES.md`
§§5.11, 3.7, 5.2: `HSpinePanelUI` pose machine +
`HandleDataWhenHighEnd`; `HPanelUI` post-climax handler →
`GirlDataHelper.OnHighEnd`). Caveat carried with the evidence:
the decompile tree those notes cite (`evidence/decompile/`,
560 `.cs`) was absent from its recorded home at study time —
the claim stands on the frozen, hash-listed notes and cannot
currently be re-verified against the `.cs` sources (ADAPT-CENSOR
§1.3).

**Applies to.** MoonDeep scene authoring on Route C (fixation
stagings, boss deepenings, vignettes); any estate scene system
where animation state carries progression writes.

**Status.** Recorded — pending adoption into the Descent
playback/scene sequencer design.

---

Provenance: rig-lessons ledger entry L-68 at ledger line 2190 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
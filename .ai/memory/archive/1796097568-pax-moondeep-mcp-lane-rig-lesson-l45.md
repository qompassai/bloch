---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-45 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-45 — A bind that does not record its rendered frames makes its comparisons unrecoverable; and the proof sampler holds every channel's final segment (2026-11-27)

Rung 1's band binds were rendered at per-band crest frames (the
tranche calibration's picks) that no record kept. Rung 2's first
comparison at the binder's default frame produced large false
diffs on 7 of 8 bands — indistinguishable from a real rig change
until a pixel-identity scan recovered the frames (building 44,
afterglow/light_pleasure 48, near_orgasm/squirt_event 44, orgasm
40, overstimulation 38, composed 36), after which all eight bands
compared pixel-identical. Recovery was possible only because the
renders are deterministic. Rule: every bind report records the
frame number of every render it makes, crest frames included —
a render without its frame is evidence without a label. Found in
the same pass, flagged for the format lane rather than fixed
unilaterally: the Blender proof sampler (and the tranche's Python
evaluator) reads the segment-END key's interp as the segment
mode, and the format's last key is always `step`, so each
channel's final segment evaluates as a hold at its start value,
snapping at the loop point. It is identical across all binds to
date (comparisons unaffected), but whether it matches the Rust
H1 evaluator's semantics is the format lane's call.

**Applies to.** All future bind lanes (record frames), and the
hand-animation format lane (adjudicate final-segment semantics).

**Status.** Recorded — frames recovered and banked in the rung-2
record §6; sampler semantics referred to the format lane.

---

Provenance: rig-lessons ledger L-45 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
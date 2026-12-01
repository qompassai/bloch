---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-48 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-48 — Frame-0 displacement validation cannot see a zone defect: the bind check that catches placement defects is the mid-frame twin face crop (2026-11-27)

**Lesson.** The MoonDeep lanes' frozen-clip binds were validated at
build time by frame-0 displacement (mean/max) — and passed. The
shipped rigs' LIP zones were nevertheless empty or partial, and when
the cure tranche re-bound the same clips and pixel-compared the twin
frames, the shipped mid-frames showed the driven mouth channels
rendering as **displaced lip shards across the mid-face**: frame 0 is
a near-neutral pose where the face channels barely move, so a
displacement check at frame 0 is blind to where the morph deltas
live. On the cured rigs the identical clip data renders a coherent
mouth, with cured-vs-shipped pixel diffs confined to the face bbox on
every frame (0.31–0.45% of pixels; body/hair/outfit identical). A
bind gate that never looks at a driven mid-frame face cannot certify
a face.

**Applies to.** Every bind/proof lane on any fleet: alongside f0
displacement, render and eye-check (or pixel-compare against a known
good twin) at least one mid-clip frame where the face channels are
driven, cropped to the face at judging size. Displacement numbers
certify the skeleton; only the driven frame certifies the zones.

**Status.** Recorded — moondeep-lip-cure-20261127, RECORD §6.

---

Provenance: rig-lessons ledger L-48 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-33 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-33 — Sampler endpoint exactness: return the key at key frames

**Fact.** An offset sampler that interpolates at u=1.0 instead of
returning the key value exactly breaks loop closure at the 1e-6
level (T1-3's first build: closure 1e-6 on prop:curve:rotation,
everything else exact). The format's closure gate is exactly 0.0;
samplers used to BUILD keys must special-case key frames.

**Evidence.** LANA-TRANCHE-1 builder history — cured in
`work/build_acts.py`'s hips-offset sampler; final set closes at
exactly 0.0 ×3 (evaldrv).

**Applies to.** Any code that samples one channel to author another
(offset props, retargeting, tier derivation).

**Status.** Adopted.

---

Provenance: rig-lessons ledger L-33 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
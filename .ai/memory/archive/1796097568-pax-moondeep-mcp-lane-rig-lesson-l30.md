---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-30 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-30 — Bind hips translation against the clip-space rest, not the clip's frame 0

**Fact.** The proof binder's delta-from-frame-0 hips binding silently
assumes the clip's frame 0 sits at the rig rest. Reaction clips
satisfy that by construction; act clips author ABSOLUTE stage heights
(sitting 0.74, supine 0.62), and delta-from-f0 floated both figures at
standing height (~0.2–0.4 m too high, intersecting nothing and
contacting nothing). Binding against the shared clip-space rest
(0, 0.98, 0) is identical for the reaction clips and correct for
absolute-authored ones.

**Evidence.** LANA-TRANCHE-1 first act3 bind (both figures floating;
probe: partner Hips pb.matrix z 0.94 at authored 0.60) vs the
re-bind after the anchor fix (figures seated/on the bed, contact
reads correct) — `~/workspace/lana-tranche1-20261127/renders/act3/`.

**Applies to.** Any binder or runtime that consumes both
register clips (f0 == rest) and staged clips (absolute heights).

**Status.** Adopted in this tranche's binder; the convention is
stated in the binder's source at the anchor.

---

Provenance: rig-lessons ledger L-30 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
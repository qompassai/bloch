---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-34 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-34 — Literal bands index a frame the scaled loft doesn't have: census zones before trusting a morph

**Fact.** The fleet builder authors head literals (nose, chin, lip
bands, teeth, forehead) in the RAW frame while the loft geometry is
z-scaled (Lana ZS = 1.0119). Worse, the loft places verts only at
section rings, and the lip band [1.5065, 1.5225] contains no ring at
any ZS — so the shipped Lana rig had **0 LIP verts**: every mouth
morph at scale 1.0 landed on nothing (only MOUTH_IN's 13 verts and
TEETH's 8 moved), and lid zones were nearly empty (LID_U 2, LID_L 4
per side). This was the mechanism under tranche 1's D1 "red dash
mouth / pale mask". The offset error scales with |ZS−1|: Piper
shares Lana's shift; Vivienne/Sloane sit at ZS = 1.0. Cure: derive
zones from the artefact's own section rings (the rings bracketing
the feature carry it), and scale head literals by ZS.

**Evidence.** `~/workspace/lana-rung1-20261127/RECORD.md` §2 (zone
census before/after: LIP 0→6, LID_U 2→16/side); rung builder
`build/build_character_rung1.py` zone derivation in `build_head`.

**Applies to.** Every girl on the fleet builder, before any morph
verdict: a morph's name is never evidence (Rule 10), and neither is
its delta table — census the zone population it lands on.

**Status.** Adopted (Lana rung 1); fleet census for the other girls
is owed before their next face verdict.

---

### Addendum to L-34 (2026-11-27, fleet census) — the cause is ring-vs-band placement; ZS only modulates it

**Correction.** L-34 above says the offset error "scales with
|ZS−1|". The fleet census (below, L-40) measured all 24 Fleet-A
rigs: with the shared template head sections, the rings
bracketing the mouth sit at raw z 1.505 / 1.528 and the raw LIP
band [1.5065, 1.5225] falls **between** them — LIP is empty even
at ZS = 1.0000 (Vivienne, Sloane, both LIP 0). ZS determines only
whether a shifted ring accidentally lands in the band (Katya,
ZS 1.0238, catches both rings and is the fleet's only full LIP;
nine rigs catch one ring, LIP 3–4; fourteen catch none). The
frame-mismatch half of L-34 stands (literals are raw-frame; the
cure still scales them), but the emptiness itself is a
**ring-placement** defect in the shared template, present at
every ZS. Any future statement of this defect cites the census,
not the |ZS−1| scaling.

**Evidence.** `~/workspace/fleet-zone-census-20261127/RECORD.md`
+ `census_results.json` (instrument calibrated to reproduce the
rung-1 lane's Lana numbers exactly: LIP 0, LID_U 2/side,
LID_L 4/side, expected LIP 6).

**Applies to.** Every Fleet-A rig; the L-34 cure pattern is
unchanged.

**Status.** Recorded; L-34's mechanism sentence narrowed by
this addendum per Rule 13.

---

Provenance: rig-lessons ledger L-34 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
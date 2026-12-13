---
origin_lane: g9-corrector-charter-20261212
content_label: sfw
---

# A corrector step keyed to a proxy will destroy a declared relation it was not keyed to (2026-12-12)

The G-9 contact corrector's Form-2 root step was keyed to the
saturated 0.030 m embrace depth: every frame got the same push,
including the declared approach beats (the scene's authored
landing points). The Rapier flip-free bake landed all three
beats in band presolve; the corrector's own postsolve then
re-broke every one (0.168/0.118/0.091 presolve became
0.194/0.146/0.116 postsolve against a +/-10 mm band).

The charter that fixed it has three parts, in order: project
the coarse step against the declared relation's band (bisect
the step's scale so the stepped beat stays in the envelope);
restore the fine step (the neck lean) against the relation's
declared target instead of the presolve value; settle the
residual with a bounded root-axis servo whose allowed
deviation is min(band, presolve deviation) — postsolve may
not be worse than presolve at a declared beat, and may not
leave the band. Result on the gate case: B1 FAIL -> PASS
(0.1678 / 0.1176 / 0.0897, all in band, none worse than
presolve), regression set A2-A6 / B3 / B5 unchanged, crate
suite 422/3 identical to baseline.

Two negative results banked with it: (1) the lean alone
cannot settle a beat in this staging — its swing restores a
distance, and where the geometry gives the swing no leverage
the shortfall must be taken up by the root, not by more
swing; (2) replacing the incumbent cap swing with a scan that
optimises anchor-distance error alone regressed mesh
interpenetration scene-wide (A1 109k -> 261k unexplained):
the incumbent heuristic carried load the single metric did
not see. A mechanism change is gated on the whole criteria
set, never on the one number it was designed to move.

Evidence: ~/workspace/animation-gap-g9-solver-20261211/RECORD.md
section 11 (charter spike, 2026-12-12); branch
pax/g9-corrector-charter-20261212, corrector file sha256
061d3d2d... (uncommitted working tree; landing is an Owner
act).

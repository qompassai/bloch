---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-01 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-01 — The centroid battery instrument is damped by construction on blended rigs

**Lesson.** The A10.1 battery's centroid instrument (direction
between dominant-vertex-group centroids) under-reads flexion on
any weight-blended rig by construction: verts near a joint are
blended toward the parent bone, pulling the group's centroid and
shrinking the measured angle. It read hip flexion at 64.89°
against a skeletal 90.00°, shoulder 120.23° against 165.00°.
Report it for transparency; never gate on it. The skeletal
instrument (bone directions on the re-imported export) is
primary; mesh-distal is secondary.

**Evidence.** Lana rig lane — `~/workspace/lana-rig-20261127/RECORD.md`
§Gates, A10.1 table (all five poses, three instruments side by
side; skeletal within ±2° on every pose, centroid low on all).

**Applies to.** Every A10.1 bend battery, every rig.

**Status.** Adopted-into the Lana lane's retained instrument
(`build/measure_battery.py`); recorded — pending adoption into
the battery's standing text.

---

Provenance: rig-lessons ledger L-01 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-02 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-02 — A template's natural rest bend masquerades as a battery shortfall

**Lesson.** The Fleet-A template's rest pose is not straight:
elbow rest included angle 171.68°, knee 168.91°. Measuring
flexion as deviation-from-rest against a straight-rest target
fabricates a ~7° shortfall that does not exist. Flexion must be
reported anatomically — 180° − posed included angle — with the
rest included angles measured and stated per joint.

**Evidence.** Lana rig lane — `~/workspace/lana-rig-20261127/RECORD.md`
§Gates (first instrument pair read elbow/knee ~7° low before the
rest-bend cause was isolated; corrected reads: elbow 111.09°,
knee 99.35° skeletal).

**Applies to.** Every battery run on a rig whose rest pose is
not verified straight — assume all of them until measured.

**Status.** Adopted-into the Lana lane's battery instrument;
recorded — pending adoption fleet-wide. **[2026-11-30: the
gating half of the convention this entry installed is superseded
by the Owner's rotation-from-rest ruling — flexion is still
*reported* anatomically, as a diagnostic; the gate now reads
rotation-from-rest. See L-101.]**

---

Provenance: rig-lessons ledger L-02 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-03 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-03 — Gate on a fixed mask population taken from the base artefact

**Lesson.** When a fix intentionally changes the property an
instrument's mask selects on (luminance, saturation), the mask
rejects the improved output and the measured sample silently
stops being the thing under test. Prima's hair instrument mask
(L > 148, RGB spread < 46) fell to 37,354 px — 22% of baseline —
on the improved candidate. Gate values must be reported on the
**fixed mask population of the base artefact** (same geometry,
pose, framing), with own-mask values kept as diagnostics only.

**Evidence.** Prima hair data pass — `~/workspace/prima-hair-datapass-20261126/RECORD.md`
§5 (fixed painted-candidate mask, 168,172 px, used for the full
v1–v10 gate series; own-mask series filed separately).

**Applies to.** Every image-metric gate whose mask is defined
by the metric's own property — hair, face-state, toon proof
packs, any threshold-selected population.

**Status.** Recorded — pending adoption into the gate
instruments that select by threshold.

---

Provenance: rig-lessons ledger L-03 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-04 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-04 — Identify which term carries the metric before tuning data

**Lesson.** Prima's highlight centroid would not move under any
data change inside the pass's scope (floor 0.571 vs the
0.30–0.45 band across ten builds) because the back view's
brightness is carried by the graph's **flat** terms — an ambient
term with no directional dependence and a wrap-mapped fill —
acting on the outer shells. A metric carried by flat terms is
only movable by a graph-level shaped term (the cure: a
height-shaped lift on the ambient/fill outputs, centroid 0.432,
all eight gates holding). Before iterating data against a stuck
metric, decompose the artefact and name the term that carries
it.

**Evidence.** Prima hair data pass §5 + lift pass —
`~/workspace/prima-hair-datapass-20261126/RECORD.md`,
`~/workspace/prima-hair-datapass-20261126/LIFT-RECORD.md` §2–§3
(v1–v10 data series flat at ≥0.571; lift v6 0.432 ✓; the
centroid↔silhouette tradeoff mapped build by build).

**Applies to.** Shader-graph and texture-data work on any
character artefact; any gate metric that refuses to move.

**Status.** Recorded — pending adoption.

---

---

Provenance: rig-lessons ledger L-04 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-05 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-05 — Face UVs live in a V+6 tile: toon samplers must REPEAT, not CLAMP

**Lesson.** Prima's face UVs (and the rung-6 chassis's) sit in
an integral **V+6 tile** of the packed atlas. The engine's toon
samplers were `CLAMP_TO_EDGE`, which pinned every face read to
the atlas edge row — the face sampled one edge line regardless
of the parameter vector. The cure is sampler wrap: toon
samplers are now **REPEAT** (`backend/vulkan.rs`); the proving
suites stayed green after the change.

**Evidence.** Toon-layer rung-1 census, finding F3 —
`~/workspace/torogao-toon-layer-20261127/RECORD.md` (Deliverable
1; cure in commit `96b6a11` on `pax/toon-layer-20261127`;
toon_proving 1/1 and gapfix_proving 2/2 re-run green after the
sampler change).

**Applies to.** torogao-render3d toon sampling; every character
export whose UVs tile outside [0,1] — assume the canonical-base
family until censused otherwise.

**Status.** **ADOPT ESTATE-WIDE** — cured in the toon layer;
pending the artefact programme for any other sampler of the
same atlases.

---

Provenance: rig-lessons ledger L-05 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-06 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-06 — The estate `.rgba` extraction is V-inverted vs engine sampling; the face-SDF route was dead in every engine render

**Lesson.** The Blender-buffer-order `.rgba` extraction the
estate uses is **row-flipped** against how the engine samples
the same texture. Consequence: the face-SDF route (blush, nose,
lip shading) has been dead in **every engine render of a real
model to date**, including the R8 bundle evidence frames — they
were rendered with the route dead. The synthetic proving
fixture is engine-native and unaffected, which is why the
suites never caught it. Measured on Prima's fixture: the blush
probe pair was pixel-identical before the row flip and
separates after; the cheek-vertex mask hit-rate after the flip
matches the painted blobs (17.5% at G>100, forehead 0). Any
Blender-extracted fixture must carry **engine-order rows**;
the convention is written into the lane fixture's
`fixture/manifest.json`.

**Evidence.** Toon-layer rung-1 census, finding F4 —
`~/workspace/torogao-toon-layer-20261127/RECORD.md`
(Deliverables 1–2; probe-pair measurements as above).

**Applies to.** Every Blender→engine texture path (canonical
base, Fleet-A exports, R8 bundle); every past engine render of
a real model is suspect on the face-SDF route specifically.

**Status.** **ADOPT ESTATE-WIDE** — convention recorded in the
rung-1 fixture; pending the artefact programme. R8 bundle
evidence frames predate the correction and must be re-read
with this entry in hand.

---

Provenance: rig-lessons ledger L-06 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-07 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-07 — Texture-row identity is proven by an isolation render, not by an index from another tool

**Lesson.** The hair diagnosis numbered the ramp's rows in PIL
order; Blender's `bpy` row order differs, and the hair row is
**bpy row 2** (Combine Y = 0.078125, the row's centre), not
row 0. The diagnosis's floor ratio was therefore wrong (0.46
claimed; actual floor (93, 92, 97) vs ceiling (245, 242, 255)
= 0.38) even though its mechanism conclusion survived. The
decisive instrument is an isolation render: zero all rows but
one, render, see what samples it. Never author against a row,
band, or channel identified only by another tool's indexing.

**Evidence.** Prima hair data pass, correction C1 —
`~/workspace/prima-hair-datapass-20261126/RECORD.md` §4
(row test + full ramp-row census: rows 0/1/3–8 belong to
skin/face/dress/eyes; row 2 is sampled by Hair and HairPainted
only).

**Applies to.** Every packed-atlas / ramp / data-texture edit
on any character; any cross-tool (PIL ↔ bpy ↔ engine) index
claim.

**Status.** Recorded — pending adoption.

---

Provenance: rig-lessons ledger L-07 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-08 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-08 — A rig's rest pose is built from inverse bind matrices, never from GLB node transforms

**Lesson.** `prima-rung6.glb`'s node world transforms disagree
with its inverse bind matrices by up to **~1.9 cm** on arm and
foot joints — the nodes carry a posed offset, and Blender's
importer agrees with the IBMs. A canonical rig definition built
from node transforms bakes that offset into every retarget.
Build rest poses from the IBMs (the mocap lane's committed
`build_canonical162.py` does); the hierarchy identity hash is
over joint names/hierarchy and is unaffected (`a570e608…`).

**Evidence.** Mocap pipeline lane — `~/workspace/mocap-pipeline-20261127/RECORD.md`
§Phase 2, defect 1 (first canonical162.json built from node
transforms, rebuilt from IBMs).

**Applies to.** Canonical-base programme, mocap retargeting,
any GLB-derived rig definition or rest-pose calibration.

**Status.** Adopted-into the mocap pipeline
(`tools/mocap/retarget/build_canonical162.py`); recorded —
pending adoption by the canonical-base programme.

---

Provenance: rig-lessons ledger L-08 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-09 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-09 — MediaPipe world landmarks are y-down: convert at ingest, as a named step

**Lesson.** MediaPipe's world-landmark frame is **y-down**.
Fed raw into cross-product construction frames it mirrors
every frame — a constant whole-body error (end-to-end error
68.4 cm before the conversion, 22.4 cm after, i.e. down to the
estimator's own noise floor). The y-down → y-up conversion is
a named step at ingest (`estimate.py`), never an implicit
assumption inside the solver.

**Evidence.** Mocap pipeline lane — `~/workspace/mocap-pipeline-20261127/RECORD.md`
§Phase 2, defect 2 + §Phase 3(a) error decomposition.

**Applies to.** The mocap pipeline; any future estimator
ingest (each new estimator's world-frame handedness is an
ingest-time census item, per this entry's pattern).

**Status.** Adopted-into the mocap pipeline.

---

---

Provenance: rig-lessons ledger L-09 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-10 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-10 — Blender bone heat fails silently on fleet-class meshes: verify coverage, fall back deterministically

**Lesson.** Blender's bone-heat weighting **warns and returns
success** while weighting **0 of 110,594 vertices** on the
Kaisa mesh. Any route that trusts the return code ships an
unweighted mesh. The spike's discipline: verify weight
coverage after the solve (0 zero-weight verts required), and
on failure fall back to deterministic proximity weights
(inverse-square distance to bone segments, top-4 influences,
normalised) — which weighted every vertex. The Fleet-A
parametric builder avoids the question entirely (analytic
z-band weights by construction; arm→belly leak 0.0% on all
seven girls under the same check).

**Evidence.** Autorig spike — `~/workspace/autorig-20261127/SPIKE.md`
§2–§3 (heat attempt 2.9 s, coverage 0/110,594; proximity
fallback 0 zero-weight, 0 over-4-influence); leak comparison in
`~/workspace/lana-rig-20261127/RECORD.md` §Gates.

**Applies to.** Canonical-fit autorig; any Blender weighting
step on any estate mesh.

**Status.** Adopted-into the canonical-fit spike; recorded —
pending adoption into the autorig build (F-rungs).

---

Provenance: rig-lessons ledger L-10 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-11 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-11 — The weight-quality rung is geodesic assignment + joint sharpening + region masks (the F1 definition)

**Lesson.** Raw proximity weights are too soft across joints
(battery under-rotation 5–9°: elbow −5.0°, knee −8.8°, hip
−8.5°, shoulder −4.6°) and bleed where limbs touch the body
(arm→belly leak 2.65% — an A10.1 FAIL). The fix is defined,
not yet built, as canonical-fit rung **F1**: (i) geodesic-aware
assignment — distance through the mesh, not through air;
(ii) joint sharpening — renormalisation biased to the nearest
segment until under-rotation ≤ 2°; (iii) region masks as hard
constraints, so the named leak is impossible by construction
rather than tuned away. Gate: battery PASS on the spike mesh —
leak 0.0% by the mask definition, all five angles within ±2°.

**Evidence.** Autorig spike — `~/workspace/autorig-20261127/SPIKE.md`
§§Results, F1 (gate stated in the rung definition).

**Applies to.** Canonical-fit autorig (its F1 rung); any
future proximity/geodesic weighting route. Not applicable to
the Fleet-A builder (analytic weights, L-10).

**Status.** Recorded — rung scoped, unbuilt.

---

Provenance: rig-lessons ledger L-11 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-12 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-12 — Full-scene AO bake blackouts interleaved shell constructions

**Lesson.** Prima's hair is interleaved shells 2–5 mm apart; a
typical lock surface's normal hemisphere is ~99% covered by a
sibling shell or a guide (two instruments agree: Cycles bake
and `scene.ray_cast` hemisphere probes). A naive full-scene AO
bake therefore renders the mass near-black (build v1: fixed-mask
p50 58.4, silhouette −19.0). The working policy is two-term:
per-object sibling-group AO (self + construction layer-group +
non-hair scene; covering shells and guide objects excluded),
plus full-scene AO used only compressed (0.80 + 0.20·A_full),
plus explicitly authored form terms (tube-edge falloff,
root→tip gradient) for the view-independent component a bake
cannot produce.

**Evidence.** Prima hair data pass, correction C3 + §3.3 —
`~/workspace/prima-hair-datapass-20261126/RECORD.md`
(73/73 hair objects baked under the two-term policy, zero
failures; gate series v1 blackout → v10 all-structure pass).

**Applies to.** Hair and layered-cloth bakes on any character
built from interleaved shells; any AO bake whose occluder set
has not been thought about.

**Status.** Adopted-into the Prima hair build
(`scripts/build_datapass.py`); recorded — pending adoption by
future hair/cloth passes.

---

---

Provenance: rig-lessons ledger L-12 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-13 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-13 — Builder extensions are spec-gated, with defaults that preserve every existing girl

**Lesson.** Extending the shared Fleet-A builder for one girl
is done as surgical, spec-gated changes whose defaults
reproduce the existing girls byte-for-behaviour: Lana's build
added (1) a bodice floor reading `g.get("bottom", 0.955)` —
the default is the fleet's existing floor — and (2) a
`g["shorts"]` pelvis-shell loft that exists only when the spec
asks for it. One girl's garment never becomes another girl's
surprise. The patched builder ships beside the record
(`build/build_character_lana.py`) so the gate is re-runnable.

**Evidence.** Lana rig lane — `~/workspace/lana-rig-20261127/RECORD.md`
§Build (two extensions, defaults stated; rebuild clean,
`BUILD OK {verts: 3182, faces: 4386} bones 54`).

**Applies to.** The Fleet-A parametric builder; any shared
builder/spec system in the estate.

**Status.** Adopted-into the Fleet-A builder pattern.

---

Provenance: rig-lessons ledger L-13 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-14 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-14 — Freckles are geometry, and the signature is countable; the feature needs its palette entry

**Lesson.** On the Fleet-A builder, freckles are mesh geometry,
not texture: a freckled girl's body census is a measurable
identity signature (Lana: 3,182 verts / 4,386 faces — identical
counts to Piper, the fleet's other freckled girl). Two
corollaries: (i) a Step 0 census can verify the freckle feature
from counts alone; (ii) the feature requires a `Freckle`
palette entry in the spec — Lana's first build died with
`KeyError: 'Freckle'` because her spec was derived from
Sloane's (no entry) rather than Piper's (entry present,
`[0.55, 0.30, 0.16, 1]` redhead tone used). Derive a spec from
the fleet member who carries the features being enabled.

**Evidence.** Lana rig lane — `~/workspace/lana-rig-20261127/RECORD.md`
§§Deliverables, Build, Gates (Step 0 table).

**Applies to.** Fleet-A builder specs; Step 0 censuses of any
girl with geometry-carried features.

**Status.** Adopted-into the Lana build; recorded — pending
adoption into spec-authoring practice.

---

Provenance: rig-lessons ledger L-14 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-15 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-15 — When the ingest gate's binary tree is gone, a structural GLB census substitutes — flagged, not silent

**Lesson.** The fleet's torogao-ingest gate (gate c) could not
run for Lana: its baseline binary tree
(`torogao-baseline-9c9601c`) no longer exists on primo. The
lane substituted a structural census of the exported GLB
(joint set == armature set 54/54, morph set == the 36-name
`Fac_` set, the hierarchy definition's 17 clip-addressed joints
an exact-name subset) and **recorded the substitution as a
follow-up**, not as equivalence. When a gate cannot run, name
the substitute instrument, what it does not check, and the
condition that re-opens the real gate (here: the next torogao
build on primo).

**Evidence.** Lana rig lane — `~/workspace/lana-rig-20261127/RECORD.md`
§Gates, A10.2 (fleet gate `gate_blender.json` 54/54/54; the
gate's `glb_body_match: false` is a known by-construction fleet
artifact, present for all six prior girls).

**Applies to.** Every gate stack, every lane: substitution is
sometimes right; silent substitution never is.

**Status.** Recorded — pending adoption as standing gate
practice.

---

Provenance: rig-lessons ledger L-15 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-16 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-16 — Record the Blender build deviation in the lane record; the two-build rule still binds

**Lesson.** The Fleet-A girls were built on Blender 5.2.3,
which is **no longer installed on primo**; Lana was built on
the official **5.3.0** build, the deviation is stated in her
record, and the Arch build was not used (the two-build rule:
official build for anything with IK; the Arch build segfaults
on IK pose constraints). A toolchain version change mid-fleet
is a recorded deviation with its build named — never a silent
environment drift discovered at census time.

**Evidence.** Lana rig lane — `~/workspace/lana-rig-20261127/RECORD.md`
§Build; spike corroboration in `~/workspace/autorig-20261127/SPIKE.md`
header (official 5.3.0, `~/.cache/azoth/blender-official/…`).

**Applies to.** Every Blender lane on primo; every fleet built
across a version boundary.

**Status.** Adopted-into both lanes' records; standing practice
per the two-build rule.

---

---

Provenance: rig-lessons ledger L-16 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-17 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-17 — The estimator hallucinates occluded legs onto the garment

**Lesson.** MediaPipe places skirt-occluded legs **on the
garment's front surface**: measured **+0.38 m forward bias at
the ankles**, knee flexion RMSE 51–57° with a long skirt
against 12–14° body-visible, end-to-end error 33.3 cm against
22.3 cm. Costume is a capture constraint — the mocap-suit
requirement in reverse. Drafts from costumed footage carry the
bias in their loss report; leg curves from such footage are
hand-finishing work, not capture results.

**Evidence.** Mocap pipeline lane — `~/workspace/mocap-pipeline-20261127/RECORD.md`
§Phase 3(a) (as-authored skirt variant vs body-visible variant)
+ §Failure modes.

**Applies to.** Mocap pipeline; any capture of the estate's
costumed characters (MoonDeep and canonical-base wardrobes
especially).

**Status.** Adopted-into the mocap pipeline's loss reporting;
recorded — pending adoption into capture guidance.

---

Provenance: rig-lessons ledger L-17 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-18 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-18 — The Laplace 167 ms secondary lag is a pixel-band phenomenon, not a joint lag

**Lesson.** The Laplace study's lower-band lag (+167 ms,
r = 0.76, pixel measurement) does **not** reproduce at landmark
level: +0 ms at r ≈ 0.25–0.42 across four signal constructions
(cleaned/raw, world/image space, y-only). The study's lower
band is a pixel band containing the second body, hair, and
cloth; the single tracked body's ankles move in phase with its
core. The lag is real in the pixels; it is not an ankle-vs-core
lag, and clip grammars must not author it as one — it belongs
to the secondary systems (hair/cloth/second body), which is
where the reaction grammar already carries it (4 f at 24 fps).

**Evidence.** Mocap pipeline lane — `~/workspace/mocap-pipeline-20261127/RECORD.md`
§Phase 3(b) (Ayaka: detection 600/600, cycle 0.600 s vs study
0.567 s — agrees; lag as above). Study of record:
`~/workspace/laplace-hybrid-20261127/STUDY.md`.

**Applies to.** Animation grammar authoring (Route A/D);
mocap validation; any citation of the 167 ms figure.

**Status.** Recorded — pending adoption into the grammar
records that cite the lag.

---

---

### Addendum to L-18 (2026-11-27) — the secondary-motion bar is TWO measurements on TWO bands; author each band its own law

**Fact.** The Laplace adaptation study (study 3 of 3) put the
two estate measurements of Laplace secondary motion side by
side and they are not the same quantity. (a) The atlas
instrument's lower *pixel* band lags the core band by ≈167 ms
(r = 0.76, Ayaka) — L-18's finding stands: that band carries
the second body, hair, and cloth, and the tracked skeleton
shows +0 ms. (b) The Serval parity study measures the driven
body's own hair/soft-tissue channels **phase-locked to the
driven cycle: cross-correlation lag 0.000 s, bound ≤ 17 ms at
60 fps** (PARITY, compiled in
`~/workspace/rig-laplace-programme-20261127/GAP-CENSUS.md` §1).
The authoring law that follows: trailing mass (loose hair
length, cloth, the partner's follow) is authored at the lag
(hybrid proof form: hair 4 f at 24 fps at the chain end,
+1 f per link; skirt 5 f; sash 6 f), while bust and
face-adjacent soft tissue ride the driver phase-locked. A
lane that applies the 167 ms constant to the bust carriers —
or phase-locks the hair — has mis-authored both, and a
verdict pack that reports one lag number for "secondary
motion" without naming its band has measured neither.

**Evidence.** Laplace adaptation study 3 of 3 —
`~/workspace/moondeep-scene-adaptation-20261127/ADAPT-LAPLACE3D.md`
§2.3 (both measurements with instruments named) + RECORD.md
(compiled-source attribution for the parity figure).

**Applies to.** Every two-body or secondary-motion authoring
lane (MoonDeep first; the L-43 carrier rungs are where the
two laws land as data), and every verdict pack scoring
secondary lag.

**Status.** Recorded — narrows L-18's application, does not
correct its finding.

---

Provenance: rig-lessons ledger L-18 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-21 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-21 — A re-banked anchor's equivalence is measured, never assumed

**Lesson.** The A6 Yanagi anchor was deleted in a cleanup
pass; its replacement was re-imported from the surviving
official PMX and admitted only after equivalence was
**measured**: census identical to the deleted anchor's banked
census (24,160 verts / 27,069 faces / 21 materials in order /
298 bones / 53 shape keys / 8 images) and the five criterion
renders **pixel-identical** to the surviving originals
(mean |Δ| = 0.0000, max 0, 0.0000% px differing, all five
framings). Only then did the diagnosis's Yanagi-side numbers
stand against the new anchor. A re-derived anchor (Rule 4)
carries its equivalence proof or the numbers built on it are
re-opened.

**Evidence.** Prima hair data pass §2 — `~/workspace/prima-hair-datapass-20261126/RECORD.md`;
full record `~/workspace/yanagi-anchor-rebank-20261126/RECORD.md`
(anchor sha256 `71addcc5…`, banked as REFERENCE-OF-RECORD).

**Applies to.** Every anchor, basis, or calibration re-derived
after loss — estate-wide per Rule 4, recorded here as the
worked instance.

**Status.** Adopted-into the Prima hair passes; standing per
Rule 4.

---

---

Provenance: rig-lessons ledger L-21 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-22 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-22 — Face-kit data UVs unauthored: the eye kit samples one constant texel

**Lesson.** On Prima's current export the face kit's data UVs
are largely unauthored: Iris/Sclera/Pupil/Film each sample
**one constant packed texel (spec 0.5, ID 2)**; the eye-cover
group (lash/lid/film/socket/double-eyelid) samples scattered
texels and renders as a navy mosaic, worst exactly where
expression peaks. Consequences beyond the mosaic: no fragment
carries ID 5/6/11, so `eye_gloss` and `tear_sheen` have no
landing IDs and are render-unverifiable on this artefact
(their mechanisms are implemented and unit-verified at the
uniform level). This is an **artefact defect class**, not a
shader defect: any export whose data UVs were never authored
will show it. The cure is artefact-side: author the face kit's
data UVs (canonical-base programme), which also unblocks the
two parameters.

**Evidence.** Toon-layer rung-1 census, finding F5 —
`~/workspace/torogao-toon-layer-20261127/RECORD.md`
(Deliverables 1–2: 9 of 13 parameters Full, pupil_dilate
Partial, eye_gloss + tear_sheen not verifiable on this
artefact, both fixtures' pairs pixel-identical).

**Applies to.** Canonical-base artefact programme; every
character export entering the toon layer (census the data UVs
before blaming the shader).

**Status.** Recorded — cure owned by the artefact programme.

---

Provenance: rig-lessons ledger L-22 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-23 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-23 — The stock GLB export drops every paint texture on node-graph materials

**Lesson.** The estate's authoring materials are node graphs
with **no Principled BSDF**, and the stock GLB export drops
every paint texture on them (only EyeShadow survived on
Prima's export). A fixture or census built from the stock
export is silently texture-less. The working route is the R8
bundle route's in-memory Principled pass-through prep (15
textured materials on Prima's fixture), with the source
blend's sha256 verified unmodified before and after.

**Evidence.** Toon-layer rung-1 census, finding F2 —
`~/workspace/torogao-toon-layer-20261127/RECORD.md`
(Deliverable 1).

**Applies to.** Every Blender→GLB export of an estate
character; every fixture built from an export.

**Status.** Recorded — pending adoption into export practice.

---

---

Provenance: rig-lessons ledger L-23 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-24 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-24 — One body, two presentations: spec-delta builds on the Fleet-A builder, proven at the accessor level

**Lesson.** A character who is one person in two registers
(Solenne/Umbra) is built as **two builds from two specs whose
body fields are byte-identical and whose presentation fields
differ** (hair_style, palette Iris/Lip, garments). The
builder is deterministic, so skeleton and weights are pure
functions of the shared body fields — but the claim is proven
on the exports, not assumed: across the pair's GLBs the
joint lists are equal (54) and the Body meshes' POSITION,
JOINTS_0 and WEIGHTS_0 accessor bytes are **hash-identical**;
the only baked-colour difference in the whole body is 48
COLOR_1 verts inside a 7.7 × 9.9 cm box at eye height (the
iris). A spec generator that asserts the body-field equality
before building (palette diffs limited to the named
presentation keys) makes the property structural. One A10.1
run then proves both in principle; run both anyway — the
second run is confirmation, and identical numbers are
themselves evidence. A single build with garment1/garment2
as the two registers does NOT work: the iris colour lives in
the shared body vertex colours and hair geometry is singular
per build.

**Evidence.** MoonDeep rigs lane —
`~/workspace/moondeep-rigs-20261127/RECORD.md` §Gates A10.2
(one-body proof table) + `build/make_specs.py` (the spec-level
audit) + `build/census_glb.py` (the accessor-level proof).

**Applies to.** Any one-person/two-register character
(possession, corruption, transformation pairs); any
spec-delta derivation on the Fleet-A builder.

**Status.** Adopted-into the MoonDeep rigs lane; recorded —
pending adoption as the standing pattern for register pairs.

---

Provenance: rig-lessons ledger L-24 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-25 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-25 — Never compare packed colour bytes by float reinterpretation: NaN ≠ NaN

**Lesson.** A census compared two GLBs' UBYTE COLOR_0 arrays
by reinterpreting each 4-byte group as an f32 and testing
inequality. It reported **all 13,906 vertices differing** —
because 0xFFFFFFFF reinterprets as a NaN, and NaN != NaN is
true, so every vertex "differed". The byte-level comparison
was authoritative: 0 differing vertices. Any packed-data
comparison (colours, joints, packed normals) compares **raw
bytes**; a float view is only for values that were authored
as floats, and even then NaN payloads must be excluded
explicitly.

**Evidence.** MoonDeep rigs lane —
`~/workspace/moondeep-rigs-20261127/RECORD.md` §Build +
`build/census_glb.py` (the retained instrument compares raw
bytes; the defect and its cure are commented in place).

**Applies to.** Every GLB/accessor census or diff instrument,
every rig.

**Status.** Recorded — pending adoption into census practice.

---

Provenance: rig-lessons ledger L-25 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-26 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-26 — A defect that appears under one lighting rig and not another is lighting until proven geometry

**Lesson.** Every bind render of the MoonDeep pair showed
dark hand-shaped streaking on the right thigh. It is the
hand's **cast shadow** under the bind scene's key light,
elongated by the grazing angle: it is present at frame 0
(full rest), tracks the hand's position across poses, and is
absent under the battery instrument's different lighting,
while the body POSITION data is byte-identical across the
pair. The discriminating test is cross-lighting: render the
same pose under a second lighting rig before writing any
streak, smear, or decal into a defect list. Verdict packs
name the artifact and its mechanism so no later lane chases
it as a mesh defect.

**Evidence.** MoonDeep rigs lane —
`~/workspace/moondeep-rigs-20261127/verdict-pack/VERDICT-PACK.md`
item 08 (the FAIL exemplar frame, both defects named) +
`evidence/` bind vs battery frame sets.

**Applies to.** Every verdict pack and proof render on every
rig; any EEVEE still judged for surface defects.

**Status.** Recorded — pending adoption into verdict-pack
practice.

---

Provenance: rig-lessons ledger L-26 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-27 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-27 — The battery's z_scale recovery misplaces the bust band for any girl taller than ~1.71 m

**Lesson.** measure_battery.py recovers z_scale as
`height / 1.68`, but the artefact's true maximum z is the
hair-cap pole (1.7006 unscaled), so the recovered scale is
biased ×1.0119 and every measurement band centre lands
1.235 · zs · 0.0119 too high. The whole prior fleet shares
zs_true = 1.0119 and survived on a **0.13 mm window margin**;
for zs_true ≳ 1.02 the ±0.015 m bust band misses the bust row
entirely and reports circumference 0 (Petra, zs 1.0476: bust
row at z 1.2938, band window [1.2942, 1.3242] — a 0.4 mm
miss, verified by GLB ring census). A zero from this band is
an instrument miss until the ring census says otherwise.
Cure discipline (L-15): do not edit the fleet instrument
mid-fleet; carry a supplementary at-row instrument that
replicates band_circ exactly with centres at the true section
rows (row z × the build's recorded z_scale), and flag the
figure wherever it is used. The supplementary's at-row hip
is contaminated by the thigh-top ring — scope it to bust.

**Evidence.** MoonDeep party rigs lane 2026-11-27 —
`~/workspace/moondeep-party-rigs-20261127/build/band_at_row.py`;
at-row figures equal the primary's to the printed digit on
all three girls where both land (Wrenna, Sable, Vesper);
RECORD.md §Instrument findings.

**Applies to.** Estate-wide — every future Fleet-A build
whose spec height differs from the 1.70 m frame, and any
re-measurement of the existing girls at a new scale.

**Status.** Recorded; fleet instrument unmodified by design.
A repair to the battery's scale recovery (use the build
record's z_scale, or the hair-cap pole) is proposed for the
canonical-base programme to adopt deliberately, not lane-side.

---

Provenance: rig-lessons ledger L-27 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-28 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-28 — The battery's chin proxy catches neck-weld verts on tall builds: heads_tall is an artifact there

**Lesson.** The Step 0 chin proxy (centre-column minimum
over Head-dominant verts) can land on neck-weld band verts
below the jaw when the build is tall: Petra read chin
1.5077 / heads 6.900 and Tamsin chin 1.5077 / heads 7.393,
while their crowns and jaw rows give the shared template
head at ≈ 8.5 heads (Petra ≈ 8.52, Tamsin ≈ 8.51 by
crown-minus-jaw-row census). A heads_tall far from the fleet's
8.49–8.51 on a parametric build is this artifact until a
vertex census of the head region says otherwise — never a
proportion defect to "fix" in the spec.

**Evidence.** MoonDeep party rigs lane 2026-11-27 —
`~/workspace/moondeep-party-rigs-20261127/build/diag_head.py`
censuses in the lane record; RECORD.md Step 0 notes ‡.

**Applies to.** Estate-wide — any battery read on a build
whose z_scale differs materially from the fleet frame.

**Status.** Recorded; instrument unmodified (same L-15
discipline as L-27).

---

Provenance: rig-lessons ledger L-28 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-29 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-29 — The A10.1 battery measures joint angles, not directions: probe the pose-sign law before authoring

**Fact.** A pose battery that reports "knee 99.35°/100, spine 30.00°/30"
has verified magnitudes only. On Lana's Fleet-A rig, evaluated
bone-position probes show: spine-chain negative x arches the torso
BACK, positive x pitches it forward; the knee folds on POSITIVE x
relative rotation (a seated thigh at −78° needs Leg ≈ +80° for the
shin to hang, not −80°). Both sign errors were authored into the
tranche's first II/XVII binds from the battery's directionless
numbers and produced inverted staging (shins folded up in front of
the body; a from-behind torso arched backward). The cure was a probe
that prints evaluated bone-head world positions per figure and reads
directions off coordinates, never off the battery.

**Evidence.** LANA-TRANCHE-1 lane, 2026-11-27 —
`~/workspace/lana-tranche1-20261127/work/bind_acts.py` (POSE_PROBE
mode) and the staging-correction history in
`work/freeze_hashes_acts.txt`; renders before/after in
`renders/act2/`, `renders/act17/`.

**Applies to.** Every rig whose clips are hand-authored from battery
numbers — all Fleet-A girls and the canonical base until a direction
column exists. The SIGN LAW ITSELF is per-rig until probed; do not
carry Lana's signs to another rig unprobed.

**Status.** Adopted in this tranche (probe-before-freeze for any new
pose family). Recommendation carried to the programme: the battery
gains a direction column.

---

Provenance: rig-lessons ledger L-29 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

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

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-32 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-32 — Contact by construction, and measure every number before it enters a freeze

**Fact.** Two halves of one discipline. (1) Props that must hold
contact are authored as fixed offsets in the target bone's frame,
sampled from the bone's own keys: evaluated deviation ≤0.08 mm
across whole loops (III wearable 0.08, III curve 0.07, XVII curve
0.04). (2) A clip's op log is INSIDE the freeze hash, so any number
written into it must be measured before freezing: this tranche's II
wand claim was authored as "1–19 mm", measured 55–72 mm after a
staging change moved her pelvis, and only became true at 11–25 mm
after the prop was re-seated and the text corrected to the measured
band — two refreezes spent on one sentence.

**Evidence.** `~/workspace/lana-tranche1-20261127/work/audit_acts_out.txt`
(evaluated contact + phase audits on the frozen set);
`work/freeze_hashes_acts.txt` (the correction history).

**Applies to.** All clip authoring, all rigs. Offset-riding is the
default for worn/placed props; hand-placed static props get an
evaluated distance band in the audit, and the op log quotes THAT.

**Status.** Adopted in this tranche.

---

Provenance: rig-lessons ledger L-32 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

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

---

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

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-35 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-35 — Patch carriers: collapsed basis + surface target + emergence gamma

**Fact.** A colour-class reaction (blush, tear sheen) can ride a
morph carrier without any shader work: a patch mesh whose BASIS
position is collapsed inside the head and whose morph delta restores
surface targets emerges as the morph rises. Three disciplines make
it read: (1) patches are opaque, so wash strength is baked into the
palette colour pre-blended toward Skin; (2) emergence is nonlinear
(surface crossing measured near v≈0.85), so the binder applies a
v^0.6 emergence gamma to patch carriers only — geometric carriers
(pupil, gloss) bind linearly; (3) probe the emergence numerically
(buried distance at 0 → proud distance at 1) before judging stills.

**Evidence.** `~/workspace/lana-rung1-20261127/RECORD.md` §2 (Blush
2.61 mm buried → 0.48 mm mean proud; Tear 1.01 → 0.68 mm);
`verdict-pack/d1_face.png`.

**Applies to.** Any rig needing a colour reaction on a morph-only
route. Runtime-route carriers remain shader uniforms where the
grammar says so; the patch is the Blender-proof/GLB carrier.

**Status.** Adopted (Lana rung 1).

---

Provenance: rig-lessons ledger L-35 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-36 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-36 — State parameters bind absolute; delta binding is for pose-relative carriers only

**Fact.** The tranche binder's delta-from-frame-0 law is correct for
the original five face carriers (pose-relative deltas around a
clip's own frame 0). It is wrong for state parameters whose frame-0
value IS the band state (composed pupil 250, orgasm-crest blush
829): binding them delta would zero the composed state and halve
every crest. New carriers on Lana bind absolute (morph =
parameter/1000), verified against the clips' frame-0 values before
the law was adopted.

**Evidence.** `~/workspace/lana-rung1-20261127/RECORD.md` §2;
`build/bind_rung1.py` header (the law, stated in the binder).

**Applies to.** Any binder extended with new carriers: classify each
parameter as state or delta before binding, and verify frame 0
against the calibrated band table.

**Status.** Adopted (Lana rung 1).

---

Provenance: rig-lessons ledger L-36 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-37 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-37 — Twin renders are judged on pixels, never file md5

**Fact.** Blender writes Date/RenderTime PNG chunks, so two renders
of an identical scene differ by file md5 whenever they straddle a
second boundary — a same-second race that reads as nondeterminism.
Lana rung 1 pixel-compared every twin variant (including
alpha-blended and dithered test renders): 0 differing pixels,
everywhere. The tranche's own twin-False entries (act17, composed,
near_orgasm, overstimulation, afterglow) are the same artifact. An
early rung-1 claim that Eevee transparency renders
non-deterministically was wrong and is struck (Rule 13).

**Evidence.** `~/workspace/lana-rung1-20261127/RECORD.md` §5, §7;
the D-1397 twin-criterion refinement (strip chunks, judge pixels).

**Applies to.** Every twin/determinism check in the estate.

**Status.** Adopted.

---

Provenance: rig-lessons ledger L-37 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-38 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-38 — Fitted normals on symmetric geometry must be symmetrized

**Fact.** Fitting a surface normal from discrete nearest neighbours
on a by-construction symmetric mesh returned an asymmetric fit
(0.45 vs 0.20 x-tilt, left vs right nipple) — neighbour discreteness,
not anatomy. The cure mirrors the better fit across the symmetry
plane and records both apexes symmetric. Any downstream consumer
(prop placement, tent direction) inherits the error if the fit is
used raw.

**Evidence.** `~/workspace/lana-rung1-20261127/RECORD.md` §3
(`build_record.json` `nipple_apex`: mirrored exactly).

**Applies to.** Any measured fit on symmetric construction geometry
(nipples, eyes, ears, shoulders): fit one side, mirror, and state
that you did.

**Status.** Adopted (Lana rung 1).

---

Provenance: rig-lessons ledger L-38 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-39 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-39 — A comparison render is only as good as its session provenance

**Fact.** The tranche's retained binder script postdated its own
renders and framed XVII f185 from the rear through the chair, while
the f185 of record is front-side, elevated, grey-ambient. Believing
the script would have "shown" a staging regression that does not
exist: a pose probe on both blends gives identical bone world
translations to the centimetre — poses bind identically; only the
session camera/lighting differed (both blends carry no scene
world). Before believing any visual diff between two render
sessions, verify the pose numerically and treat camera/lighting as
session state that must be declared, not inherited.

**Evidence.** `~/workspace/lana-rung1-20261127/RECORD.md` §7; the
rung binder's env-gated, declared VERDICT_VIEW mode.

**Applies to.** All cross-session render comparisons, all rigs.

**Status.** Adopted.

---

Provenance: rig-lessons ledger L-39 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-40 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-40 — Census zones before trusting a morph, fleet-wide: LIP is empty or partial on 23 of 24 Fleet-A rigs

**Fact.** The empty-zone census owed by L-34 is done. Of the 24
Fleet-A rigs (Torogao six + Lana, Strobe ten, Solenne/Umbra, the
five MoonDeep party rigs), **14 have LIP = 0** (Prima, Lux, Yui,
Alma, Zuzana, Sable, Valentina, Lana-tranche, Piper, Maren,
Solenne, Umbra, Vivienne, Sloane), **9 have a partial LIP** (one
bracketing ring caught in the band: Petra 4/6; Manon, Yuna,
Sadie, Kaisa, Cordelia, Tamsin, Wrenna, Vesper 3), and **one —
Katya — has a full LIP (6/6)**. Lid zones are sparse on all 24
(U 2–7, L 0–5 per side, against the rung-1 cured 16/4), and
**LID_L is a hard 0 on five rigs** (Prima, Lux, Yuna, Manon,
Sadie — their scaled eye line sits on a ring, so every ellipse
vert reads U). MOUTH_IN (13) and TEETH (8) are
construction-fixed counts in identical builder code and cannot
empty. Consequence: every mouth-morph verdict ever read on
these rigs was read from MOUTH_IN + TEETH motion alone (or, on
partial-LIP rigs, from a half-mouth), and lower-lid verdicts on
the five LID_L = 0 rigs were read from nothing. Face verdicts
on an uncured rig are void until the zone census for that rig
says otherwise.

**Evidence.** `~/workspace/fleet-zone-census-20261127/RECORD.md`
(per-rig table, ZS values, cure order) +
`build/census_zones.py` (the retained instrument; GLB ring
recovery by scaled ring z + discrete x-slots + sculpt-predicted
y, calibrated exact against the rung-1 record).

**Applies to.** Every Fleet-A rig and every lane that reads a
face verdict from one; cure order is proposed in the census
record (LIP 0 + LID_L 0 first: Prima-Fleet-A, Lux; Lana already
cured at rung 1).

**Status.** Recorded — cures are per-girl rung work ordered by
the census; none performed by the census lane.

---

Provenance: rig-lessons ledger L-40 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-41 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-41 — The zone defect is cured at the builder: zones derive from the artefact's own rings, and zone truth on cured artefacts is read from the artefact's own morphs (2026-11-27)

**Fact.** The fleet builder cure owed by L-40 is done. Zones in
all four builder copies of record are now derived from the
artefact's own scaled loft rings — LIP = the front verts of the
two rings bracketing scaled mouth_z; LID = the rings from the
highest ring below the eye line upward, split at the eye line —
and the raw-frame constants moved into the scaled frame with
them (sculpt gaussian centres, teeth, mouth interior, forehead
brow-falloff band). Ported from the Lana rung-1 builder; the
changed zone block is byte-identical across the four copies
(sha256 2314831b…), and after the cure all four `build_head`
functions are byte-identical whole (9ef90c03…). Proof: Sable
(LIP 0 witness) rebuilt end-to-end — the uncured baseline is
byte-identical to her shipped GLB; cured, she reads LIP 0→6
(pattern-verified 6/6), LID_U 2→16/side, LID_L 4→4, with A10.1
and A10.2 identical to shipped on every figure. Katya (control,
LIP already full) reads LIP 6→6, LID_U 2→17/side — no
regression. The fleet is NOT rebuilt; per-girl cures are rung
work in the census order (Prima-Fleet-A + Lux first).

**Two instrument laws banked with the cure.** (a) A census
instrument that replicates a builder inherits that builder's
frame: the stock `census_zones.py` replicates the OLD frame and
reports LIP 0 on the cured witness — on cured artefacts, zone
truth is read from the artefact's own shape-key deltas in the
.blend by exact ring-slot membership, never from GLB position
replication (which also carries ±1-vert recovery dust: the
census's shipped-Sable LID_L 5/side vs the builder's own 4/side).
(b) "Byte-identical zone code" is not "byte-identical builder":
the strobe copy's `build_head` differed from the other three in
exactly one block outside the zone code — unscaled ear
constants — found only by hashing the whole function. The cure
syncs it; hash functions, not hunks, when copies must agree.

**Watch item.** The rescaled forehead brow-falloff band can land
entirely on lid-zoned rings (Sable: its SKIN population 8→0;
brow channels still fire from the BROW_ ribbons). Rung lanes
report the falloff population by name, per the cure procedure.

**Evidence.** `~/workspace/fleet-builder-cure-20261127/RECORD.md`
(cure, hashes, zone truth, gates) +
`~/workspace/fleet-builder-cure-20261127/CURE-PROCEDURE.md`
(per-girl rung procedure incl. frozen-clip re-bind rule) +
`proof/` in that directory (proof GLBs, blend zone-truth and
diff readings, battery/census JSONs).

**Applies to.** Every Fleet-A rung lane and any lane building
from the four copies of record; per-girl snapshot builder copies
are historical artefacts, not build sources.

**Status.** Recorded — builder cured and proven on one witness
+ one control; per-girl rebuilds outstanding in census order.

---

Provenance: rig-lessons ledger L-41 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-42 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-42 — A shipped Fleet-A artefact is builder output plus a post-build layer no builder emits: census the shipped blend against the builder's emission list before gating a rebuild (2026-11-27)

**Fact.** The first per-girl cure tranche (Prima-Fleet-A + Lux,
`~/workspace/fleet-cure-tranche1-20261127/RECORD.md`) found that
both shipped Torogao blends carry a post-build layer the fleet
builder has never emitted: a 37th shape key `Body_Bust_Size`
(Body + Outfit + OutfitEnd; Prima's saved value later set to 1.0
by D-1152, her GLB re-exported with the key applied at weight 1),
the seven `Anchor_Fluid_*` empties (`build/place_anchors.py`),
and a `<Girl>Cage.L/R` pair. A from-builder cured rebuild
therefore reads 36 keys vs the shipped 37 and drops nine objects
— none of it a cure effect. It also moves GLB-side Step-0
comparisons: Prima's shipped bust circumference (0.8899 m)
measures the m* = 1.50 application, not the builder basis
(0.8686 m), and two centroid bend readings move with it while
every skeletal figure holds. The cure procedure's A10.2 wording
("36 keys, identical to shipped") holds only where the shipped
artefact is pure builder output (the Sable/Katya pattern);
Torogao girls carry the layer, so their A10.2 must be read as
"36 fleet morphs identical in name and order, plus the post-build
layer named key-by-key and object-by-object," and the layer must
be re-applied (bust key at canon value, anchors re-derived at
that m, cages re-fitted) as a landing step before a cured rig
replaces a shipped one. The zone cure itself was clean on both
girls (LIP 0→6 pattern 6/6, LID_U 6→16/side, LID_L 0→4/side;
brow-falloff SKIN 6→0, the L-41 watch item again).

**Applies to.** Every remaining Torogao Fleet-A cure tranche
(Yui, Alma, Piper, Sloane — all carry the §4 bust key and §6
anchors) and any future from-builder rebuild of a rig whose
shipped artefact was amended post-build.

**Status.** Recorded — tranche 1 done with the layer named and
its re-application recorded as a landing step, not performed in
the cure lane.

---

Provenance: rig-lessons ledger L-42 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-43 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-43 — Appended morph carriers are the freeze-safe dynamics mechanism: deformation without hierarchy change, one field across every mesh that must move together (2026-11-27)

Lana rung 2 needed secondary motion (hair, bust) on a rig with 32+
frozen clips. Bones were rejected: any hierarchy change moves the
canonical hierarchy hash and invalidates every freeze. The cure
appended morph carriers AFTER the existing morph list on the
meshes that need them — Bust_Settle/Lift/Press on Body + Outfit +
OutfitEnd, Hair_Swing_L/R/B + Hair_Part + Hair_Wave on Hair — all
zero at rest. Result: hierarchy hash unchanged, Step 0 and the
A10.1 battery identical on every figure, and all 12 pre-existing
clips re-bound pixel-identical. Two disciplines made it work:
(a) the field is ONE position-evaluated function applied to every
mesh that must deform together (skin, piercing rings, cloth), so
the parts cannot drift out of register; (b) the builder extension
is spec-gated and the gate was proven by rebuilding with the old
spec and reproducing the old GLB byte-for-byte before the new rig
was trusted. Binding is absolute (state, not delta) for the new
parameters, matching the rung-1 face carriers.

**Applies to.** Every future rig-iteration rung that adds motion
deformation to a rig with frozen clips (fleet cure tranches,
MoonDeep rigs, Maren), and any "add a bone vs add a morph"
decision on a frozen lineage: morph first, unless the deformation
genuinely needs a new pivot.

**Status.** Recorded — proven on Lana rung 2 (RECORD §2, §6).

---

Provenance: rig-lessons ledger L-43 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-44 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-44 — A threshold-count instrument can have a dead zone at its threshold: probe the distribution before reading a flat count as "no motion" (2026-11-27)

The tranche's D2 instrument (hair verts within 0.095 m of the face
anchor) read 101, constant, on the rung-2 rig under a beat whose
hair carriers demonstrably move the free length by +16–21 mm
(head-frame tip deviation, A/B against rung 1). The count was not
lying about motion; it was blind to it: the hair-vert distance
distribution is empty between ~0.093 m and ~0.103 m, so the
threshold sits in a dead zone, and the population inside it is the
scalp cap — the part correct secondary motion keeps pinned.
Counts at neighbouring radii (0.105/0.115 m) did move under the
carriers. Rules: (1) before a threshold instrument carries a
verdict, dump the measured quantity's distribution around the
threshold; (2) when an instrument is found blind, say so in the
record with the measured reason, add a clearly-labelled
supplementary instrument with an A/B control, and never inflate
the artefact's amplitudes to chase the count; (3) the flat
reading stays in the record beside the supplementary one.

**Applies to.** Any reuse of the D2 count on other girls (probe
per rig — distributions differ with hair geometry), and any
estate instrument of the count-within-radius family.

**Status.** Recorded — Lana rung 2, RECORD §5 (probe_d2.py is the
probe of record).

---

Provenance: rig-lessons ledger L-44 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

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

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-46 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-46 — Cure-tranche readings: a ZS = 1.0000 cure moves no positions; a battery circumference of 0 is an empty band, not a figure; GLB colour index-diffs across the vert split are not citable (2026-11-27)

Three readings from fleet cure tranche 2 (Alma, Piper, Sloane;
record: fleet-cure-tranche2-20261127/RECORD.md), each of which
would mislead a later tranche if read naively:

1. **At ZS = 1.0000 exactly, the cure is position-free.** Sloane's
   shipped→cured blend compare shows **0 moved basis verts** — the
   scaled frame IS the raw frame, so the cure changes only which
   verts the face morphs' deltas land on (zone truth LIP 0→6,
   LID_U 2→16/side; morph diffs confined to the eye/brow/mouth
   consumers). A zero position diff on a ZS-1.0 girl is the
   expected cure signature, not a failed or no-op build; prove the
   cure by zone truth + morph diffs, never by positions. (The
   converse also held: Alma at ZS 1.0833 moved 73 verts, max
   126.3 mm ≈ 1.5160 × (ZS − 1) — the teeth/interior frame move,
   predictable to the millimetre.)
2. **A circumference of exactly 0 from the stock A10.1 battery is
   an empty band row, not a measurement.** On Alma (1.8459 m, the
   battery's recovered z-scale 1.0988) bust and waist read 0 on
   BOTH the shipped and the cured GLB — the L-27 band-miss class
   biting a Fleet-A girl. Identical zeros on both sides prove
   nothing about the figure; never report a 0 circumference as a
   body measurement, and never count 0 = 0 as a pass on that row.
3. **census_glb.py's COLOR_1 differing-vert count is an index
   comparison across an exporter vert split that changes the vert
   count** (tranche 2: 336–530 "differing" verts, body-wide bbox) —
   past the split point the indices are not aligned, so the count
   is not citable evidence about recolouring. COLOR_0's diffs are
   the aligned signal (13/9/18 verts at a single point = split
   dust). The blend-level zone truth and vert compare govern, per
   L-41's instrument law extended to the GLB census's colour
   fields.

**Applies to.** Every later cure tranche (Zuzana onward), any lane
reading battery circumferences on tall rigs, and any lane citing
GLB census colour fields.

**Status.** Recorded — fleet-cure-tranche2-20261127, §§2–4.

---

Provenance: rig-lessons ledger L-46 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-47 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-47 — L-42's post-build layer is a Torogao-shipped-tree property, not a builder property: lane-built fleets ship builder output directly (2026-11-27)

**Lesson.** The MoonDeep LIP cure tranche censused all seven shipped
MoonDeep blends with the L-42 layer probe (37th shape key
`Body_Bust_Size`, the seven `Anchor_Fluid_*` empties, the
`<Girl>Cage.L/R` pair). **None of the layer exists on any of the
seven**: every shipped blend carries exactly the builder's emission
list — 5 objects (Armature, Body, Hair, Outfit, OutfitEnd) and
exactly 36 body shape keys. The L-42 layer therefore belongs to the
shipped Torogao tree's history (hands/tooling beyond the builder),
not to the builder and not to shipped artefacts in general. The cure
rebuilds were structurally identical to the shipped files with
nothing carried over and nothing dropped — proven by census, not
assumed.

**Applies to.** Every later cure tranche and rebuild lane: run the
L-42 census per girl regardless of fleet (it is one cheap Blender
invocation), and record the disposition by name — present-and-carried
(Torogao pattern), present-and-dropped (never silently), or absent
(the MoonDeep pattern). Absence on one fleet does not predict absence
on another.

**Status.** Recorded — moondeep-lip-cure-20261127, RECORD §3.

---

Provenance: rig-lessons ledger L-47 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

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

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-49 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-49 — A gate measure calibrated on a construction dies with that construction: redefine against the surface the part seats on, and gate the differential (2026-11-27)

**Lesson.** Prima's check_face carried two measures whose
definitions encode the superseded hovering-dome iris: `iris
seating` reads the front-most face-plate vertex in the iris band
(the Stage 3-deleted bridge was that vertex's home), and `iris
depth` reads the iris bbox depth (the dome's own depth; on the
ball-seated patch the same statistic reads the *ball's* curvature
span). Result: the gate passes the dome (0.037 in band) and fails
the patch (0.071 OUT), and the seating number (−0.528 parent,
−0.543 candidate) does not move when the eye is rebuilt — it no
longer measures seating at all. The cure is to re-measure against
the surface the part actually seats on (the sclera's front
surface): rim/pole proud offsets separate the constructions by
millimetres, and the pole-minus-rim **differential** (patch
0.05 mm, dome 6.88 mm) is the gate-grade statistic because a
sampler's constant offset cancels in the subtraction. Absolute
bands centred on a build spec are not validated until the
sampler is calibrated against the build's own sampling code —
a ≈ −1.0 mm constant offset on the candidate, identical on both
eyes, is an instrument offset, not a construction property, and
must be reported as such rather than tuned around.

**Applies to.** Every gate measure on every fleet: when a
construction is superseded, audit each gated measure for
landmarks or statistics that only exist on the old construction
*before* trusting its verdicts on the new one; a measure that
cannot move when its subject is rebuilt is already dead.

**Status.** Recorded — rig-laplace-programme-20261127,
rung1-checkface/REDEFINE.md (probe reproduces both old measures
exactly on both blends; adoption delta proposed, gate of record
unmodified).

---

Provenance: rig-lessons ledger L-49 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-50 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-50 — A battery slot that invokes a missing script is a silent no-op: every slot must be able to fail loudly (2026-11-27)

**Lesson.** Every Prima stage battery (stage2/4/5) ends with a
"twin render" slot invoking `scripts/render_twin.py` — a file
that never existed in the tree. Blender exits 0 on a missing
`--python` file, the battery's grep finds no verdict line, and
nothing fails: the slot has been a no-op in every battery that
inherited it, while the batteries' records imply a twin-render
gate ran. The Stage 5 lane caught it only because it needed the
twin proof and went looking. A gate slot whose failure mode is
silence is worse than no slot — it manufactures confidence.
Comparators in particular must ship with a planted-difference
self-test (render, drive a key, re-render, require FAIL) —
a comparator that has never failed cannot be trusted to pass.

**Applies to.** All gate batteries and harnesses, all fleets:
audit every invoked path for existence; every slot prints a
verdict line or the battery fails on its absence; new
comparators land with their self-test evidence attached.

**Status.** Recorded — rig-laplace-programme-20261127,
rung2-battery/ (render_twin.py authored with TWIN_RENDER_ERROR
+ exit 3 on any infrastructure failure and a --self-test mode).

---

Provenance: rig-lessons ledger L-50 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-51 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-51 — A probe that hardcodes its subject measures the parent and overwrites the parent's evidence (2026-11-27)

**Lesson.** `stage5/scripts/springs_stage5.py` hardcoded both its
subject (the stage4hairfix parent blend) and its output path (the
parent's gates directory), while the stage5 battery invoked it as
`blender -b "$CAND" … springs_stage5.py` — Blender opened the
candidate, the script re-opened the parent, and the Stage 5
"springs PASS" of record measured the parent and wrote over the
parent's evidence file. The defect class is worse than a wrong
number: the evidence file's location *asserts* a subject the
measurement never touched. The cure has three parts, all cheap:
subject and output are **required arguments with no default** (a
missing argument is a loud exit, never a substitution); the
evidence carries the subject file's **sha256** (not only a params
hash), so a mis-target is visible in the evidence itself; and the
verdict line prints the subject it measured. Proven on controls:
the parameterised probe reports the Stage 5 candidate's hash
(8b8cbb22…) when pointed at the candidate and the parent's
(14524b06…) when pointed at the parent, and exits 3 with a usage
error when given no subject.

**Applies to.** Every probe/gate script on every fleet: grep for
hardcoded subject paths in any script a battery invokes with a
different subject; a script that opens its own file inside a
battery run is a defect until proven parameterised.

**Status.** Recorded — rig-laplace-programme-20261127,
rung2-battery/RECORD.md (finding first recorded in
stage5-integfix/STATUS.md 2026-11-25 per Rule 13; this lesson
generalises it and lands the cured instrument).

---

Provenance: rig-lessons ledger L-51 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-52 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-52 — Upper-arm sign law is not in the inherited table; measure it before authoring gestures (2026-11-27)

**Lesson.** The inherited L-29 sign law covers Hips/Spine/Head/
ForeArm. MoonDeep tranche 1 authored two gestures on an unverified
extrapolation of it and both failed their own proof renders:
Wrenna's wave used RightArm z −28° and the arm swung ACROSS the
torso (hand to centre-waist); Petra's point used RightArm −x 34°
and pointed down-forward at hip height (~28° effective raise). The
measured law (arm-axis probe: single-axis deltas on the cured rig,
evaluated hand positions, validated against both bound clips):
RightArm **+z raises sideways-up** (z+90 hand out-horizontal,
z+150 hand above shoulder), **−z adducts across the body**;
RightArm **−x raises forward** (−x 90° = arm horizontal forward,
hand at shoulder height); LeftArm mirrors (z sign flips, x same).
ForeArm −x raises the forearm forward from any upper-arm pose
(Solenne's vow: −54° puts the hand at the chest). A gesture's
magnitude is a measured quantity, not a guess: a "point" needs
≈80–90° of forward raise, not 34°.

**Applies to.** Every clip authored on the mixamorig hierarchy
(both fleets): any joint/axis a gesture depends on gets a probe
reading in the record before the gesture is frozen; proof renders
are then checked against the probe's prediction, not eyeballed.

**Status.** Recorded — moondeep-animation-tranche1-20261127/
RECORD.md §5 (v1 clips struck per Rule 13, v2 authored from the
probe; probe at build/probe_arm_axes.py).

---

Provenance: rig-lessons ledger L-52 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-53 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-53 — A luma-based pixel-diff count has a blind spot exactly where shadows live (2026-11-27)

**Lesson.** The tranche's first pixel-gate instrument counted
differing pixels through an ITU-R luma conversion. A pure
blue-channel diff of (0,0,8) converts to luma 0 — invisible to the
count — while the RGB diff bbox (which is channel-true) showed
pixels the count denied: Umbra's blink_look bbox reached y 324
while the "below-neck" luma count read 0. Deep-shadow and hair-edge
diffs are precisely the small blue-heavy diffs luma erases, so a
confinement gate built on luma can certify confinement that is not
there. The cure is a channel-max differing mask (per-pixel max over
R/G/B channels); re-running with it moved counts (Solenne blink
peak 6,494 → 7,301 px) and surfaced the true below-neck figure
(Umbra: 2 hair-edge px). No verdict changed; every count did.

**Applies to.** Every pixel-diff gate on every fleet: differing
masks are channel-max (or per-channel reported); a bbox/count
disagreement between two reductions of the same diff is an
instrument defect until explained.

**Status.** Recorded — moondeep-animation-tranche1-20261127/
RECORD.md §7 (instrument: build/compare_tranche1.py, chanmax()).

---

Provenance: rig-lessons ledger L-53 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-54 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-54 — A head-position probe cannot see gaze; prove look direction with quaternion deltas (2026-11-27)

**Lesson.** The binder's pose probe reports evaluated bone
POSITIONS (mm). For blink/look clips it read "no movement" at the
look peaks — correctly: a yaw about the head bone's own pivot
barely translates the head's origin, so the position probe is
blind to the exact quantity a look clip exists to prove. The
working instrument reads the evaluated pose QUATERNIONS at two
frames from the saved proof blend and reports the bone-local
delta as euler degrees: Solenne f0→f20 Head (+2.0, −8.0, 0.0)°
and Neck (+1.0, −3.0, 0.0)° — the authored values exactly;
Umbra's drift lag read exactly the same way (Hips −3.0°, Head
+1.41° at f24). Caveat: under composition the euler readout
redistributes small pitch/roll components; the dominant axis
(the gaze yaw) reads exact.

**Applies to.** Any clip whose claim is a rotation about a bone's
own pivot (gaze, head tilts, hip roll): direction evidence is a
quaternion delta on the proof blend (build/probe_rotations.py),
never a position probe.

**Status.** Recorded — moondeep-animation-tranche1-20261127/
RECORD.md §3.

---

Provenance: rig-lessons ledger L-54 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-55 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-55 — A background Blender job under saturation can wedge in D state at startup: frozen CPU time is the tell (2026-11-27)

**Lesson.** A Blender self-test left running on primo under
sustained load 65–128 (16 threads) never rendered: both of
its processes sat in **D state (uninterruptible disk sleep)
for 1 h 48 m with CPU time frozen at 2 s / 1 s and RSS
~70 MB**, blocked in `os_acquire_rwlock_write` — wedged
acquiring an OS write rwlock during startup, before any
render work. "Still running" process listings read this as
a slow render indefinitely. The discriminating check costs
one command: `ps -o etime,time,stat` — a healthy render
accrues CPU time; a wedged one shows D state with frozen
CPU across two polls. D state also ignores signals, so a
wedged job cannot be killed until its I/O completes; it is
left in place and named, not waited on as if it were
progressing. Any lane that leaves a background Blender job
and returns later to collect a verdict must check process
state first — absence of output plus frozen CPU is a wedge
verdict, not a pending one.

**Evidence.** Rig Laplace programme continuation lane,
2026-11-27 — `~/workspace/rig-laplace-programme-20261127/rung2-battery/RECORD.md`
(continuation, 13:19 PT: poll series 11:44–13:19, wchan and
ps state quoted) and `rung3-weights/RECORD.md` (the load
table for the same window).

**Applies to.** Every lane that backgrounds Blender (or any
heavy job) on primo and collects results asynchronously —
batteries, self-tests, verdict renders.

**Status.** Recorded — pending adoption into lane practice.

---

Provenance: rig-lessons ledger L-55 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-56 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-56 — A dormant kit flag can reference a material no palette defines: first enablement is the first test (2026-11-27)

**Lesson.** The party builder's glasses block had never been enabled
in any shipped spec. The first time a spec set `glasses: true`
(Petra, outfit re-pass), the build died with `KeyError: 'Glasses'` in
make_object: the block authors faces in a material named "Glasses"
that make_materials never created, because materials are
palette-driven and no palette carried the entry. Dormant code paths
in a spec-gated kit are untested by definition — every prior build
passing says nothing about them.

**Rule.** Before enabling a kit flag that has never been on in a
shipped build, grep the block for every material name it emits and
confirm each one is creatable (palette entry or a hardcoded
material). Treat the first enablement build as a probe: run it
alone, read its traceback as the flag's real debut, and only then
run the fleet.

**Evidence.** MoonDeep outfit re-pass lane, 2026-11-27 —
~/workspace/moondeep-outfit-repass-20261127/RECORD.md (BUILD
section, Petra) and evidence/out/build_repass_petra.log (the
KeyError) / build_repass_petra2.log (the cure: Glasses palette
entry (0.09,0.07,0.06) + Glasses added to the no-cull set; control
build still byte-identical to the cured GLB afterwards).

**Applies to.** Every spec-gated builder in the estate (party
builder today; the fleet builders share the pattern).

**Status.** Recorded — pending adoption into lane practice.

---

Provenance: rig-lessons ledger L-56 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-57 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-57 — Surface-hugging patches must clear the LOFT surface, not the section radii (2026-11-27)

**Lesson.** Wrenna's chest bib was sampled off the bodice's raw
torso-section radii + 0.017, intended as 17 mm of clearance. The
bodice loft itself inflates section radii by +0.013, so the bib's
true clearance over the surface it hugs was 4 mm — and at the bust
apex, where the bodice's bust displacement and the bib's sampled
copy of it disagree by fractions, the bib dipped under the bodice
in a jagged pale streak. Raising the sample offset to +0.021
(8 mm true clearance) cured the streak; two pinhead specks at the
apex row remain.

**Rule.** When a patch, panel, or applique is sampled off a lofted
surface, budget clearance from the LOFT's emitted radii (section
radii + the loft's own offset + every displacement term), never
from the raw sections. At displacement apexes (bust gaussian,
muscle bulges), hold at least ~8 mm; verify at judged size, not
from the numbers.

**Evidence.** MoonDeep outfit re-pass lane, 2026-11-27 —
~/workspace/moondeep-outfit-repass-20261127/RECORD.md (BUILD
section, Wrenna) and the before/after upper stills in
evidence/stills/wrenna_repass_outfit/ (streak in the first strike,
cured after the offset change; builder comment carries the
mechanism).

**Applies to.** Any builder code that lays one surface over
another: bibs, panels, sashes, straps, decals, armour plates.

**Status.** Recorded — pending adoption into lane practice.

---

Provenance: rig-lessons ledger L-57 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-58 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-58 — A tall accessory inside a measured object poisons height-normalized instruments (2026-11-27)

**Lesson.** Sable's mage hat lives in the Hair object. Once it was
added, the A10.1 battery's stock step0 read height 1.6494 →
1.8863 m, heads_tall 8.487 → 9.706, and its circumference rows
(bust/waist/hip, picked as fractions of height) all shifted —
waist read 0. The body had not moved at all: the GLB census
one-body proof showed positions/weights byte-equal, and
band-at-true-row (an absolute-row instrument) read bust 0.842,
exactly the cured value. The battery normalizes its measurement
rows by the tallest vertex of the whole import; a hat is a
legitimate tallest vertex.

**Rule.** When a change adds height inside a measured object
(hats, updos, horns, held props in a measured mesh), expect every
height-normalized reading to move and do not report it as a
regression or a fix. Judge the change with absolute instruments
(band-at-true-row, stream census, vertex compare) and name the
artifact in the record beside the shifted numbers.

**Evidence.** MoonDeep outfit re-pass lane, 2026-11-27 —
~/workspace/moondeep-outfit-repass-20261127/RECORD.md (BUILD
section, Sable + Gates) and evidence/out/battery_sable_repass.json
vs the cure lane's battery_sable_cured.json, with
evidence/out/census_glb_sable.json (one-body proof) and
evidence/out/band_sable_repass.json as the controls. Same family
as the L-27/L-28 chin-proxy artifacts.

**Applies to.** All battery-gated rig work; any instrument that
derives rows, bands, or scales from a whole-import extent.

**Status.** Recorded — pending adoption into lane practice.

---

Provenance: rig-lessons ledger L-58 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-59 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-59 — When the GPU driver wedges, Cycles-CPU instrument variants keep every gate moving (2026-11-27)

**Lesson.** Primo's NVIDIA driver wedged mid-lane (nvidia-smi
itself hangs; every Eevee process blocks in D-state — see L-55 for
the frozen-CPU-time tell). The lane lost no gate: the A10.1
battery's measurements are geometric and its renders are separable
(full mode, FRAMES=none), and sed-level Cycles-CPU variants of the
stills/bind instruments (engine CYCLES, device CPU, 24 samples, no
denoising) rendered everything the verdict packs and pixel
compares needed. Cured-side binds were re-rendered with the same
CPU instrument so comparisons stayed like-for-like.

**Rule.** On a GPU-wedged host, do not queue behind the driver:
(1) check whether the instrument's numbers need pixels at all —
if renders are evidence-only, run the no-frames mode; (2) for
renders that carry verdicts, switch the instrument copy to
Cycles CPU and re-render BOTH sides of any comparison with it;
(3) caption the packs with the substitution. Never mix engines
across a pixel comparison.

**Evidence.** MoonDeep outfit re-pass lane, 2026-11-27 —
~/workspace/moondeep-outfit-repass-20261127/RECORD.md (BUILD
section, environment incident) and build/{outfit_stills,face_
stills,bind_proof_moondeep}_cpu.py; driver2b.sh ran 41 render
steps, zero failures, after the Eevee driver2 wedged on its
first step.

**Applies to.** Every lane rendering on primo (or any host whose
GPU stack can wedge independently of the CPU toolchain).

**Status.** Recorded — pending adoption into lane practice.

---

Provenance: rig-lessons ledger L-59 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-60 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-60 — The A10.1 battery reports spine_bend under a different primary key: a gate that reads one key silently drops the pose (2026-11-27)

**Lesson.** `measure_battery.py` reports most poses' primary
skeletal measure as `achieved_skeletal_deg`, but `spine_bend`
reports `achieved_headframe_deg` (30.0 on the Solenne record
run). The mobile rig gate's first battery reader keyed only
on `achieved_skeletal_deg` and would have verdicted A10.1 on
four poses while the fifth — measured, in tolerance — never
entered the gate. A PASS computed over a silently shrinking
pose set is worse than no gate: it looks complete.

**Rule.** A gate reader over an instrument's output reads
every primary-measure key the instrument emits, by name, in
the open (the rig crate's `battery_gate` names both keys and
says why); a pose with an applied angle but no readable
achieved measure must fail the gate loudly, never vanish
from it. When an instrument gains a pose or renames a key,
the gate's key list is re-derived from the instrument, not
assumed.

**Evidence.** Commission C (mobile rig lane), 2026-11-27 —
battery JSON of engine job 9b2adfe9b531 (Solenne twin
derive): `spine_bend {applied_deg: 30, achieved_headframe_deg:
30.0, achieved_chord_deg: 20.3, ...}` beside four
`achieved_skeletal_deg` poses; gate fix in
`torogao-mobile-rig` `src/gate.rs` (`battery_gate`), proof
in `~/workspace/torogao-mobile-capability-20261127/RIG-RECORD.md`.

**Applies to.** Every gate/verdict reader over estate
instrument output (battery, census, bind proofs).

**Status.** Recorded — pending adoption into lane practice.

---

Provenance: rig-lessons ledger L-60 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-61 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-61 — In a builder-service, renders are failure-tolerant preview artefacts and measurements file before rendering (2026-11-27)

**Lesson.** The rig engine's first facade-driven derive
completed its twin builds, battery, and census, then hung
indefinitely in the face-stills step: its Blender sat in
D-state at zero CPU on primo's wedged NVIDIA driver (the
L-55/L-59 incident, same day). The gates never needed the
stills — but the job's design let a cosmetic render block
the whole derivation, and the pose bench wrote its
measurements only after rendering, so a wedged render would
have eaten gate-relevant numbers too.

**Rule.** In primo builder-services: (1) classify every step
as gate input or preview artefact; preview renders run
under a tight timeout (300 s in the rig engine) and their
failure degrades the job to "no stills", recorded in the
result as `stills_error` — never a hung or failed
derivation; (2) any bench that both measures and renders
files its measurements BEFORE the first render call
(`pose_render.py` now writes `result.json` immediately after
the displacement pass); (3) the service still refuses to
start on tool-hash drift — resilience is for runtime
weather, not for provenance.

**Evidence.** Commission C, 2026-11-27 — engine job
3dd8d9e3cb2b stalled at `face_stills.py` (Blender pid 12467,
07:03 elapsed, 00:00:00 CPU, D state) while primo's driver
was wedged estate-wide; cured in `tools/rig-engine/
rig_engine.py` (RENDER_TIMEOUT_SECS + stills_error) and
`pose_render.py` (result-first ordering); the post-reboot
rerun completed the full facade proof with stills in
~40 s (RIG-RECORD.md in
`~/workspace/torogao-mobile-capability-20261127/`).

**Applies to.** Every primo builder-service / job adapter
wrapping Blender instruments (rig engine today; gen seats
and future adapters by the same shape).

**Status.** Recorded — pending adoption into lane practice.

---

Provenance: rig-lessons ledger L-61 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-62 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-62 — Directional-gesture gates decompose the peak hand displacement (2026-11-27)

**Lesson.** Petra's inspection_point v2 (MoonDeep tranche 1) passed
its height and forward-reach checks — hand 453 mm forward at
shoulder height, curing v1's hip-height failure — while carrying
≈225 mm (≈26°) of lateral drift: a pure −x 80° local rotation on
her RightArm does not project to a straight-ahead world reach.
Checked only on height + forward, the drift is invisible; the
bound render reads as a forward open-hand gesture beside the head,
not a dead-ahead point.

**Rule.** For any gesture whose SHOULD names a direction, decompose
the evaluated peak-hand displacement (vs frame 0) into forward /
lateral / vertical components and gate each against the SHOULD —
never gate a directional gesture on magnitude or height alone.
Per-girl axis facts stay labelled per-girl (Petra's ≈26° is hers;
the decomposition rule is general). Extends L-52.

**Evidence.** MoonDeep animation tranche 1 resume, 2026-11-27:
bind_report pose probe for moondeep/petra/inspection_point v2 —
RHand (−210.5, −77.6, 937.6) → (−435.6, −530.7, 1438.3) mm
(Δ = −225 lateral, −453 forward, +501 vertical vs the ≈1490 mm
shoulder line); recorded in
~/workspace/moondeep-animation-tranche1-20261127/RECORD.md §8.6/§11
and verdict-packs/petra/PACK.md.

**Applies to.** Every code-authored gesture clip with a directional
SHOULD (points, salutes, reaches, waves) on any estate rig.

**Status.** Recorded — applied in the tranche-1 resume packs.

---

Provenance: rig-lessons ledger L-62 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-63 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-63 — A service launched through primo-ssh holds the channel for its lifetime; a brokered live-fire needs a numeric gap definition (2026-11-27)

**Lesson.** Two mechanism facts for any lane that runs a primo
service or waits on GPU headroom. (1) A long-lived process
launched with `nohup … &` inside a primo-ssh command keeps the
SSH channel open for the process's whole life — the launching
exec call hangs with it (observed: ~59 minutes) even though the
service itself is healthy and answering. Launch services via a
systemd user unit or `systemd-run --user`, never as a child of
the ssh command; and kill them by PID — `pkill -f '<pattern>'`
matches the remote shell's own command line and kills the
session first (the standing primo self-match trap, re-hit this
lane). (2) "Wait for a GPU gap" is not a procedure until the
gap is a number: this lane defined it as ≥20,000 MiB free VRAM
on the target card on two consecutive 60 s polls (the Qwen edit
route needs ≈17 GiB to load) and watched 25 polls; free VRAM
never rose above 3,965 MiB, so the gate recorded HELD-UNTESTED
with the tenants named instead of a forced job OOMing into a
saturated card and masquerading as a broker defect.

**Evidence.** Gen-seat broker commission, 2026-11-27:
~/workspace/gen-seat-broker-20261127/RECORD.md (Phase 0);
gap-watch log (25 polls, 16:20–16:45 PT) at primo
~/.local/share/pax/gen-seat-broker-20261127/gapwatch.log;
A6000 tenants at window start: gen seat 17,368 MiB (regen
lane), llama-server 6,608 + 20,148 MiB (rose seats).

**Applies to.** Every lane launching a primo service or gating
work on GPU headroom — broker, edit-route, and render lanes
alike.

**Status.** Recorded — pending adoption.

---

Provenance: rig-lessons ledger L-63 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-64 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-64 — A contract fixture must wait for EVERY upstream the worker can touch at job start (2026-11-27)

**Lesson.** The gen-broker contract fixture waited for the
broker and the stub gen seat to answer `/health` before
running tests, but not the stub edit broker. Under parallel
test load the edit stub's interpreter startup lagged, and
the broker's worker — which submits to the edit stub the
moment a job arrives — correctly reported "the edit broker
is unreachable: connection refused". The failures were
intermittent (2–3 of 18, varying by run) and read exactly
like a broker defect. The broker was right every time; the
fixture's definition of "up" was incomplete. A fixture is
up when every process the system-under-test can touch on
its first job is serving — enumerate them from the worker's
call graph, not from the test's own needs.

**Evidence.** Gen-seat broker Phase 1 lane, 2026-11-27 —
`~/workspace/gen-seat-broker-20261127/RECORD.md` (Phase 1,
Gates: harness flake note; failure text quoted there).
Cure: fixture waits for both stubs; after the cure, 3
consecutive full-suite runs green (18/18, ~3.4 s each,
against ~15 s with refusal retries before). Same family as
the T2 broker's harness flakes (T2-RECORD.md), which were
synchronisation gaps of the same shape.

**Applies to.** Every multi-process contract/stub harness
in the estate — brokers, seats, facades, builder services.

**Status.** Recorded — pending adoption into harness
practice.

---

Provenance: rig-lessons ledger L-64 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-65 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-65 — Wrapping a proven broker as a client preserves its fences; re-hashing its artefacts makes the wrap a verification seam (2026-11-27)

**Lesson.** Two mechanism facts from generalising the T2
pattern. (1) The gen broker validates edit documents by
calling the T2 broker's own parser as a library and
forwards the submitted document byte-for-byte — so the
T2 fences (Omni refused by name with its proof verdict,
unknown-field refusal, mask discipline) hold at the outer
surface verbatim, with no re-implementation to drift. A
wrap that re-implements the inner contract will diverge
from it; a wrap that calls it cannot. (2) The gen broker
recomputes the sha256 of every artefact the T2 broker
delivers and compares it against the upstream's reported
sha before delivering anything: the wrap is then a
verification seam, not a trust exercise. The stub
harness's BADSHA control (a deliberately wrong reported
sha) trips it by construction.

**Evidence.** Gen-seat broker Phase 1 lane, 2026-11-27 —
`~/workspace/gen-seat-broker-20261127/RECORD.md` (Phase 1);
contract tests `an_edit_document_is_validated_by_the_t2_parser`,
`omni_inside_the_edit_block_is_refused_with_the_t2_verdict`,
`omni_through_the_gen_broker_is_refused_and_creates_nothing`,
`an_edit_artefact_with_a_wrong_upstream_sha_fails_the_job`
in `crates/torogao-gen-broker/tests/contract.rs` (branch
`pax/gen-seat-broker-phase1-20261127` @ 446de6f).

**Applies to.** Any future broker/engine wrap in the
estate (facade registrations, seat generalisations,
builder-service adapters).

**Status.** Recorded — pending adoption.

---

Provenance: rig-lessons ledger L-65 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-66 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-66 — A pure-axis upper-arm rotation does not project to its world direction; compensate on the measured yaw component, and aim from the shoulder (2026-11-27)

**Lesson.** Petra's inspection_point v3 re-author (MoonDeep
tranche 1, Owner verdict 2026-11-27: v2 NOT admitted, "re-author
the point dead-ahead") measured the mechanism behind L-62's
drift on her cured rig. A pure −x local rotation on the RightArm
rotates about the bone's local flexion axis, whose world
projection is not the facing plane: the reach lands rotated
about the vertical. The compensating component is a measured
delta-y on the same joint (≈8.9 mm of lateral hand travel per
degree on Petra; δy = −14° centred her reach from −122.8 mm to
+1.4 mm lateral, and levelled it, −26 mm → +13 mm vs shoulder
height, at 538 mm forward). The delta-z component is a twist
about the arm's own axis and is laterally inert (≤0.4 mm/°) —
it cannot fix drift, whatever its sign feels like.

**Refinement of the measure (extends L-62).** L-62 decomposes
the hand's displacement vs frame 0; that travel figure conflates
the arm's rest hang with the reach direction. Petra's rest hand
hangs 102 mm inboard of her shoulder, so her travel-lateral read
≈225 mm (≈26°) while the reach direction itself (shoulder →
hand) erred 122.8 mm (13.2°). For an AIMING judgement (a point,
a reach at a target), decompose shoulder → hand against the
straight-ahead line through the posed shoulder; keep the
frame-0 travel decomposition for travel gestures. Both numbers
belong in the pack; the gate binds the direction.

**Generality.** The trap is structural, not Petra-specific: it
follows from the shared template's RightArm rest orientation,
so any girl's dead-ahead forward reach authored as a pure −x
rotation should be expected to drift the same way — tranche 1
contains no other dead-ahead reach (Wrenna's wave is a sideways
raise by design; Solenne's vow and Vesper's salute are
raise-to-chest gestures whose direction proofs matched their
SHOULDs), so no other tranche-1 clip is implicated. The
compensation MAGNITUDE is per-girl: re-measure on the serving
rig before authoring (Rule 4) — Petra's −14° is hers, proven on
her rig only. Applies to the left arm symmetrically in
structure; no left-arm reach has been measured yet.

**Evidence.** Petra point v3 lane, 2026-11-27: probe on
petra_cured.blend (sha256 ce40bdbc…) reproducing the v2 bind
exactly (f28 hand (−435.6, −530.7, 1438.3) mm), candidate scan
(δy dominant, δz inert), solved δy −14° re-measured at
(−311.4, −545.3, 1477.5) mm; v3 frozen (freeze b75d0bd8…).
Record: ~/workspace/moondeep-animation-tranche1-20261127/
RECORD.md §12; verdict-packs-v1/petra/PACK-ADDENDUM.md. The v3
bind itself is HELD-UNTESTED (primo GPU wedge, §6 pattern) —
the probe numbers above are pose measurements, not renders.

**Applies to.** Every code-authored forward-reach or pointing
gesture on any estate rig sharing the template armatures.

**Status.** Recorded — applied in Petra inspection_point v3
(probe-verified; bind pending GPU recovery).

---

Provenance: rig-lessons ledger L-66 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-67 (ledger line 2148) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-67
Ledger line: 2148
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

### L-67 — The contact read is carried by lock + lag + shadow, not by soft-tissue deformation: do not spend rig budget chasing squash (2026-11-27)

**Lesson.** Three independent estate measurements converge on
one mechanism. (1) The stills gate's candidate
deformation check (NS35-NC06: fire when pressed masses show
zero surface flattening) was **pruned with evidence** — it
fires on 7/7 known-good D-1 castings, because the estate's
conformed rigid bodies show no soft deformation at stills
scale and still read as contact. (2) The tolerance class is
invisible: post-cure interpenetration maxima of
1.4420–5.4582 mm produced 0 FAIL signatures in 7/7 castings,
while the visible class is an order larger (66 mm). (3) The
reference itself (Laplace3D, the D-196 bar) stages contact as
planted, drift-free anchor points with both bodies moving
around them, depth-correct occlusion, and contact shadow —
its soft-tissue content is a phase-locked *motion* channel
(see the L-18 addendum), not a contact squash. The
authoring consequence: contact quality is bought with lock
(shared driver curve, or offset-riding per L-32 — evaluated
deviation ≤ 0.08 mm in the Lana tranche's two-body acts),
with blocking-for-clearance plus the measurement gate for
penetration, and with lag discipline for the mass around the
contact — never with deformation modelling aimed at making
pressed flesh flatten. A rig-iteration proposal whose stated
purpose is contact *deformation* for stills-class verdicts
is spending against a pruned check.

**Evidence.** NS35-NC06 prune + anchors —
`~/workspace/custom-skills/local-animation-grammar-atlas/references/CHECKLIST-TWO-BODY-CONTACT.md`;
contact grammar of the bar —
`~/workspace/laplace-hybrid-20261127/STUDY.md` (contact/camera
section); synthesis in
`~/workspace/moondeep-scene-adaptation-20261127/ADAPT-LAPLACE3D.md`
§2.2.

**Applies to.** Every two-body authoring and rig-iteration
lane, all fleets; MoonDeep's adaptation mapping (T4/T5/T6)
is written on this law.

**Status.** Recorded — pending adoption into two-body
authoring practice.

---

Provenance: rig-lessons ledger entry L-67 at ledger line 2148 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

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

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-70 (ledger line 2227) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-70
Ledger line: 2227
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

### L-70 — A platform technique tag undercounts its medium: census by union, with the overlap measured (2026-11-27)

**Lesson.** Danbooru's `live2d` tag captured only **2 of the 6**
samart animations the Owner has favourited — taggers cannot see
the authoring tool in a rendered video, so the technique tag is
applied sporadically while the artist and format tags are
reliable. A corpus built on a technique/medium tag alone
silently drops most of the corpus. The census discipline that
holds: build the corpus as the **union** of (artist census ×
animated formats) and (technique tag), and state the measured
overlap in the record — the overlap ratio is itself the
evidence of how much the tag undercounts.

**Evidence.** Live2D adaptation study —
`~/workspace/moondeep-scene-adaptation-20261127/ADAPT-LIVE2D.md`
§1 (samart: 270 posts, 14 animated, 2 live2d-tagged; Owner's
favourites: 822 total, 816 animated, 52 live2d-tagged, 6 samart
of which 2 live2d-tagged; all counts mechanical via the
Danbooru connector, pagination to exhaustion).

**Applies to.** Any corpus census keyed on a technique, medium,
or tool tag on any booru/index (Live2D, Spine, MMD, Blender) —
and, by shape, any metadata census whose classifying tag is
applied by third parties who cannot observe the property.

**Status.** Recorded — adopted in the study's own census;
pending adoption into corpus-intake practice.

---

Provenance: rig-lessons ledger entry L-70 at ledger line 2227 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-71 (ledger line 2255) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-71
Ledger line: 2255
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

### L-71 — Re-binning a fine-grained layered rig to ≤9 plates: bin by motion coupling, not anatomy (2026-11-27)

**Lesson.** Live2D scene models carry 50–150 drawables; Route C
caps a girl at ≤9 plates. The re-binning decision — what merges
into one plate — determines what can still move independently
afterward, and the rule that preserves the motion is: **merge
parts that share a driver and a phase; never merge parts whose
phases differ**, even where that splits an anatomical unit
(hair mass vs bust vs hips stay separate plates; a forearm and
its sleeve, driven together, merge free). Binning by anatomy
merges across phase boundaries and bakes the reference medium's
secondary-motion grammar out of the adaptation before a single
curve is authored.

**Evidence.** Live2D adaptation study —
`~/workspace/moondeep-scene-adaptation-20261127/ADAPT-LIVE2D.md`
§2.1–2.2, §3.1 (decomposition and parameter/phase structure of
the medium, mapped onto DECISIONS A1's ≤9-plate cap).

**Applies to.** Every Route C plate decomposition (MoonDeep
first); any future adaptation of a finer-grained layered rig
(Spine, Live2D, MMD-to-plates) to the plate budget.

**Status.** Recorded — pending adoption at the first scene-class
template build.

---

Provenance: rig-lessons ledger entry L-71 at ledger line 2255 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-72 (ledger line 2281) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-72
Ledger line: 2281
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

### L-72 — A reference medium's live simulation transfers only as baked, limiter-passed curve data (2026-11-27)

**Lesson.** Live2D's secondary motion (bust/hair/cloth) is a
runtime pendulum simulation — continuous, stateful, and
therefore nondeterministic across runs in the shipped sense.
D-1397 forbids that in shipped clips. The transfer route is:
simulate or hand-author the secondary motion **once**, sample
it to keys, freeze it as `torogao-motion-clip/2` curve data,
and pass it through the estate's existing authoring discipline
— Fritsch–Carlson limiting + sign clamp (L-19), tier law
(L-20), key-exact sampling (L-33) — with loop closure exactly
0.0 including the secondary channels (a physics channel whose
end state differs from its start state clicks at the seam
exactly like a pose channel does). The grammar survives the
bake (phase lag and overshoot are properties of the sampled
curve); the simulation does not, and must not be reintroduced
as a runtime system to "get the physics back".

**Evidence.** Live2D adaptation study —
`~/workspace/moondeep-scene-adaptation-20261127/ADAPT-LIVE2D.md`
§2.2, §2.4, §3.1; estate precedent L-18 (the Laplace lag
belongs to secondary systems and is carried as authored
follow-through, 4 f at 24 fps).

**Applies to.** Any adaptation from a simulation-driven medium
(Live2D physics, Spine physics, cloth/hair sims in 3D
references) into frozen estate clips.

**Status.** Recorded — pending adoption at the first scene-class
template build.

---

Provenance: rig-lessons ledger entry L-72 at ledger line 2281 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-73 (ledger line 2335) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-73
Ledger line: 2335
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

### L-73 — Across every reference medium, the scene is a sequencer programme of loop-closed modules, not a clip: invest in the sequencer and the module library first (2026-11-27)

**Lesson.** Three independent adaptation studies of three
different scene media converge on the same structural fact,
which none of them states in this general form alone. In
Censor (Spine panels), a scene is a pose-state machine whose
transition handler carries the bookkeeping (L-68). In the
Live2D corpus, a scene is a chain of seamless loops joined by
motion fades, and even interactivity re-authors as a chained
clip sequence on a sequencer. In Laplace3D, a scene is a
continuous take that the estate's route can only carry as
chained frozen modules under a shot-plan, with the arc
(build → peak → afterglow) living in the module order, not in
any module. The general law for MoonDeep: **a scene is a
programme the sequencer runs over a library of loop-closed
modules, with state and bookkeeping at the joins** — it is
never a single long clip. The investment consequence follows:
scene-programme money goes first to the sequencer (state
machine, hook discipline, chain joins) and to the first
module of each class; per-scene cost after that is a
library-amortisation curve, which is why all three studies'
variant prices fall steeply after the template (Censor
≈1.5–2.5 ld first girl → ≈1–1.5 ld further girls; Live2D
Class B 4–6 ld template → 1–2 ld variant; Laplace S2 3–5 ld
first-in-class → 2–3 ld subsequent). A scene budget that
prices scenes as independent clips misprices the programme
in both directions — too cheap for the first of each class,
too dear for every one after.

**Evidence.** Synthesis of the three adaptation studies,
2026-11-27 —
`~/workspace/moondeep-scene-adaptation-20261127/SYNTHESIS.md`
§1, §4, with per-study sources: ADAPT-CENSOR §§2.2, 3.1
(state machine + per-scene prices); ADAPT-LIVE2D §§2.3, 3.2
(loop chains; template/variant prices); ADAPT-LAPLACE3D
§§4 (T2/T11 chaining), 4.2 (S1/S2/S4 prices) — all in the
same folder. L-68 is the single-medium (Censor) form of the
bookkeeping half of this law; this entry is its cross-medium
generalisation, recorded at synthesis time.

**Applies to.** MoonDeep scene authoring and budgeting on
Route C; any future estate scene system adapted from a
state-machine, loop-chain, or continuous-take reference
medium.

**Status.** Recorded at synthesis — pending adoption into
the Descent scene-sequencer design. (Numbering note: L-69
stands unassigned in this ledger as found on 2026-11-27 —
a residue of the L-67/L-68 collision renumbering recorded
above; this entry takes L-73, the next number after the
ledger tail, rather than back-filling.)

---

Provenance: rig-lessons ledger entry L-73 at ledger line 2335 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-74 (ledger line 2387) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-74
Ledger line: 2387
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

### L-74 — Retarget channels are pose-local: solve with the parent-RELATIVE rest rotation, and gate on a synthetic fixture before trusting any trajectory (2026-11-27)

A world-space-delta retarget that converts to clip channels with
each bone's armature-space `matrix_local` double-counts every
parent's rest orientation: frame-0 channels come out holding
rest-orientation quaternions (Spine −90° X) instead of pose-local
rotations, and the bound frame 0 sits 528 mm of vertex displacement
away from where it should. The cure is one factor —
`R_rest_rel = parent.matrix_local⁻¹ @ bone.matrix_local` — plus a
fail-closed self-check inside the retarget (reset pose, re-apply
channels binder-style, frame-0 bone-head error ≤ 5 mm) and a
binder-faithful probe whose frame-0 vertex displacement must land
on the known authored-rest signature (≈57 mm mean for the MoonDeep
rigs) before any trajectory number is believed. Calibrate the
whole path on a synthetic BVH whose FK ground truth is analytic:
on the mocap-bridge fixture the corrected path measured planted-
ankle drift 0.0 mm, peak frame exact, and an amplitude ratio of
0.9614 that is exactly the hips/limb scale — rotation-exact
transfer means absolute reach scales by the target's limb ratio,
so judge technique clips in angle space. A planted +3-frame shift
control must move the phase metric by exactly +3 while drift and
peak height stay invariant; it caught a broken correlation
estimator (read +1/−4 on a 0/+3 truth) before it could certify
anything.

**Evidence.** Mocap-bridge spike, 2026-11-27 —
`~/workspace/mocap-bridge-spike-20261127/RECORD.md` §§2–3, with
`evidence/calibration_verdict.json` (measure.py) and the frozen
calibration clip (freeze `e3affe93…`) in the same folder.

**Applies to.** Any BVH/mocap retarget onto estate rigs
(mocap-authoring bridge, Descent technique clips); any channel-
space conversion that ends in pose-bone local rotations.

**Status.** Recorded at spike close — the back half is adopted
with the fixture as its standing gate (RECORD §6); the front
half (video → GVHMR) is unproven pending primo GPU recovery,
Owner SMPL-X provisioning, and an Owner go-ahead on the GVHMR
repo (execution-risk flag).

---

Provenance: rig-lessons ledger entry L-74 at ledger line 2387 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-80 (ledger line 2597) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-80
Ledger line: 2597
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

### L-80 — A pose-delta instrument reads the channel rotation directly: q_rest⁻¹ · q_posed IS the local rotation; conjugating it fabricates axis coupling (2026-11-27)

**Lesson.** The D7 finger battery's first achieved-angle measure
conjugated the delta quaternion (q0⁻¹ · qd · q0) "to express it in
the rest frame" — and manufactured a phantom: oblique bones
apparently spilled rotation across axes and under-achieved their
drives (Thumb CMC 30.28° of 45°, Pinky MCP 79.85° of 85°). An
entire limit-calibration grid search was run against the phantom
before a conformance positive control exposed it: drive a joint
past a known Limit Rotation clamp and read what the constraint
actually holds. With the corrected read (the delta IS the channel
rotation; take its euler directly), conformance is exact to 0.1° —
150° demand → 90.0 held, 60° → 12.0, −130° → −100.0 — and every
sweep achieves its applied angle exactly. The calibration detour
is struck in the lane record, not silently dropped.

**Rule.** Any instrument that measures a rotation delta ships, in
the same session, a known-clamp positive control whose expected
reading is derived independently of the instrument. A delta read
in the wrong frame manufactures coupling precisely on the oblique
bones (thumbs, shoulders) where coupling stories are most
believable — that is what makes the bug dangerous.

**Applies to.** Every pose/rotation measurement in the estate
(batteries, retarget solvers, clip validators).

origin_lane: NTRanch (moondeep D7 finger rung) · content_label: sfw

**Evidence.** `~/workspace/moondeep-finger-rung-20261127/RECORD.md`
§5 + `evidence/` (battery JSONs, conformance block).

**Status.** Recorded.

---

Provenance: rig-lessons ledger entry L-80 at ledger line 2597 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-81 (ledger line 2630) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-81
Ledger line: 2630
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

### L-81 — MoonDeep template hands already carry full finger chains and clean segmented weights; the D7 rung was proof + limits, not construction (2026-11-27)

**Lesson.** Tranche-1 §8.1 recorded "fingers are outside the clip
namespace — no finger channels; gesture hands read stiff" and the
estate (reasonably) commissioned a finger CONSTRUCTION rung. The
census found the construction already present: the 54-bone
armature is 24 body + 30 finger bones (5 fingers × 3 segments × 2
hands) with plausible phalanx lengths; the body mesh has real
separated finger geometry whose dominant weights map to the
correct chains; weight statistics are template-identical across
all fingers (Hand 133 verts / 73.6 mass; seg1 36 / 25.8; seg2
36 / 24.0; seg3 49 / 43.0); the axis probe agrees across Solenne
and Wrenna to ≤ 0.16 mm over all 90 joint/axis readings;
single-finger curls move other fingers' vertices by 0.0 mm
(weight isolation); outfit meshes carry no finger weights beyond
the cuff, so finger poses cannot tear outfits. What was missing
was never geometry — it was proven range and joint limits.

**Rule.** A namespace absence ("no channels address X") is not a
rig absence. Before commissioning construction on any body part,
census the part: bones, geometry, weight mapping, cross-talk.
The cheap failure this avoids is building a second articulation
on top of a sound first one.

**Applies to.** MoonDeep party-template hands (Solenne + Wrenna
measured; per-girl verification required before extending the
claim — the template makes it likely, not proven, for the other
five). Not asserted for other lineages.

origin_lane: NTRanch (moondeep D7 finger rung) · content_label: sfw

**Evidence.** `~/workspace/moondeep-finger-rung-20261127/RECORD.md`
§2 + `evidence/` (censuses, probes, battery JSONs).

**Status.** Recorded.

---

Provenance: rig-lessons ledger entry L-81 at ledger line 2630 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-82 (ledger line 2666) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-82
Ledger line: 2666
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

### L-82 — Thumb opposition on the MoonDeep template is a ~100° CMC Z sweep; flexion past ~20° fights it (2026-11-27)

**Lesson.** The finger law's first thumb CMC opposition range
(±45°, from anatomical intuition) failed the battery's grip gate:
best thumb-tip reach 61.8 mm against a ≤ 45 mm gate, in both
flexion-heavy variants. A measured envelope grid on the un-limited
rig (fingers at grip curl, CMC swept X × Z) found opposition is
Z-dominant and long: (X 0°, Z −100°) → tip-to-Index2 17.4 mm;
(X 0°, Z −80°) → 23.6 mm; (X 20°, Z −100°) → 33.2 mm; X ≥ 40°
degrades reach at every Z. The builder's thumb rests splayed far
from the palm, so the saddle sweep that carries it across is
~90–100°, not ~45°. Law rev.2 sets CMC Z to [−100, +15] right /
[−15, +100] left; the grip then passes at 17.4 mm (Index2) /
39.9 mm (Middle3).

**Rule.** An opposition (or any functional-reach) range is a
measured envelope property of the specific construction, never
an anatomy-textbook number. When a functional gate fails, grid
the envelope on the un-limited rig before touching the limits —
the grid says which axis does the work and how far it must go.

**Applies to.** MoonDeep template thumbs (both girls probed;
per-girl envelope required elsewhere).

origin_lane: NTRanch (moondeep D7 finger rung) · content_label: sfw

**Evidence.** `~/workspace/moondeep-finger-rung-20261127/RECORD.md`
§3–§4 + `finger_law.json` (envelope table cited in the law).

**Status.** Recorded.

---

Provenance: rig-lessons ledger entry L-82 at ledger line 2666 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-83 (ledger line 2697) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-83
Ledger line: 2697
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

### L-83 — Gate skin strain on distribution shape, not a bare maximum: at a healthy hinge, stretch concentrates in a handful of dorsal joint-crossing edges (2026-11-27)

**Lesson.** The D7 battery's first strain gate (intra-finger max
≤ 0.35) failed every healthy seg2/seg3 joint on both girls.
Autopsy of the worst edges at full curl: the stretch lives in
≤ 6 dorsal edges crossing the joint (rest 9–12 mm, +3.4…+5.1 mm,
signed strain +0.37…+0.48) — the dorsal skin pulling taut over
the knuckle, exactly what linear-blend skinning does with no
spare dorsal material — while flexor-side crease edges compress
−0.30…−0.37 (folding, not tearing) and the p95 over ALL intra
edges is ≈ 0.0. A bare max cannot tell this from a tear; the
distribution can: the failure shapes are p95 rising off ≈ 0
(broad weight failure) or a single edge ≫ 0.5 (a true tear).
Final gates: stretch max ≤ 0.50 AND stretch p95 ≤ 0.10 (single
joint) / ≤ 0.35 (full fist); compression reported, not gated.
Companion trap: inter-finger WEB edges (rest 2.7–5.9 mm between
adjacent finger bases) stretch 8–20 mm in absolute terms when one
finger curls alone — as a relative strain they swamp any metric;
class them separately and gate them in absolute mm.

**Rule.** Set strain gates from a measured distribution on a
known-healthy articulation (max, p95-over-all-edges, worst-edge
autopsy) — never from a round number. Extends L-44's
distribution discipline from colour to skin.

**Applies to.** Any bend battery / posed-strain gate in the
estate.

origin_lane: NTRanch (moondeep D7 finger rung) · content_label: sfw

**Evidence.** `~/workspace/moondeep-finger-rung-20261127/RECORD.md`
§4 + `evidence/` (battery JSONs carry per-class stretch max /
p95 / compression for every check).

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry L-83 at ledger line 2697 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-01 (ledger line 2735) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-01
Ledger line: 2735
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

**2026-11-28 — Under the GPU-driver wedge, every GL path is a trap; Cycles CPU + GLX-less Xvfb are the working rig lanes.** A Blender Workbench probe parked in D state on the wedged NVIDIA driver (`os_acquire_rwlock_write`), and two Xvfb servers wedged identically at startup — Xvfb probes GLX, which touches the driver lock. Working configuration for the whole ache-companion spike: official Blender, Cycles CPU only (24 samples, 4 threads, ~1.5–3.5 s/frame at 480×960), and evidence Xvfb started with `-extension GLX`, after which it ran clean. Never SIGKILL the wedged processes; they clear at reboot.

**Applies to.** Any rig/render/evidence work on primo while the 620.73.04 wedge stands.

origin_lane: NTRanch (ache Lana companion spike) · content_label: sfw

**Evidence.** `~/workspace/ache-lana-ui-20261128/RESULTS.md` (Incidents).

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-01 at ledger line 2735 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-02 (ledger line 2747) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-02
Ledger line: 2747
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

**2026-11-28 — Finger-gun authoring: after a ~85° arm pitch, child-bone local-x rotations act as world yaw; verify aim on the evaluated mesh, not the tight crop.** On Lana's rung-2 rig the finger-gun aim (RightArm Euler x−85, proven numerically: upper-arm direction (−0.20, −0.97, −0.16), forward = −y) read as "sideways" in the standard tight binder framing — foreshortening plus the forearm's local-x bend swinging it in the frontal plane. The measurements that settled it: pose-bone matrix directions *and* evaluated-mesh vertex centroids per bone (hand centroid (−0.52, −0.51, 1.38), forward of the chest), plus one wide-angle render where the gun shape (thumb up, index extended, three curled) is unambiguous. Authoring corollary: keep forearm/hand pitch small on a fully-raised arm, and judge a pointing gesture from a wide shot + centroids before re-authoring.

**Applies to.** Any large-pitch arm gesture authored in delta-Euler clip space (pointing, waving, reaching) on estate rigs.

origin_lane: NTRanch (ache Lana companion spike) · content_label: sfw

**Evidence.** `~/workspace/ache-lana-ui-20261128/RESULTS.md` (Rule 10 section); clips `lana/companion/finger_gun.t1` freeze `ce7b6617…`; audit `tools/audit_companion_clips.py` PASS.

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-02 at ledger line 2747 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-03 (ledger line 2759) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-03
Ledger line: 2759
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

**2026-11-28 — Subdivision vs appliqué geometry: uncreased Catmull-Clark melts authored motifs into ovals; full-strength creases on the motif-material edges hold them.** On Wrenna's dressed rig, shade-smooth + Subsurf L1 (live modifier after Armature, cage untouched) smoothed every body/dress surface cleanly but destroyed the outfit's flat appliqué: hem diamonds lost both points (read as red ovals), the cuff zigzag collapsed to a band with dots, the belt buckle rounded into a blob. The cure was not excluding the motif meshes — it was setting `crease_edge = 1.0` on every edge of the motif-material faces (TrimR diamonds/zigzag, Buckle plate, Belt strap) before subdividing: diamonds, zigzag teeth and the buckle plate all held at judging size while the fields between stayed smooth. Two corollaries: (1) judge a smoothing pass on the *motif crops*, not the full frame — the melt is invisible at full-frame size and total at 3×; (2) a GLB exported with the Subsurf modifier applied silently loses ALL morph targets (Blender glTF exporter), so the live-modifier .blend is the candidate of record and a promotion-grade GLB needs a bake-subdiv-into-shape-keys pass. Proof binding survived untouched by construction and by measurement: cage frame-0 displacement reproduced the rig of record exactly (56.79 mm mean / 223.4 mm max), LIP 6/6.

**Applies to.** Any smoothing/subdivision pass over rigs carrying flat appliqué, trim, insignia or plate geometry (all MoonDeep girls' outfits, armour decals, emblem plates) — crease the motif edges first, and never treat an apply-modifiers GLB export as rig-complete without a morph-target census.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/moondeep-finished-render-20261128/smoothing/RECORD.md` + `applique_evidence_f048.png` (orig/v1/v2 crops) + `gates/` (bind_check, zone, census JSONs).

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-03 at ledger line 2759 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-04 (ledger line 2771) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-04
Ledger line: 2771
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

**2026-11-28 — Trace a brief's percentage to its instrument before commissioning a cure; a re-author's frame 0 is the predecessor's frame 0; Hermite phrasing reaches the frozen format by baking to per-frame linear keys.** Three lessons from the greeting_wave v3 lane. (1) The commission carried "elbow pivot at 22–25% of expected arc vs 67–99% healthy" as a rig/clip defect. Traced to its source, the figure is the 2D plate compositor's shoulder pivot-disc wedge-fill coverage (Descent playback record), not elbow travel: measured three ways on the rig of record, v2's key demand equals the evaluated skeleton to 0.003° at every frame and the mesh follows the waggle azimuth at 102% (28.9° vs 28.5° peak-to-peak) — there was no elbow deficit; the stiffness was all phrasing (linear keys, fixed flexion, no anticipation/overshoot/settle, synchronous head). A percentage quoted without its instrument manufactures a defect and mis-aims the cure. (2) The first v3 bake started the forearm/hand at the gesture's *working* pose (authored −14/−8) instead of authored zero — frame 0 silently diverged from v2's frame 0 on the whole clip's entry pose; caught only because frame-0 identity against the predecessor was checked key-by-key on all 40 channels. A re-author inherits the slot's entry frame exactly; working poses ramp in from it. (3) The frozen clip format's evaluators (Rust H1, playback performer, Blender binder) support linear/step only, but fluid phrasing still ships exactly: author Hermite curves with Fritsch–Carlson limited tangents (L-19), bake to per-frame linear keys — every performer samples integer frames, so performed frames reproduce the authored curves bit-for-bit, and deterministic springs (240 Hz fixed-step) bake the same way. No format change, no automatic modes in frozen data.

**Applies to.** Any defect claim carried in a brief (name the instrument or re-measure before building); any clip re-author/version bump (frame-0 identity check is a gate, not a nicety); any fluid re-author on the torogao-motion-clip/2 format estate-wide.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/moondeep-greeting-fluid-20261128/RECORD.md` (§§1–4) + `evidence/` (demand/measure JSONs, pivot census); v3 freeze `c70eda0e…`; v2 freeze `431041b3…` (re-freeze control reproduced exactly).

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-04 at ledger line 2771 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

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

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-06 (ledger line 2795) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-06
Ledger line: 2795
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

**2026-11-28 — Baking a post-Armature Subsurf into shape keys: per-configuration evaluated captures carry every morph exactly; judge a GLB's binding by its peak, not its mean.** Wrenna's promoted smoothing needed the Catmull-Clark surface baked into the base mesh AND all 36 Fac_* keys (the glTF exporter drops morphs when it applies a Subsurf itself). The route that works: for each key configuration (Basis, then each key solo at 1.0), capture the evaluated surface with the Armature modifier disabled — pure Subsurf(cage+key) — take the Basis capture's full mesh as the new base, and write each key's captured positions as that key's data. Vertex order held by construction (fixed cage topology → identical CC ordering per configuration) and was *proven*, not trusted: per-morph displacement statistics against the live-stack surface gave max-displacement ratio 1.000 for all 36 morphs on both the baked blend and the re-imported GLB, with read-back deviation 0.0 and weight sums exactly 1.0. Three corollaries: (1) baking a post-Armature modifier reverses the skinning/subdivision order (LBS now acts on the subdivided verts instead of subdividing the skinned cage) — measured negligible here (bind max identical at 222.7 mm, mean −0.04 mm) but it must be named and measured, never assumed away; (2) a GLB's proof-binding mean drops ~9–13% through the export/import round trip (top-4 influence truncation + split-vert distribution) while the max stays exact — the rig-of-record GLB as control showed the same drop (56.79 → 51.44 mean, max 223.4 exact), so a GLB is judged by peak displacement and its mean ratio to its own blend, never by raw mean against cage figures; (3) Blender's glTF exporter writes all-white COLOR_0 when no material consumes vertex colour — the rig of record's GLB is identically white, so white COLOR_0 is parity, not a bake defect; the real `Col` data lives in the blends.

**Applies to.** Any promotion-grade GLB bake on estate rigs (all MoonDeep girls, canonical-base exports): modifier stacks sitting after the Armature, morph-carrying exports, and any GLB binding verification.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/moondeep-finished-render-20261128/smoothing/RECORD.md` (PROMOTION section) + `smoothing/promoted/gates/` (bake_report, census_blend_promoted, census_glb_promoted, probe ×3, zone ×2 + lip_slots, bind_check ×3 incl. the rig-of-record GLB control).

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-06 at ledger line 2795 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-08 (ledger line 2819) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-08
Ledger line: 2819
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

**2026-11-29 — A gate-semantics change silently orphans every surface that describes it, and a live test is only as current as the binary it spawns.** When ache's decide() semantics changed from clamp to refuse-outright (D7), the gate's own suites went green while both companion surfaces still (a) described clamping in their panel copy and (b) rendered the new refusal as a raw machine code at normal severity — the surfaces were never re-audited against the new semantics, because nothing in the gate's test suite looks at them. Corollary found the same morning: the desktop companion's live tests spawn the ache server from the primo mirror's build directory by default, so a stale mirror binary made the planted over-ceiling test receive a *clamped allow* from old code — a 35/36 baseline that was purely an instrument-provenance failure (pointing ACHE_SERVER at a server built from the worktree under test restored 36/36). Rules: (1) any change to a gate's decision semantics carries a named re-audit of every user-facing surface's copy and severity mapping for the affected outcomes, in the same tranche; (2) a live/integration test's server binary is part of the test fixture — build it from the tree under test, or record which build it is; a green run against a stale binary verifies the old program.

**Applies to.** ache and every estate MCP with a user-facing surface (companion apps, panels, TUI copy), and any live-test harness that spawns a sibling binary by path.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/lana-ache-ux-20261129/BUILD-LOG.md` (Phase 1 G1 + Phase 2 baseline findings and gates); primo lane tree `~/.local/share/pax/lana-ache-ux-20261129/` (rig drives g1_before/g1_after, evidence stills).

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-08 at ledger line 2819 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-09 (ledger line 2831) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-09
Ledger line: 2831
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

**2026-11-29 — L-45 adjudicated: the Rust clip evaluator reads segment-START interp; the Blender proof binders read segment-END and never evaluate Hermite.** A two-segment probe clip (cubic segments, final key step per format law) discriminates the readings mechanically: hand-computed start-key Hermite gives f12=132, f36=114; the bind_proof-lineage `sample_keys` gives f12=120 (linear), f36=240 (final segment held at its start value). `torogao-runtime::clip_eval` returned exactly 132/114. So the L-45 seam-hold defect is confined to the Blender proof route (which also flattens every cubic channel to piecewise-linear); the frozen format and the runtime evaluator were never defective. Rule: any proof render must name its sampler, and verdict renders go through an Appendix-C sampler twin-verified against the runtime evaluator. (LANA IDLE.T2 lane; probe + full record in `~/workspace/lana-model-animation-20261129/idle-t2/evidence/l45-adjudication.txt`.)

**Fritsch–Carlson tangents cannot be stored on rotation channels.** FC's limiting zeroes a key's tangent wherever adjacent secants change sign or a segment is flat — at every extremum and rest-adjacent key of a sparse euler table — and the format validator refuses any rotation value or tangent with norm² == 0.0 (TG-CLIP-ZERO-QUATERNION). Symmetric straddle keys fail identically (zero secant between them). Estate practice is consistent: all 72 Lana clips author joint channels linear-only; cubic lives on scalar channels. Where cubic rotations are required, the workable scheme is cyclic Catmull-Rom tangents (FC's initialisation, un-limited) with extremum keys shifted +1 f where symmetry would zero them, deviation against the unstorable FC reference measured and reported (this lane: 0.10–1.54°, worst on the channel whose rest boundaries FC distorts most). A channel that is flat across the loop seam additionally needs real (if micro) motion authored there — a step edge segment into a hold reads as a velocity snap under measurement (0.314 °/f trip) where a slow drift passes at 0.010 °/f.

**A velocity-continuity gate is cheap and catches what censuses cannot.** Sample the periodic curve at 8× clip rate; budget: join and seam velocity steps ≤ 0.25 × channel peak speed; a planted linear corner and a planted step must trip at > 0.50 × peak (this lane's control tripped at 1.000 × peak on both plants). The same gate on the linear-authored predecessor clip trips exactly where the eye would look: the glance onset (step = 1.00 × peak) and the seam. An integer-frame-only evaluator can still anchor fractional sampling: a bit-exact Python twin (digest equality over 194 ticks × 48 channels, both rates) proves the fractional path is the same mathematics.

**Applies to.** Every estate clip lane using torogao-motion-clip/2 (hand-animation programme, companion/ache surfaces, future rigs); the FC/validator interaction binds any girl's clips, the drift cure and glance numbers are Lana's.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/lana-model-animation-20261129/BUILD-LOG.md`; `idle-t2/evidence/` (l45-adjudication.txt, velocity_r24/r30/control/t1.txt, census_range_twin.txt); probe `idle-t2/probe/l45_probe.clip.json` (freeze f332b5d8…).

**Status.** Recorded.


---

---

Provenance: rig-lessons ledger entry U-09 at ledger line 2831 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-10 (ledger line 2848) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-10
Ledger line: 2848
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

**2026-11-29 — A Blender glTF round trip inflates morph censuses; a no-edit round-trip control is required before any census delta is attributed to an edit.** Exporting Lana's admitted rig through Blender 5.3 with zero edits changed moved-vertex counts on 15+ morphs (Fac_Eye_MidUp/Down 792→985, Fac_Ebr_* 64→84, Fac_Tear_Sheen 64→96, Hair_Swing_* 2256→2945, Bust_* 852→1188): Blender's exporter re-encodes morph targets densely through the evaluated path, lifting sub-epsilon delta entries at multi-bone vertices over the census threshold, and splits vertices at UV/normal seams (Body 15355→16680 exported verts). Basis positions survive to ≤2e-7 m. In the proportion-dial build, every candidate count increase except one (+8 split verts on Bust_*, the intended propagation) was round-trip artefact, isolated only because the control existed. Rule: any census comparison between an authored GLB and a Blender-exported GLB runs a zero-edit export of the source in the same session and diffs against THAT baseline, never against the authored file. Corollary found the same session: Blender's glTF importer generates a unit "Icosphere" object that is absent from the GLB binary (no node, no string) — instruments that sum over all mesh objects (the crate bend battery's area) silently include it; it is pose-invariant so it cancels in deltas, but absolute area figures carry it. Exclude by name in renders; delete before export.

**Applies to.** Every estate rig lane that censuses morphs across a Blender boundary (meshfit gates, facestate censuses, factory intake), and any area-summing Blender instrument.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/lana-proportion-dials-20261129/BUILD-LOG.md` (round-trip control + census artefact isolation); `census-roundtrip.json` and `lana_roundtrip_control.glb` in the same tree.

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-10 at ledger line 2848 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-11 (ledger line 2860) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-11
Ledger line: 2860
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

**2026-11-29 — Proportion dials via additive shape keys: propagate the field into every key block as K′ = K + d(K) − d(B), and gate the endpoints, not the middle.** Blender's additive key algebra cannot make a dial exact at every value; the workable standard (the mesh-preview lane's per-block warp, productised) leaves the Basis untouched, stores dial blocks as B + d(B), and rewrites every pre-existing block K to K + d(K) − d(B), where d is the full proportion field evaluated at each block's own positions. Consequences, measured on Lana: at dial 1.0 every morph's evaluated delta is exactly the warped delta W(K) − W(B); at dial 0 the geometry and every morph's moved-vertex pattern are the admitted rig's; morphs whose support lies outside the field's reach stay bit-identical, which is what keeps sparse-count cross-checks (Fac_Eye_Close = 305) valid as dial-rig gates at both ends. The admitted cost is at the dial-0 end for morphs inside the field: their stored deltas differ by the local warp factor (here ≤2.2 mm on the body, 20.4 mm on long hair-swing deltas crossing a band gradient) — name it in the record rather than discovering it at census time. A warp field re-derived from recorded parameters must be verified against a fingerprint the target numbers do NOT determine (here the shoulder read, sitting in the bust falloff's tail, discriminated the falloff reading: reach-from-centre + smoothstep reproduced 0.2848 vs the recorded 0.2837; the width-beyond-plateau reading read 0.3130 while still hitting both targets).

**Applies to.** Every proportion-dial build in the fleet-standard dial set (Bust/Hip now; Shoulder/Leg/WaistHeight/HipHeight next) and any future warp-field propagation into shape-key stacks.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/lana-proportion-dials-20261129/BUILD-LOG.md` (construction + field derivation tables); `measurements.json` in the same tree; field script `scripts/field.py`.

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-11 at ledger line 2860 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-12 (ledger line 2872) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-12
Ledger line: 2872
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

**2026-11-29 — A vertical proportion dial that must move a silhouette landmark is a monotone warp, never a bump.** A z-bump at the waist (amplitude 0.094 H at the centre, smoothstep falloff) moved the waist cross-section up correctly in geometry but the silhouette's waist argmin read only 0.6517 of the 0.6989 target and the profile's narrow row vanished: a bump is non-monotone, so the translated waist row lands inside wider unmoved material at its destination height and the silhouette minimum does not follow. The working form is a strictly increasing warp dz = A·R(u)·(1 − F(u)) (smoothstep rise from the hip line through the waist, smoothstep fall from the waist to the crown): cross-sections keep their order, the waist row stays the profile's unique minimum at its new height, and two fixed-point iterations on A landed the argmin exactly (0.6989). Corollary for any fixed hip + crown: a waist move of Δ arithmetically forces ~Δ absorption above the waist and/or midriff stretch below it — state which, in the record. Field-check every dial field against the actual gate instrument (render + read) before building the dial blocks; the bump failure cost one render round, not a build.

**Applies to.** WaistHeight / HipHeight / Leg_Proportion and any vertical-placement dial in the fleet-standard set, on every rig; any lane authoring fields whose verdict is a silhouette statistic.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/lana-proportion-dials-20261129/tier1/BUILD-LOG-TIER1.md` (field-check rounds r2–r4, mechanism, warp constants); `tier1/scripts/field_tier1.py`, `field_check_tier1.py`.

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-12 at ledger line 2872 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-13 (ledger line 2884) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-13
Ledger line: 2884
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

**2026-11-29 — Whole-profile statistics migrate under neighbouring dials; pair each with a geometry-tracked landmark and say which carries the verdict.** On Lana's tier-1 candidate, the waist argmin read 0.6247 with ONLY the lateral bust/hip dials at 1.0 (no vertical dial active; all-0 read 0.6045) and 0.7079 at all-six-1.0 against a standalone WaistHeight read of exactly 0.6989 — the argmin is a whole-profile statistic and migrates when neighbouring masses widen. The geometry landmark (mean evaluated height of the base waist-band verts) read 0.7046 at all-1 vs 0.7048 standalone: the cross-section itself had not moved. Same session, mirrored case: the all-1 shoulder width in a landmark-following profile band read 0.2928 because the risen bust's widened slope crossed the shoulder band, while the shoulder mass's own set extent was identical at standalone and all-1. Rule: for every silhouette statistic a dial is gated on, track the same quantity geometrically by vertex identity (base band sets), report both reads, and name the contamination mechanism when they disagree. Related instrument note: hip height on a rig whose profile peaks on outfit mass is the width-weighted centroid inside the anatomical band (calibrated Δ 0.0003 against the Hips joint fraction), never a wide-band argmax — the argmax reads the outfit flare (0.4573 vs the hip plateau at 0.5389).

**Applies to.** All proportion-dial gates and any silhouette-instrument verdict where dials interact (meshfit M1 reads included).

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/lana-proportion-dials-20261129/tier1/BUILD-LOG-TIER1.md` gates 2–3; `tier1/gates/landmarks.json`; `tier1/scripts/geometry_widths.py`, `measure_following.py`.

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-13 at ledger line 2884 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-14 (ledger line 2896) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-14
Ledger line: 2896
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

**2026-11-29 — A census that drives shape keys must exclude every dial key and save/restore driven values.** The first tier-1 gate run drove all non-tier-1 keys — including tranche 1's Bust/Hip_Proportion — to 1.0 and back to 0.0 during the evaluated census; at the all-1 state that silently reset the tranche-1 dials to 0, and the all-1 renders then showed a state that was never requested (hip width read back at its dial-0 value, 0.2788 instead of 0.3928, which is how the bug was caught). Fix, now standard: census name lists exclude ALL dial keys (the dials are held at the state's baseline and verified by their own reads), and every driven key's prior value is saved and restored, never assumed 0. Any gate script that mutates the state it later renders must treat state-restoration as part of the measurement.

**Applies to.** Every evaluated-census / gate script over dial rigs (and any Blender gate that drives keys before rendering).

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/lana-proportion-dials-20261129/tier1/BUILD-LOG-TIER1.md` (gate history in measurements-tier1.json narrative + this lesson); `tier1/scripts/gate_dials_tier1.py` (fixed form).

**Status.** Recorded.

---

---

Provenance: rig-lessons ledger entry U-14 at ledger line 2896 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-15 (ledger line 2908) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-15
Ledger line: 2908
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

**2026-11-29 — A body-guard collider's reach (radius + joint hit radius) must clear every chain tail it guards, at rest.** The softbody proof carrier's first run put a guard sphere of r 0.14 on Spine2; with the breast regions' 0.03 hit radius the forbidden reach was 0.17 m, but the breast chains' first tails rest 0.141 m from Spine2 — inside the reach. Push-out fired every step, its teleport read as velocity by the Verlet state, and the region measured 171% overshoot and never settled on one side (0% / never-settling on the other), while the buttock regions under the same solver read clean. Shrinking the guard to r 0.10 (inside the chest volume; tails clear by 11 mm) made L/R symmetric at 9.40 / 9.61% overshoot, settle 9 steps. Rule: when authoring guard colliders, compute each guarded chain's rest tail distances and keep reach below the minimum with margin; a region that will not settle while its sibling does is a collider-reach suspect before it is a parameter suspect. Companion order rule, same build: collider push-out holds the final word within a step — re-applying the length constraint after push-out silently re-enters a collider whose centre sits near the joint's parent.

**Applies to.** Softbody declaration authoring (template rung + per-girl declarations) and any spring-bone collider setup.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/softbody-reaction-20261129/BUILD-LOG.md` (design correction 4); `~/workspace/softbody-reaction-20261129/proof/measurements.json`.

**Status.** Recorded.

---

Provenance: rig-lessons ledger entry U-15 at ledger line 2908 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-37 (ledger line 2918) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-37
Ledger line: 2918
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

### L-37 — First A10.1 on the canonical base: elbow anatomical FAIL is a rest-bend carry; knee/spine sign law probed for Prima

**Lesson.** Three findings from the first A10.1 run on a
canonical-base artefact (Prima rung-6 export, GLB sha256
`e6923892…`, VRM of record `dea1873a…`): (1) The elbow read
113.87° against the 110° target — a FAIL under the standing
anatomical convention (L-02) — while the joint's actual rotation
from rest was 108.76°, in band: Prima's rest elbow bend is only
5.11° (included 174.89°), and the anatomical figure carries it
whole. Which convention gates the canonical base (anatomical vs
deviation-from-rest) is a programme decision, recorded with both
numbers, never settled lane-side. (2) Prima's knee sign law is
INVERTED vs the Fleet-A instrument's application: −100° about
LeftLeg X folds the shin FORWARD (foot Δy −0.432 m, front = −Y)
at the correct magnitude (99.38°). (3) Prima's spine −X arches
BACK (head Δy +0.161 m), the same law L-29 recorded for Lana.
The battery's other Prima reads: knee 99.38°, hip 90.00°,
shoulder 165.00°, spine head-frame 30.00°, leak 0.0%.

**Evidence.** A10.1-PRIMA-CANONICAL lane 2026-11-29 —
`~/workspace/prima-canonical-base-20261124/A10.1-PRIMA-CANONICAL.md`
(full table, direction probes, Step-0 pre-flags); instrument +
raw output on primo at
`~/.local/share/pax/a101-prima-canonical-20261129/` (adapted
`measure_battery_prima.py` — fleet math unchanged, population
aggregated over Prima's 20 `Prima_Body_*` part meshes +
FacePlate; official Blender 5.3.0).

**Applies to.** Every future battery or clip-authoring lane on
the canonical base: probe Prima's per-joint sign law before
authoring (knee inverted, spine arch-on-negative, elbow/hip/
shoulder as probed in the record); every anatomical-vs-deviation
gate argument on a rig with a small rest bend.

**Status.** Recorded — the convention decision (finding 1) is
the canonical-base programme's; the sign-law findings are
adopted-into this record and bind Prima clip authoring until a
direction column exists in the battery (L-29 recommendation).
**[2026-11-30: finding (1) is DECIDED — Owner ruling:
rotation-from-rest gates, anatomical read diagnostic only.
Prima's re-issued verdict is 4/5 with the knee, not the elbow,
failing (from-rest 87.74°). See L-101.]**

---

Provenance: rig-lessons ledger entry L-37 at ledger line 2918 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-84 (ledger line 2961) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-84
Ledger line: 2961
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

### L-84 — A freeze can be blocked by document shape, not rig status: pre-H0 draft clips convert with only wrap tangents dropped

**Lesson.** Sloane's Kama batch-2 clips sat authored-unfrozen for
two days behind a stated rig blocker (no A10.1), but when the freeze
was finally attempted the rig gate was already satisfied (Fleet-A
battery on file, H2 relabel) and the actual remaining blocker was
**document shape**: the clips were written in the DESIGN-draft shape
(`target_rig.hierarchy_hash`, string channel targets, `scalar`
property), which the H0 validator does not accept at all. The
conversion to H0 shape is mechanical and lossless in-range: keys,
values and in-range tangents verbatim; the only data dropped is the
loop-wrap tangent pair (key 0 `in_tangent`, final key `out_tangent`)
— a segment the H0 model does not carry and the lane validator never
evaluated — plus the final key's interp becoming `step`. The wrap
pairs were in general **not equal** in the authored documents
(e.g. ponytail_sway −0.25 vs +0.125), proving they were never
load-bearing. After conversion the H0 evaluator reports loop
closure **exactly 0.0 on every channel** and evaluation agrees with
the lane validator to ≤5.2e-07 (inside the Tier 2 band) at every
frame. Discipline: when a clip set is "blocked on the rig", check
the document shape against the current validator before re-queuing
rig work — the two blockers age independently.

**Evidence.** Sloane freeze lane 2026-11-29 —
`~/workspace/kama-batch2-sloane-anim-20261127/FREEZE-RECORD.md`
(conversion rules in `tools/convert_h0.py`; dropped pairs in
`clips-frozen/conversion-log.txt`; freeze hashes II `b6b2c539…`,
XIII `7715ead5…`, VI `3e24c63b…`; rig identity `d76d55e7…` over
`sloane-kama-hierarchy.json`, whose shipped/cured GLB hierarchies
were census-verified identical).

**Applies to.** Every clip set authored before the H0 validator
landed (DESIGN-draft shape), estate-wide; any future format-shape
migration.

**Status.** Recorded — adopted-into the Sloane freeze; the
conversion pattern is the template for other draft-shape sets.

---

Provenance: rig-lessons ledger entry L-84 at ledger line 2961 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry U-16 (ledger line 2999) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-16
Ledger line: 2999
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

## 2026-11-29 — Locked-camera loops: motion must be internal, never rigid whole-sprite shift

**Mechanism.** In a seamless micro-loop (and any locked-camera 2D
cycle), translating the whole sprite — even 1 px on a 3-frame
phase — is read by the phase-correlation camera instrument as
camera/subject travel (87.3% nonzero shifts) and inflates seam
MAE ~7× past the grammar band. The cure is regional motion:
feathered-mask sub-pixel shifts of the moving parts only (hair,
bust), body and field static, masks kept off the canvas edges.

**Evidence.** Route C exemplar lane 2026-11-29 —
`~/workspace/route-c-grammar-exemplar-20261129/RECORD.md`: v2
whole-sprite shift seam MAE 12.058, phase-corr nonzero 87.3%;
v3 regional shifts seam MAE 1.835 (external band 0.212–1.938),
phase-corr nonzero 0.0%, lag-3 r = 0.923, 72/72 unique frames.

**Applies to.** All 2D sprite/puppet loop work on locked cameras
(companion idles, portrait loops, micro-loops); any lane tempted
to fake breathing/sway with a whole-layer bob.

**Status.** Recorded — proven on the Séraphine micro-loop
exemplar; construction-class, Owner eye not yet taken.

---

Provenance: rig-lessons ledger entry U-16 at ledger line 2999 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-37-post2 (ledger line 3022) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-37-post2
Ledger line: 3022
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

### L-37 — Pose records bind absolute, and hand-on-hip on a Fleet-A rig is a probed total, not an euler guess

**Lesson.** Two halves. (1) A one-frame pose record breaks both
delta conventions the clip binders use: delta-from-frame-0 hips
translation binds to zero (the pose's frame 0 IS the pose — bind
absolute against the authored clip-space rest [0, 0.98, 0], the
L-30 law), and delta-form parameter binding zeroes every state
parameter (bind absolute, the L-36 law: eyelid_aperture 760 ->
Fac_Eye_Close 0.24). (2) Hand-on-hip cannot be authored from
the sway/idle euler vocabulary: on Umbra's rig the left arm's
abduction is local **-z** (the clips' +z arm ease is inward),
forearm local **+x** swings the hand backward and **-x**
forward/up (the first unprobed authoring put the hand at
(0.128, -0.312, 1.272) m — forward and at chest height). The
probed totals that land the hand on the hip: LeftArm euler
(5, -40, -18), LeftForeArm (15, 0, 55) -> evaluated hand
(0.151, 0.054, 0.937) m, elbow x 0.309 m; mirrored to the right
arm as (5, 40, 18) / (15, 0, -55) and confirmed symmetric by
the bind probe (152.4 vs 152.9 mm hand-to-hips). Pose records
store such joints as totals (channel value = delta . rest =
total), with the probe cited in the op log.

**Evidence.** Umbra intake consumption lane, 2026-11-29 —
`~/workspace/torogao-hand-animation-20261126/intake/UMBRA-CONSUMPTION-20261129.md`
(sign-probe section, bind probes) +
`intake/consumption-20261129/{author_poses.py,bind_pose.py}`.

**Applies to.** Every pose record (DESIGN section 4) on every
rig; the sign law itself is per-rig until probed (L-29) — the
MoonDeep pair shares one body, so it is proven for both.

**Status.** Adopted-into the Umbra pose records; recorded —
pending adoption into the pose-library practice.

---

Provenance: rig-lessons ledger entry L-37-post2 at ledger line 3022 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-38 (ledger line 3056) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-38
Ledger line: 3056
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

### L-38 — Fac_Mth_Smile is nearly inert on the MoonDeep rig: the smile is parameter-carried, not geometry-carried

**Lesson.** A Rule-10 mechanism probe on Umbra's Body (morph
set to 1.0, evaluated vertex displacement vs basis) measured:
Fac_Eye_Close 100 verts / 26.49 mm, Fac_Mth_Open 21 / 3.74 mm,
Fac_Ebr_Sad 40 / 6.20 mm — but **Fac_Mth_Smile only 14 verts /
0.57 mm**. A clip or pose record that sets `mouth_shape`
expecting a visible smile on this rig is authoring into a
nearly empty carrier (the L-34 pattern: census the zone before
trusting the morph). Umbra's sly-confidence expression
therefore reads through the eyelids and the parted lips, not
the smile, until the face kit is reworked. Solenne shares the
body and the morph set by construction (L-24), so the finding
covers the pair; a fleet-wide smile-carrier census is owed
before any other girl's mouth_shape verdict.

**Evidence.** Umbra intake consumption lane, 2026-11-29 —
`~/workspace/torogao-hand-animation-20261126/intake/UMBRA-CONSUMPTION-20261129.md`
§Gates (morph mechanism probe) + the verdict pack's
SHOULD-vs-seen notes.

**Applies to.** MoonDeep pair (measured); every Fleet-A rig
(census owed, per this entry's pattern).

**Status.** Recorded — pending adoption into face-verdict
practice.

---

---

Provenance: rig-lessons ledger entry L-38 at ledger line 3056 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-85 (ledger line 3092) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-85
Ledger line: 3092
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

### L-85 — A skeleton carry for a lateral band belongs at the band surface point of the joint's z, not at the joint

**Lesson.** Carrying a limb segment by a warp field evaluated
at the bone head on the band's gated (x-scaling) branch
overshoots whenever the joint sits outside the band's surface:
Lana's Hand head (x 0.273) lies beyond the hip band's surface
half-width (0.1733), so the gated branch scaled it by interior
mass it does not sit in — carry 0.1481 m against the hip
surface's own translation of 0.0939 m. The cure that prices
correctly: evaluate lateral-band carries at the band surface
point of the joint's z (the non-gated translation branch),
which is exactly the displacement the body surface the limb
hangs against actually undergoes. With that evaluation point,
the limb-aware field (vertex displacement = skin-weight blend
of per-bone carries) removes the dial-1.0 arm shear exactly:
max |d − carry| over pure arm verts 0.93e-6 m, vs 0.1481 m for
the sheared field.

**Evidence.** Lana rig-iteration tranche 1, Lane C —
`~/workspace/lana-rig-iteration-tranche1-20261129/rig-cure/BUILD-LOG-CURE.md`
gate 6 (both carry variants built in full and gated; surface
variant delivered as candidate sha256 8ca58a48…).

**Applies to.** Any warp-field / morph-dial construction on
any rig where a carried joint can sit outside a band's
surface (hanging limbs beside widening torso bands, all
Fleet-A girls' proportion dials).

**Status.** Recorded — adopted-into the Lana candidate;
pending adoption into the dial builder pattern.

---

Provenance: rig-lessons ledger entry L-85 at ledger line 3092 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-86 (ledger line 3123) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-86
Ledger line: 3123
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

### L-86 — A count-profile width read counts a neighbouring defect as width: carry a torso-only companion read

**Lesson.** measure.py's width profile is a per-row pixel
count with arms included. On Lana's six-dial rig the dial-1.0
bust gate PASSED on the rig of record (0.3918 vs 0.393
target) partly because the arm defect itself — sheared,
compressed arm cross-sections stacked into the risen bust
band — was counted as bust width. Proven by a torso-only
companion read (bust-band x-extent over zero-arm-weight
verts): **0.2754 at all-1 on the rig of record and on both
cured candidates alike** — torso bust delivery is bit-identical;
the entire gate delta was arm mass. A proportion gate on any
rig with separated hanging arms attributes width wrongly
until a torso-only (or per-population) companion read says
which mass carries the number. The companion read is a named
supplement (L-15 discipline); it does not silently replace
the gate instrument — re-basing the bust quantity is an
Owner decision, recorded OPEN in the tranche pack.

**Evidence.** Lane C diagnostic `diag_torso_bust.py` on all
three rigs — BUILD-LOG-CURE.md gate 2; EVIDENCE-PACK.md §2.

**Applies to.** Every silhouette/count-profile proportion
gate on rigs whose arms hang separated from the torso;
every dial gate derived from a contiguous-figure design
sheet (drawn silhouettes merge arms into torso width).

**Status.** Recorded — pending the Owner's re-basing
decision for the bust quantity.

**Resolution (2026-11-29) — CLOSED.** The Owner ruled at
19:57 PT: "Re-base the bust quantity to a torso-only read."
Executed the same evening (record:
`~/workspace/lana-proportion-dials-20261129/REBASE-20261129.md`).
The bust quantity of record is now the torso-only extent
(instrument `measure_torso_bust.py`; controls: the 0.2754
control of record reproduced on all five retained rigs, and a
synthetic arm-in-band copy moved the old silhouette read
+0.0456 H while the new read moved 0.0000). The design target
re-read from C3 on the torso basis (ink-contour segmentation,
garment cross-check, Δ 0.0000) is **0.1686 H**; the rig of
record's dial-1.0 delivery (0.2754) **misses by +0.1068 H** —
the old gate's match was two arm-inclusive reads agreeing, and
on the torso basis the rig is wider than the design at every
dial state (dial 0: +0.0224). An endpoint re-authoring
proposal (x_scale 1.442 → 0.8827) stands unexecuted; no rig
was modified. Hip/shoulder checked in the same act: shoulder
band holds zero arm-chain verts (mechanism cannot apply);
hip's arm effect on its silhouette read is ≈ +0.004–0.005 H,
inside tolerance, no redefinition made.

---

Provenance: rig-lessons ledger entry L-86 at ledger line 3123 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-87 (ledger line 3174) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-87
Ledger line: 3174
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

### L-87 — Hand-centroid arm instruments must use the Hand-bone population; the finger-folded segment dilutes the wrist signal ~6×

**Lesson.** Folding the fingertip verts (2,400+ verts, below
every band's reach) into a "Hand" centroid dilutes a wrist
displacement signal toward zero: on the rig of record the
dial-1.0 wrist push reads 0.008 m on the finger-folded
segment population against 0.053 m centroid / 0.094 m
per-vertex on the Hand-bone population. An instrument
population that cannot see the defect will certify a cure
that isn't, or fail one that is. Name the population beside
every centroid number; for wrist-row signals the population
is the Hand bone's own verts. Corollary from the same
tranche: a re-exported candidate's dominant-vertex
populations differ from its parent rig's (ForeArm 207 →
153–155 on identical instrument code) — populations are
per-artefact; re-derive them per artefact and reproduce a
control on the reference rig before comparing across rigs.

**Evidence.** Lane C `arm_measure.py` vs `arm_measure2.py`
read sets (BUILD-LOG-CURE.md gate 6); Lane A2 control re-run
reproducing Lane A's record numbers exactly while candidate
populations differ (EVIDENCE-PACK.md, measurements-after.json).

**Applies to.** Every centroid-based limb instrument on
every rig; every cross-rig instrument comparison.

**Status.** Recorded — pending adoption into measurement
practice.

---

Provenance: rig-lessons ledger entry L-87 at ledger line 3174 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-88 (ledger line 3203) read in full and classified an SFW transferable mechanism; recorded ledger label = unlabelled (mechanism, full-read). NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-88
Ledger line: 3203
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

### L-88 — A vertex-morph field's in-motion push is its rest push: pose-invariant, so a rest measure certifies the motion value

**Lesson.** Lana's dial-1.0 hand offset measured across 86
sampled frames of two motion clips (reach + weight-shift,
arms through the full range) is mean = max ≈ 0.0529 m on the
rig of record — the rest-state value, constant to ±0.0005 m
across every pose — and the cured candidate's carry ride is
likewise pose-invariant (0.0833 m, surface variant, no
z-gradient inside the hand). A morph field displaces verts
independently of pose by construction; the measurement
confirms no pose interaction sneaks in through the skinning
blend. Practical consequence: for vertex-morph defects,
animate to EXPOSE (the eye needs motion) but measure at
rest to CERTIFY — one rest instrument run prices the whole
motion range, and an in-motion table that disagrees with
the rest value is an instrument alarm, not a discovery.

**Evidence.** Lane A measurements-motion.json (reach n=49,
weight-shift n=37; offset range 0.05242–0.05287 m); Lane A2
measurements-after.json (candidate split at hand z = 1.0 m:
0.0833 m below and above).

**Applies to.** Every morph/dial defect on every rig;
verdict-pack measurement design generally.

**Status.** Recorded — pending adoption into verdict-pack
practice.

---

Provenance: rig-lessons ledger entry L-88 at ledger line 3203 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-89 (ledger line 3231) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-89
Ledger line: 3231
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

### L-89 — Two-rig contact authoring: transform the armature only, set its quaternion, and never trust a single-vert surface target (2026-11-29)

**Lesson.** Four stacked findings from the first measured
two-rig contact lane (Lana + Solenne, hand-on-shoulder loop,
`~/workspace/two-body-proof-20261129/RECORD.md`). (1) **glTF
meshes are parented to their armature**: setting the same object
transform on armature AND meshes double-applies it (π + π =
identity rotation, translations cancel) — the mesh sat at the
origin while joint math placed the rig correctly, and every
mesh-based read silently measured the wrong scene. Transform
the armature only; children follow. (2) **Imported objects are
in QUATERNION rotation mode**: `rotation_euler = π` stores the
value and changes nothing in `matrix_world` — the facing-pair
rotation never applied, and the resulting cross-body reaches
masqueraded as a CCD convergence failure (residuals grew with
distance, the tell). Set `rotation_quaternion`, and verify
`matrix_world`, never the stored euler. (3) **A single max-z
vertex is a discontinuous contact target**: across a sway cycle
the pick jumped between verts 70 mm apart (x −0.158 ↔ −0.228),
and BVH face normals flip on ridge verts (one side read
(0.94, −0.26, 0.20) on a shoulder top). The stable form is a
z²-weighted centroid of the top band with smoothed vertex
normals — binder re-derivation then agrees to 0.006 mm.
(4) **Parity penetration depth is two instruments, not one**:
parity-inside verts split into near-surface (nearest wall
≤ 15 mm — true solid penetration; here the rigid palm's
back-lateral corner against the shoulder ridge, max 14.97 mm,
irreducible without floating the palm ~30 mm) and pocket verts
(nearest wall > 15 mm — fingertip verts in the open concavity
behind the shoulder, parity-inside but in air; renders show
fingers draped on the back slope). Report both bands
separately or the pocket figure (29.99 mm) will be read as
solid sink. With the target frozen as data and an analytic
two-bone solve, contact error measured 0.007 mm mean /
0.012 mm max and loop closure was exact (0.0 mm, all joints,
both rigs) — the authoring ceiling is the rigid palm corner,
not the contact lock.

**Applies to.** Every multi-rig Blender scene (contact,
co-render, retarget staging), every contact-target author,
and every penetration instrument on estate rigs.

origin_lane: NTRanch · content_label: sfw

**Evidence.** `~/workspace/two-body-proof-20261129/RECORD.md`
(attempt history §§1–5, gate table) + `evidence/` (binder and
checker JSONs, attempt logs) + frozen channel data sha256
`23f34cff…`.

**Status.** Recorded.

---

Provenance: rig-lessons ledger entry L-89 at ledger line 3231 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-90 (ledger line 3282) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-90
Ledger line: 3282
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

### L-90 — A clean re-read that lands below the dial's zero is a governance question, not a dial-tuning question (2026-11-29)

**Lesson.** When a 2D design read and an admitted 3D base disagree
on a width quantity, work in this order. (1) **Check the read
itself for contamination first**: Lana's bust gate "passed" for
weeks because both sides were arm-inclusive — the silhouette
count-profile summed sheared arm mass into the bust band on the
rig side (L-86), and the sheet side's 0.393 was mostly arm
placement and hair mass. (2) **Re-read cleanly on both sides**:
the torso-only instrument (zero-arm-weight verts) plus a
torso-only sheet segmentation (ink contours as the arm/torso
separators, garment-class cross-check, Δ 0.0000) gave design
0.1686 H against rig 0.1910 H at dial 0 and 0.2754 H at dial 1.0.
(3) **If the clean design point still diverges — and sits below
the base's zero point — stop tuning.** A dial interpolates from
its own base; it cannot cross it. The implied dial value for the
design torso was −0.265, outside [0, 1]: no endpoint
re-authoring makes dial 0 = base and dial 1.0 = design both true
on that base. At that point the question is **which artefact
governs** — a ruling, not a build. The Owner ruled (2026-11-29
20:13 PT) that the admitted rig governs the torso;
Bust_Proportion was re-scoped as a variation dial around the
admitted base (declared endpoints 0.1910 / 0.2754 H, gate =
declared-endpoint delivery within 0.01 H), the sheet's torso read
stands as a drawing-stylisation divergence, and the endpoint
re-authoring proposal was closed unexecuted. The trial ruling
(sheet = target of record) was left in force for the five
quantities that gated within tolerance under it — governance is
per-quantity, settled by which side the clean evidence supports.

**Evidence.** Bust-quantity re-basing —
`~/workspace/lana-proportion-dials-20261129/REBASE-20261129.md`
(§2 controls: synthetic arm-in-band copy moved the old read
+0.0456 H, the new read 0.0000; §3 design re-read 0.1686 H,
two methods Δ 0.0000; §4 re-gate MISS +0.1068 H at dial 1.0,
+0.0224 H at dial 0; §6 the unreachable-endpoint proof; §8 the
resolution) + PROGRAMME.md fleet standard and revisit closure
(`~/workspace/rig-animation-iteration-20261127/PROGRAMME.md`).

**Applies to.** Every proportion dial and every sheet-vs-rig
comparison on every rig: any quantity whose clean design read
falls outside the dial's reachable interval [base, endpoint].

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — adopted-into the fleet dial standard
(PROGRAMME.md, "Proportion dial set — fleet standard").

---

Provenance: rig-lessons ledger entry L-90 at ledger line 3282 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-91 (ledger line 3330) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-91
Ledger line: 3330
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

### L-91 — Softbody solver step rate is a dynamics parameter: per-step drag compounds at 120 Hz and creeps the overshoot out of band (2026-11-29)

**Lesson.** The torogao-rig softbody solver steps at a fixed 1/60, not 1/120. At 120 Hz the spec's per-step drag (~0.5) compounds twice as often and the regions creep: buttock and the large-breast configuration measured 0% overshoot — outside their declared bands. At 60 Hz (the estate frame rate, and the rate the reference implementations step at) all five fleet regions land inside their bands. Rule: a per-step (not per-second) drag or damping constant makes the step rate part of the tuned dynamics — changing the rate without re-deriving the constants silently retunes every region.

**Evidence.** `~/workspace/softbody-reaction-20261129/BUILD-LOG.md` (design correction 1: `FIXED_STEP = 1/60`, PLAN §2.2/§4 amended in place; figures re-read at Pax's gate 2026-11-29).

**Applies to.** The torogao-rig softbody solver and any fixed-step Verlet/spring solver with per-step constants, on every rig.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Pax-gated 2026-11-29 from fleet lane D candidates (see `~/workspace/fleet-animation-drafts-20261129/PAX-GATE-20261129.md`).

---

Provenance: rig-lessons ledger entry L-91 at ledger line 3330 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-92 (ledger line 3342) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-92
Ledger line: 3342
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

### L-92 — Larger softbody regions read lazier, not livelier: size_norm lowers overshoot (2026-11-29)

**Lesson.** The draft PLAN §5 claimed larger `size_norm` → larger overshoot. Measurement showed the opposite (breast defaults, 20 mm step: 14.7% overshoot at size_norm 0.2 vs 6.6% at 1.0): stiffness acts as a constant return acceleration that mass divides, and drag rises with size, so a larger region reads *lazier* — lower overshoot, longer settle (the settle direction held). Rule: never author a monotonicity claim about a coupled stiffness/mass/drag system from intuition; measure both ends of the parameter's range and strike the claim the measurement contradicts, in the record that carried it.

**Evidence.** `~/workspace/softbody-reaction-20261129/BUILD-LOG.md` (PLAN §5 overshoot direction struck and corrected; figures re-read at Pax's gate 2026-11-29).

**Applies to.** Softbody region authoring (size_norm declarations) on every rig; parameter-direction claims in plans generally.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Pax-gated 2026-11-29 from fleet lane D candidates.

---

Provenance: rig-lessons ledger entry L-92 at ledger line 3342 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-93 (ledger line 3354) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-93
Ledger line: 3354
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

### L-93 — PSD-by-contact-depth saturates at max_depth: beyond the envelope every press is the same press (2026-11-29)

**Lesson.** The adopted PSD-by-contact-depth deformation weights by `clamp(depth / max_depth)`, so any contact at or beyond max_depth (25 mm on the proof carrier) produces identical deformation: a 40 mm probe (1.6× the declared envelope) behaved exactly like the 25 mm press and left 13.34 mm residual penetration inside the probe sphere, while in-envelope the single per-region weight over-indents by up to +4.7 mm and clears only ~0.12 mm at the surface. This is structural, not a tuning miss: a depth-clamped scalar weight cannot match curved indenters or grade beyond its envelope. Rule: treat max_depth as a hard validity envelope — contacts beyond it must be reported as out-of-envelope, never read as deformation error the weights can be tuned to fix. (Tranche 2's production PSD keeps the method and adds surface-patch falloff for the separate seat defect; the saturation property stands.)

**Evidence.** `~/workspace/softbody-reaction-20261129/trials-bc/COMPARISON.md` (press + probe tables: 13.34 mm probe residual, +4.7 mm over-indent; figures re-read at Pax's gate 2026-11-29).

**Applies to.** Every PSD-by-contact-depth softbody region and any contact instrument reading beyond a declared envelope.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Pax-gated 2026-11-29 from fleet lane D candidates.

---

Provenance: rig-lessons ledger entry L-93 at ledger line 3354 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-94 (ledger line 3366) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-94
Ledger line: 3366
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

### L-94 — A Jacobi XPBD lattice rings on impulse where morph methods do not (2026-11-29)

**Lesson.** In the §9.2 trials, the reduced-dynamics XPBD lattice (6 substeps × 3 iterations per fixed step) answered a 2.5 m/s spank impulse with a −17.4 mm reverse excursion — 63% of its band peak — ringing before settling in 32 steps (0.53 s), at ~200× the adopted method's cost and with volume loss. The PSD morph method (a) and the learned-SDF copy (c) showed no overshoot (+0.04 / −0.12 mm). Rule: a constraint-projection lattice stores and returns elastic energy on impulse inputs; for dent-class deformation where the rest state must be exact and the response one-sided, prefer the morph/PSD family and keep XPBD for problems that actually need two-way dynamics.

**Evidence.** `~/workspace/softbody-reaction-20261129/trials-bc/COMPARISON.md` (spank row: −17.4 mm / 63% ring-through, 32-step settle; figures re-read at Pax's gate 2026-11-29).

**Applies to.** Softbody deformation-method selection for every rig; impulse-response evaluation of any lattice solver.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Pax-gated 2026-11-29 from fleet lane D candidates.

---

Provenance: rig-lessons ledger entry L-94 at ledger line 3366 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-95 (ledger line 3378) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-95
Ledger line: 3378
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

### L-95 — A learned field regressed from a deformation field has no exact rest state (2026-11-29)

**Lesson.** The §9.2 learned-SDF candidate (c), regressed from the PSD method's displacement field, retained 4.08 mm of phantom deformation at rest with no contact present, left 6.66 mm probe residual, and never settled within the hold window — a lossy copy of its teacher, including a rest state the teacher holds exactly (0.0 mm). Rule: a regressed deformation field cannot be the production form where rest exactness is a gate; its proper role is offline reference/bake. Any learned surrogate must be gated on rest-state error first — a surrogate that deforms the unloaded body has failed before any contact metric is read.

**Evidence.** `~/workspace/softbody-reaction-20261129/trials-bc/COMPARISON.md` (press/probe rows: 4.08 mm phantom at rest, 6.66 mm probe residual, no settle; figures re-read at Pax's gate 2026-11-29).

**Applies to.** Any learned/neural deformation surrogate proposed for estate rigs; rest-state gating generally.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Pax-gated 2026-11-29 from fleet lane D candidates.

---

Provenance: rig-lessons ledger entry L-95 at ledger line 3378 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-96 (ledger line 3390) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-96
Ledger line: 3390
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

### L-96 — A procedural reaction drive with no deadband reads gravity sag as permanent arousal (2026-11-29)

**Lesson.** The §9.3 trial's procedural-first arm (b) read substrate tip displacement with no deadband; the substrate's resting tip displacement settles at 13.9 mm of gravity sag (identical in all scenarios), so sag alone held a permanent arousal floor — final-frame RMS ≈ 0.101 in every scenario, minutes after the last event, and the recovery gate failed in all three. Rule: any drive that reads a physical displacement must deadband at the measured rest value of that displacement, calibrated per carrier, before the reading is allowed to mean anything. (The cure was later applied: tranche 2's promoted arm carries deadband certification — tip deadband 0.013877 m against the same 13.9 mm sag — and τ = 1.4 s; the trial numbers stand as the no-deadband control.)

**Evidence.** `~/workspace/softbody-reaction-20261129/trial-b-reaction/COMPARISON.md` (13.9 mm sag, RMS ≈ 0.101 all scenarios; figures re-read at Pax's gate 2026-11-29); cure in `~/workspace/softbody-reaction-20261129/BUILD-LOG.md` tranche-2 section.

**Applies to.** Every procedural reaction/surface drive fed by a simulated displacement, on every rig.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Pax-gated 2026-11-29 from fleet lane D candidates.

---

Provenance: rig-lessons ledger entry L-96 at ledger line 3390 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-97 (ledger line 3402) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-97
Ledger line: 3402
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

### L-97 — Authored intent cannot fire for an event nobody authored: the hybrid arm's unscripted coverage is zero by construction (2026-11-29)

**Lesson.** In the §9.3 trial, the hybrid arm (c) answered an unscripted impulse with intent coverage 0/14: no clip exists for the event, so no intent channel fires; the surface layer rippled (7 channels — tremor, recoil, flush) but no performed reaction occurred. This is a structural cost of authored intent, not a tuning miss: the surface cannot substitute for a performance when the event is unplanned. Rule: a hybrid reaction profile must declare its unscripted behaviour explicitly (procedural fallback, generic clip, or accepted silence) — "the surface will handle it" is not a behaviour. (Tranche 2's promoted hybrid narrows but does not close this: unscripted coverage 12/14 with the surface drive carrying what it can.)

**Evidence.** `~/workspace/softbody-reaction-20261129/trial-b-reaction/COMPARISON.md` (unscripted row: intent coverage 0/14, unbounded intent latency; re-read at Pax's gate 2026-11-29).

**Applies to.** Hybrid authored+procedural reaction profiles on every rig; reaction-profile declarations generally.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Pax-gated 2026-11-29 from fleet lane D candidates.

---

Provenance: rig-lessons ledger entry L-97 at ledger line 3402 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-98 (ledger line 3414) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-98
Ledger line: 3414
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

### L-98 — Schedule-bound intent arrives when the author said, not when the event happened (2026-11-29)

**Lesson.** The trial hybrid arm's scripted intent latency was median 35 ticks because its authored arcs start at fixed authored ticks (90/330/540) regardless of event timing: the first event, at tick 60, waited 34 ticks for an escalation arc authored to start at 90. Rule: intent latency in an authored-spine system is a scheduling property, not a performance property — measure it per event against event time, and if beats must land on events, the spine must be event-triggered (or the latency budget stated and accepted as a design cost).

**Evidence.** `~/workspace/softbody-reaction-20261129/trial-b-reaction/COMPARISON.md` (median 35 ticks with its noise caveat, 34-tick first-event wait, fixed 90/330/540 arc starts; re-read at Pax's gate 2026-11-29).

**Applies to.** Authored-spine reaction systems and any scheduled-clip performance layer, on every rig.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Pax-gated 2026-11-29 from fleet lane D candidates.

---

Provenance: rig-lessons ledger entry L-98 at ledger line 3414 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-99 (ledger line 3426) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-99
Ledger line: 3426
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

### L-99 — Meshfit conform: surface-projected transfer replaces nearest-vertex snap — thin limbs, parameter provenance, and the no-silent-snap discipline (2026-11-29)

**Lesson.** Three parts of one discipline, from meshfit Phases 2–3 on the C3 donor. (1) **Nearest-vertex snap collapses thin limbs**: where the blockout's leg stance differed from the rig's, the Phase-2 snap pulled shin vertices onto wrong donor surfaces and the lower legs collapsed to spikes (thin-limb area ratio 0.623, torn 2.06 across the midline). The Phase-3 surface-projected/field-based transfer restored it (area ratio 0.874, thickness 0.854, midline 1.000). (2) **Parameter provenance**: search radius 0.25 H (≈1.5× the largest legitimate Phase-2 move, 0.168 H) and cone cos 45° — chosen over cos 60° on the thin-limb control (0.874 vs 0.764); both numbers derive from measured quantities of the same pipeline, not from taste. (3) **No silent snap**: locked regions stay bit-identical to the prior phase, and vertices that cannot be projected are counted and reported (127 unprojected on the C3 run), never quietly snapped to the nearest surface. Rule: a conform transfer that cannot place a vertex says so in the record; a silent fallback manufactures geometry defects downstream gates then misattribute.

**Evidence.** `~/workspace/img-video-mesh-pipeline-20261129/BUILD-LOG.md` (Phase-2 defect, Phase-3 commission + parameter provenance, area-ratio table, unprojected 127; figures re-read at Pax's gate 2026-11-29).

**Applies to.** torogao-meshfit conform on every donor and every character; volume-transfer tooling generally.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Pax-gated 2026-11-29 from fleet lane D candidates (fleet candidates 1, 3, and 4 of the meshfit set merged — one control, one discipline).

---

Provenance: rig-lessons ledger entry L-99 at ledger line 3426 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-100 (ledger line 3438) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-100
Ledger line: 3438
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

### L-100 — Donor winding is unoriented: derive the normal field from the point distribution, never from donor face normals (2026-11-29)

**Lesson.** On the C3 donor, face winding is unoriented — measured 46.55% of 1.73 M sampled faces pointing outward and 21.7% of manifold edges wound inconsistently — so normal compatibility can never consult donor face normals. Meshfit Phase 3 instead derives an orientation-free outward normal per query point from the donor's point distribution: the smallest-eigenvalue eigenvector of the covariance over a 12 mm window, signed by the window centroid's offset. Where the direction is undefined (planarity λmin/λmid > 0.25, or fewer than 6 points), the candidate is accepted on distance alone and counted as field-fallback. Rule: on generated/unoriented donor geometry, orientation is a measured property of the point cloud, not a stored property of the faces; and an undefined direction degrades to a named, counted fallback — never to a guessed normal.

**Evidence.** `~/workspace/img-video-mesh-pipeline-20261129/BUILD-LOG.md` (46.55% / 21.7% winding census, NormalField definition, field-fallback rule; figures re-read at Pax's gate 2026-11-29).

**Applies to.** torogao-meshfit on every generated donor; any tooling reading normals from unoriented generated geometry.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Pax-gated 2026-11-29 from fleet lane D candidates.

---

Provenance: rig-lessons ledger entry L-100 at ledger line 3438 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-101 (ledger line 3450) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-101
Ledger line: 3450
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

### L-101 — The A10.1 gate reads rotation-from-rest: the anatomical convention was carrying the Fleet-A template's passes (2026-11-30)

**Lesson.** Owner ruling 2026-11-30 04:28 PT: in the A10.1 bend
battery, **rotation-from-rest is the gating measurement** (skeletal
rest-included − posed-included, against the applied angle ±2°);
the anatomical read (180° − posed included) stays in every record
as a **diagnostic only**. The two reads differ by exactly the
joint's rest bend (anatomical = from-rest + rest bend), so the old
convention's verdict on any rig was a verdict on its rest pose as
much as its articulation. Mechanically re-derived across every
recorded battery, the from-rest shortfall is systematic: the
applied local-X rotation closes the included angle by ~7.3° less
than applied at the elbow and ~11.7–12.3° less at the knee, on
every rig measured. The anatomical convention masked that
shortfall wherever the rest bend was large enough to cover it
(Fleet-A template: elbow rest bend 8.32°, knee 11.09°) and
fabricated a failure where the rest bend was small (Prima's
elbow, 5.11°). Consequences, all from the records' own numbers:
Prima (canonical base) stays 4/5 but the failing pose changes —
elbow PASS (108.76°), **knee FAIL (87.74°)**; Lana and Sloane flip
PASS → **FAIL (3/5)**; the seven MoonDeep rigs compute to the same
3/5 shape from their battery JSONs (their record's re-issue is a
named follow-on). Rule: a gate read that adds a rest-pose term
into a motion measurement will pass and fail the wrong rigs in
opposite directions; gate on the delta, report the absolute.

**Evidence.** Execution record
`~/workspace/a10-convention-20261130/RECORD.md` (definition sites,
instrument amendment + hashes, the amended tool's own verdicts on
Prima and on the Lana control re-run, the nine-rig sweep table);
re-issued records: `A10.1-PRIMA-CANONICAL.md`,
`lana-rig-20261127/RECORD.md`,
`reverse-rig-estate-20261129/runs/sloane/RUN-RECORD.md`; tool
output on primo at `~/.local/share/pax/a101-convention-20261130/`.

**Applies to.** Every A10.1 battery run and every record citing
an A10.1 verdict, on every rig; any future gate whose read mixes
a rest-state term into a motion delta.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Owner ruling executed 2026-11-30; the
instrument of record (`measure_battery.py` /
`measure_battery_prima.py`) now emits the from-rest read and
computes the verdict itself. **[Superseded in part 2026-11-30
by L-102: the FAIL verdicts this entry banked were the local-X
application's geometry, not rig state — all ten rigs re-issue
5/5 PASS under the axis-corrected battery. The convention this
entry rules (rotation-from-rest gates) stands unchanged.]**

---

Provenance: rig-lessons ledger entry L-101 at ledger line 3450 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-102 (ledger line 3500) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-102
Ledger line: 3500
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

### L-102 — A bend battery that applies rotation about bone local X measures its own application, not the rig: the flexion axis must be measured and used (2026-11-30)

The A10.1 battery applied elbow/knee flexion as an euler
rotation about each bone's local X axis. On the estate's
exported rigs that axis is nowhere near the joint's flexion
axis: measured tilt of local X from the segment-plane normal
(rest joint positions, the battery's own triples) is
80.66–81.17° at the fleet elbow, ~87.6° at the knee, and
40.07° / 87.96° on Prima. A rotation about a tilted axis
closes the segment angle by less than the applied angle —
Rodrigues' formula predicts the achieved from-rest read from
the tilt and the rest bend, and the prediction matched the
measured read to **0.000° on all 20 joint-runs (10 rigs × 2
joints)**. Rotating about the measured axis instead, every
rig achieves the applied angle exactly (elbow 110.00°, knee
100.00° from-rest), and a planted-axis control armature
(local X planted 25°/28° off the true axis by bone roll)
reproduces the whole chain: old battery mis-scores it
102.53°/88.23° against prediction 102.55°/88.21°, corrected
battery scores it 110.00°/100.00°. The rigs were never short
of travel; the L-101 FAILs were an application artefact. Two
corollaries with their own teeth: (1) the local-X knee
rotation folds the shin **forward** on all ten exports (foot
Δy ≈ −0.37…−0.43 m at 100°) while the axis rotation folds it
backward — direction findings recorded against a local-X
application (e.g. L-37's "inverted sign law") are properties
of the application, and the corrected battery's flexion sign
is probed by a 10° closure test, never inferred from distal
displacement; (2) a mesh-centroid-derived axis agreed with
the skeletal axis at the elbow (≤3.5°) but its knee
displacement classification flipped on 3 of 10 rigs — the
skeletal segment-plane axis is the gate axis.

**Evidence.** Execution record
`~/workspace/a10-axis-20261130/RECORD.md` (method + error
budget, control assertions, per-rig axis table, sensitivity
analyses); corrected instruments of record: fleet
`measure_battery.py` sha256 `ee0ee035…`, Prima adaptation
`d1c16499…` (pre-axis copies retained as
`.pre-axis-20261130`); per-rig axis JSONs and corrected
battery JSONs on primo at
`~/.local/share/pax/a10-axis-20261130/out/` and copied to
`~/workspace/a10-axis-20261130/evidence/`; rule-13 re-issues
in `A10.1-PRIMA-CANONICAL.md`, `lana-rig-20261127/RECORD.md`,
`reverse-rig-estate-20261129/runs/sloane/RUN-RECORD.md`, and
the addendum in `a10-convention-20261130/RECORD.md` §7.

**Applies to.** Every bend/rotation battery and every
pose-application probe on exported rigs (GLB/VRM round-trips
especially, where bone rolls are whatever the exporter
wrote); any instrument that applies a rotation and reads an
angle.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — Owner ruling (2026-11-30 05:28 PT)
executed 2026-11-30; the corrected battery is the instrument
of record and all ten rigs stand at A10.1 PASS (5/5, leak
0.0%). The seven MoonDeep rigs' §4 record re-issue remains
the named follow-on from L-101, now carrying PASS numbers.

---

Provenance: rig-lessons ledger entry L-102 at ledger line 3500 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-103 (ledger line 3561) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-103
Ledger line: 3561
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

### L-103 — A GLB-only rig cannot be bound by material-carrier binders: rebuild the blend as builder-blend + transferred morph deltas (2026-11-30)

**Lesson.** Every estate GLB carries only ExportVC + Hair materials; the material carriers the binders depend on (Skin flush/sheen MixRGB, the Denim D3 shell filter, Thong/Metal/Nipple slots) exist only in builder blends. When a rig's artefact of record is a GLB with no builder blend — Lana's rig of record `8ca58a48…` (the limb-aware dial candidate) is the first — the binding route is: take the nearest builder blend (same basis, untouched) and transfer the GLB-only morph targets into it as new shape keys. Transfer mechanics that matter: (1) match verts by nearest position (KD window 4e-5 m), NOT by exact position key — after a build pipeline re-exports, ~3% of verts (108/3505 on Lana's Body) straddle a rounding bucket and exact-key matching fails on them while their true neighbours sit ≤0.0008 mm away; (2) among position neighbours, prefer the vert whose skin signature (top-3 group/weight pairs) matches — a limb-aware warp is a skin-weight blend of per-bone fields, so position alone is not a safe key where signatures diverge; (3) verify in the same session by evaluated comparison against the GLB artefact itself at every dial state the transfer claims (Lana: ≤0.0005 mm max deviation at dial 0 and dial 1, all four meshes, silhouette width identical to the micron). A transferred blend that has not been evaluated against its source GLB is a claim, not a twin.

**Evidence.** `~/workspace/lana-tranche1-ror-20261130/RECORD.md` §1 + `work/make_ror_blend.py` + `work/evidence/ror_blend_report.json` (match counts, max match distance 0.0008 mm, verify block); the failed exact-key first attempt is recorded in the same record.

**Applies to.** Any GLB-only rig entering bind work — dial candidates, meshfit outputs, future admitted candidates whose builder blend was never saved.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on Lana's rig of record, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-103 at ledger line 3561 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-104 (ledger line 3573) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-104
Ledger line: 3573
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

### L-104 — Morph-only rig succession preserves animation evidence exactly — a checkable property with a four-part proof (2026-11-30)

**Lesson.** A rig succession that changes only morph targets (hierarchy untouched) can carry a frozen clip set forward with zero evidence loss, but "morphs are downstream of the hierarchy hash" is a construction argument, not a measurement. The proof that a succession preserved a girl's animation evidence has four parts, all cheap: (1) the hierarchy hash is unchanged and the joint census is identical (names, order, count) on the new artefact; (2) every frozen clip re-binds and twin-renders pixel-equal on the new rig; (3) the re-bound frames pixel-compare identical against the previous rig's binds of record; (4) the defect instruments reproduce the previous rig's numbers exactly (not approximately — exactly, where the statistic is deterministic). Lana's dial succession (two dial admissions + the limb-aware warp admission, three successions over the tranche-1 set) passed all four: 14/14 clips, 151 compared frames, 0 differing pixels, D7 acts 1.5/10.3/1.3 mm and bust-beat 7.3/3.4 mm reproduced to the tenth. A succession that cannot produce this proof has not shown it preserved the clips — it has only asserted the construction argument. Per-girl register note (Lana only): her succession chain e907d7fa → 78ef1c6e → f0310295 → 2ff391ba → 8ca58a48 is now evidence-closed at every step.

**Evidence.** `~/workspace/lana-tranche1-ror-20261130/RECORD.md` §§2–3 + `work/evidence/` (census diff, 14 compare JSONs, battery JSON).

**Applies to.** Every rig succession on every girl — dial admissions, carrier rungs, warp cures — before the new rig's record claims the old clips as its evidence.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on Lana's full succession chain, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-104 at ledger line 3573 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-105 (ledger line 3585) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-105
Ledger line: 3585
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

### L-105 — A rest-geometry rung can be made delta-exact: one displacement field, added to Basis and every key alike (2026-11-30)

**Lesson.** A rest-geometry change (face sculpt, hair wave, any Basis reshape) does not have to disturb a single morph: sample the displacement field per vertex and add the *same vector* to the Basis and to every shape key, and each morph delta (key − basis) is preserved exactly — assert it in-session over every key, with any authored morph edit planted as the positive control that must be the only measurable change (Lana rung 3: all 50 Body keys and 12 Hair keys ≤ 8.3e-9 m, except Fac_Mth_Smile at exactly its authored +1.6 mm). Two mechanics matter. (1) Patch-carrier verts (islands whose Basis sits collapsed inside the head, surface position living in the carrier key) must be displaced by the field sampled at their *carrier key's surface position*, applied uniformly to all keys — sampling at the collapsed Basis position would displace the emergence path differently from the surface it emerges through; sampled at the surface, the whole path translates rigidly and emergence distances are unchanged to the micron. (2) Keep the field's z (or length-axis) component at zero where a Step-0 figure hangs on that axis — the hair wave displaced only in the horizontal plane, so hair bottom, below-shoulder length and figure height came back bit-identical rather than merely within tolerance. A delta-exact rung makes the succession evidence cheap: the census is identical by construction, and every bind difference is attributable to the new surface alone.

**Evidence.** `~/workspace/lana-rung3-20261130/RECORD.md` §§1–4 + `work/sculpt_rung3.py` + `work/evidence/sculpt_report.json` (per-key delta-change table, patch emergence before/after) + `work/evidence/battery_rung3.json` (A10.1 PASS 5/5, Step 0 bit-identical) + `work/evidence/census_rung3.txt` (census identical to the RoR GLB).

**Applies to.** Any rest-geometry rung on any morph-carrying rig — sculpts, hair restyles, proportion-neutral reshapes — before reaching for key-by-key re-authoring.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on Lana rung 3, 2026-11-30 (Owner's eye on the sculpt itself pending; the delta-exactness is measured, not pending).

---

Provenance: rig-lessons ledger entry L-105 at ledger line 3585 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-106 (ledger line 3597) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-106
Ledger line: 3597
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

### L-106 — A geometry rung can move an instrument's population, not its reading: check the measure definition before reporting a statistic shift (2026-11-30)

**Lesson.** When a rest-geometry change shifts a defect statistic, the cause may be the instrument's *population or anchor definition*, not the behaviour the statistic names. Lana rung 3 moved the D2 near-face count 101 → 99 in every bind. The chain, measured: the binder's face population is a spatial criterion (head verts with y forward of head-centre y − 0.03); cheek fullness pushed 14 head verts across that threshold (population 138 → 152); the population's centroid is the FACE anchor the 0.095 m count is taken from; the anchor moved, and two hair verts crossed the sphere boundary. The behaviour instrument of record (tip-deviation) held to ≤ 0.6 mm in the acts over the same binds. Rule: before reporting any statistic shift after a geometry change, diff the instrument's population membership and anchor inputs between the two runs; a count that moved because its population moved is a measurement-definition event and is recorded as such — never waved through, never read as a regression or an improvement.

**Evidence.** `~/workspace/lana-rung3-20261130/RECORD.md` §5 (count chain, population counts, tip-dev table) + the binders' population line (`bind_rung2.py`: `face_idx = [i for i in head_idx if body_rest[i].y < hc.y - 0.03]`, `measure_populations.face_head_verts` 138 → 152 in every rung-3 bind report).

**Applies to.** Every instrument with a spatial population or anchor (D2 count, D3 candidates, D7 breast band, battery dominance sets) on every girl, whenever geometry changes between compared runs.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on Lana rung 3, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-106 at ledger line 3597 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-107 (ledger line 3609) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-107
Ledger line: 3609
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

### L-107 — Background-mode shape-key edits leave Mesh.vertices stale: work in key space, or the pre-edit geometry answers (2026-11-30)

**Lesson.** A .blend saved after headless (background) shape-key edits can carry mesh-space vertices that differ from the Basis key — on the rung-3 Lana blend, exactly 465 verts (max 6.34 mm) held the PRE-sculpt positions in `Mesh.vertices` while the sculpt lived only in key data. Evaluation, probes, binds and GLB export all read key data, so published gates were unaffected; but any script that selects, measures or subdivides from `me.vertices` silently works on the wrong surface (this lane's preflight selected 912 faces in mesh space where key space has 936, and read the chin ring 2.8 mm low). Rule: on any blend produced by key-editing scripts, treat the Basis KEY as the mesh of record — snapshot, select and measure from `key_blocks['Basis'].data` — and run a mesh-vs-Basis divergence check before trusting mesh-space reads.

**Evidence.** `~/workspace/lana-retopo-20261130/RECORD.md` (discovery + the 465-vert / 6.34 mm measurement, `diag_basis.py` in the lane's primo work dir) on `lana_rung3.blend` sha256 `b21f190b…`.

**Applies to.** Every lane that opens a predecessor's blend and computes from vertex data — sculpt, retopo, census and repair work on all girls.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana re-topology lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-107 at ledger line 3609 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-108 (ledger line 3621) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-108
Ledger line: 3621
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

### L-108 — Index-preserving subdivision is a rig succession with a bit-exact transfer proof (2026-11-30)

**Lesson.** A mesh can be re-topologised without re-deriving a single morph if the subdivision preserves indices: keep every original vertex at its index, append edge midpoints in a deterministic order, let unselected faces that share a split edge gain the midpoint (watertight), and fill every per-vertex datum of a new vert — all shape keys, group weights, UV loops, corner colours — by exact barycentric interpolation of its parents. The transfer then admits a mechanical proof, not an argument: original-index data bit-identical across all keys (max deviation 0.0), midpoint data exactly the parent interpolation, evaluated probes (smile corners, pupil, blink) bit-identical, sampled surface deviation at tessellation noise (mean 0.0007 mm), and control binds differing only by flat-shading shimmer (≤ 0.10% px) with twins pixel-equal. On Lana this carried 50 morphs, the full weight paint (leak test bit-identical afterwards) and the clip evidence base onto a 3,505 → 4,919-vert head in one step; the census (joints, morph names/order) came through identical, so the succession is recorded as a substrate change, not a morph change.

**Evidence.** `~/workspace/lana-retopo-20261130/RECORD.md` §Method/§Gates + primo evidence `retopo_build.json`, `probe_transfer.json`, `surface_transfer.json`, `cmp_control_*.json` in the lane tree.

**Applies to.** Any topology upgrade on a rig with a live morph/clip evidence base — all girls; the alternative (re-derive every morph on a new vert set) spends the evidence base for nothing.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana re-topology lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-108 at ledger line 3621 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-109 (ledger line 3633) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-109
Ledger line: 3633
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

### L-109 — Decal islands float, sink, or sit inside the head: measure the offset before seating anything (2026-11-30)

**Lesson.** Loose decal/ribbon islands in these rigs are not guaranteed to touch the surface they decorate. Measured on Lana (BVH signed distance to the shell, Basis space): the lower lash ribbons floated 4.77 mm proud (visible as a fuzzy cast shadow under each eye), the upper lash ribbons sat 1.26 mm sunk (their mid-spans never render; only the ends emerge, reading as stray ticks), and the brow islands sit 24.6 mm INSIDE the head and never surface under any brow key — internal by lineage design, with the brow mechanism carried by shell verts instead. Rule: before any decal work, measure each island's signed offset distribution against the shell; seat the ones whose design is surface carriage by a rigid per-component translation to a small proud target (+0.4 mm) — rigid, so morph deltas and probe travels are preserved exactly — and leave internal-by-design islands alone: seating the brows out would have broken the Ebr mechanism's rest state. A "missing feature" in a render is an offset measurement before it is a sculpt task.

**Evidence.** `~/workspace/lana-retopo-20261130/RECORD.md` §Method (seating table) + `diag_brow.py` measurements (brow Basis y −0.015…−0.031 under Basis and every Ebr key) in the lane's primo work dir; the under-eye shadow in the rung-3 pack stills is the float's visible symptom.

**Applies to.** Lash/brow/blush/tear/freckle island handling on every girl built on this lineage; any "feature doesn't render" diagnosis.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana re-topology lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-109 at ledger line 3633 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-110 (ledger line 3645) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-110
Ledger line: 3645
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

### L-110 — Check the material node tree before painting vertex colours: in this lineage, materials carry the render and Col is inert (2026-11-30)

**Lesson.** The Lana Body materials are bare Principled BSDFs with flat base colours — no attribute or vertex-colour node anywhere — so the mesh's `Col` corner attribute, however carefully painted, changes nothing in any estate render (it still exports to GLB as COLOR_0 for downstream consumers). A mouth line painted into Col produced zero visible change across two render iterations; the same line as a material band (groove-adjacent triangles reassigned to a dedicated LipShadow material, over a real geometric groove) read immediately. Rule: before any colour-space sculpt, read the target materials' node trees and name the channel that actually reaches the render; if the answer is "material base colour", the sculpt instrument is material assignment + geometry, and vertex-colour work is recorded as export-only garnish, never as the fix.

**Evidence.** `~/workspace/lana-retopo-20261130/RECORD.md` §Method stage C + `diag_col.py` node-tree dump (Lip/Skin: Principled + Output only) in the lane's primo work dir; A/B renders in the lane's primo evidence (`stills_sculpt/sc2` vs `stills_strip/st1`).

**Applies to.** Any colour/detail work on rigs of this lineage, all girls; the check is one node-tree dump and costs a minute.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana re-topology lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-110 at ledger line 3645 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-111 (ledger line 3657) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-111
Ledger line: 3657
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

### L-111 — A rig extension is proven per-node, never by digest: pose hashes serialize the whole node set (2026-11-30)

**Lesson.** Adding a leaf node to a rig (the hand-segment lane's `a_wrist`/`b_wrist` distal to `a_hand`/`b_hand` on the C1 two-body rig) changes every frame's pose hash and every sequence digest *by construction*, because `Pose::canonical()` serializes all rig nodes — even when the extension is behavior-preserving. Backwards compatibility for a rig extension is therefore claimed and proven in per-node form: (1) the baseline sequence digest reproduced on the *unextended* rig; (2) on the extended rig, every pre-existing node's world translation+rotation **bit-identical** (f32 `to_bits`) at every frame, with the channel absent, flat, and authored (a leaf channel cannot move anything else); (3) the new nodes ride their parents rigidly at rest (world rotation bit-equal to the parent's, origin offset by the rotated rest offset). The enabling condition on the transfer side: a mapped leaf node whose rest local rotation is identity is behavior-preserving by construction, because the Blender transfer composes unmapped bones as parent-desired × rest-local — the same product the evaluator produces for the node at rest (hand-bone transfer error measured 0.000°). Corollary for authoring: one distal node buys *orientation* of everything beyond it, never *shape* — Prima's wrist node pronates the whole hand (99.74°, ~97° of it pronation roll that anatomy puts in the forearm) but cannot curl a single finger; a true index point is a 15-node-per-hand finger extension, measured and named, not faked.

**Evidence.** `~/workspace/hand-segment-20261130/RECORD.md` §§3–6 + `VERDICT-PACK.md`; harness `crates/lumen-engine/tests/dump_poses_v3.rs` on local branch `pax/hand-segment-20261130` @ `a3ce57e` in the C1 worktree (7/7 tests: baseline digest `26cb2426…` reproduced, three bit-identity controls, `LMN-BLD-UNKNOWN-TARGET` refusals both directions); posed measures on Prima's finished rig (hand-vs-forearm axis 2.95° → 0.01°, palm-vs-down 119.0° → 29.7°).

**Applies to.** Any rig node-set change on any rig with frozen clips or pinned digests — hands, ankles, tails, props; and to any future compatibility claim that reaches for a digest first.

origin_lane: qompassai (lumen) · content_label: sfw

**Status.** Recorded — proven on the hand-segment lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-111 at ledger line 3657 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-112 (ledger line 3669) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-112
Ledger line: 3669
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

### L-112 — Mixamorig arm axes for FK contact authoring: Arm x is an arc, ForeArm flexion raises the hand (2026-11-30)

**Lesson.** On the un-rotated mixamorig figure used across the estate, the Arm bone's x rotation swings the hand forward-and-up in an arc (x −90° = arm horizontal, pointing forward), and ForeArm x flexion curls the hand UP toward the face/shoulder — it never reaches downward. Authoring a downward support reach (a standing carry's hands under a partner's thighs) with deep forearm flexion therefore drives the hands the wrong way; the working shape is a near-straight arm angled down (Arm x ≈ −32°, ForeArm ≈ −18°). Any two-armature contact chain should be aimed from a grid probe (sweep the two arm bones, print evaluated hand positions per combination) rather than from euler intuition: three measured iterations on the XVIII reins grip converged to the FK floor (0.23 m residual) only after the probe named the geometry — her pelvis-front hands sit ~0.75 m from his shoulders, beyond his ~0.62 m reach, so no euler choice closes that grip from that staging.

**Evidence.** Lana tranche 2: `~/workspace/lana-tranche2-20261130/work/probe_arms.py` + `probe_axes.py` (grid sweeps on the admitted successor blend), POSE_PROBE residuals in `RECORD.md` §3; defect T2-D1 (DEFECT-LIST item 7).

**Applies to.** Every FK-authored two-figure contact on mixamorig-lineage rigs (all girls, all partners built on the same skeleton); probe first, author second.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana tranche-2 lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-112 at ledger line 3669 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-113 (ledger line 3681) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-113
Ledger line: 3681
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

### L-113 — Face-to-face staging cameras: the partner silhouette is the occluder (2026-11-30)

**Lesson.** For face-to-face and front-carry stagings, a front camera on the subject's axis puts the partner's dark silhouette mass between camera and subject and the act reads as a black cut-out with limbs. The readable verdict views are (a) an over-the-subject's-shoulder three-quarter for seated-behind positions (the partner's head and arms clear the subject's silhouette) and (b) a lit-side profile for standing carries. Corollary: check which side of the set has a backdrop before choosing the side — the standing set's lit side had no wall, so the final profile frames read against a black void (presentational defect T2-D2, DEFECT-LIST item 8). Two camera iterations were burned learning this; the FAIL frames are kept in the tranche-2 pack as exemplars.

**Evidence.** `~/workspace/lana-tranche2-20261130/verdict-pack/` — FAIL_t2-2-i_front-camera-occluded.png, FAIL_t2-1-xviii_first-camera-partner-hidden.png beside the final sheets; RECORD §4 camera re-run note.

**Applies to.** Verdict binds for any two-figure staging in the estate's set worlds; choose the camera from the occlusion geometry, not from the act's facing.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana tranche-2 lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-113 at ledger line 3681 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-114 (ledger line 3693) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-114
Ledger line: 3693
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

### L-114 — Velocity correlation cannot attribute motion when every channel shares one clock (2026-11-30)

**Lesson.** A binder's velocity-correlation readouts (breast vs hips, breast vs arm) look like attribution evidence but are not, in any act where all channels are authored on the same drive cycle: on tranche 2 the breast population correlated 0.82–0.99 with the RIGHT ARM on every act, including acts where the arm never touches the bust — the correlation measures the shared clock, nothing else. Attribution for a driven carrier is proven two other ways: (1) a phase audit on EVALUATED values — the carrier's maxima land on the drive's extremes at offset exactly 0 across every cycle; (2) a band change against the same instrument on the predecessor clips (D7 max 1.5 → 5.9 mm, 1.3 → 5.0 mm). Report correlations, if at all, with the non-discrimination caveat attached.

**Evidence.** `~/workspace/lana-tranche2-20261130/RECORD.md` §§2, 4 (audit `work/audit_t2.py`; bind reports `work/bind_reports/`); DEFECT-LIST item 3 closure entry.

**Applies to.** Any gate that reaches for a correlation coefficient to attribute secondary motion — bust, hair, cloth, props — on any girl.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana tranche-2 lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-114 at ledger line 3693 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-115 (ledger line 3705) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-115
Ledger line: 3705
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

### L-115 — pkill/pgrep patterns match their own carrier shell over primo-ssh (2026-11-30)

**Lesson.** A `pkill -f '<pattern>'` issued through primo-ssh kills the remote shell carrying the command itself whenever the pattern text appears in that command line (the estate's waiter-loop self-match trap, in kill form): the first XVIII/I camera re-run recovery attempt terminated its own ssh shell (exit 255) mid-sequence. The safe shapes are: inspect with `pgrep -a` first, kill by numeric PID, and never put a literal process-name pattern in the same command that kills by it. When two render scripts overlap, identify which bash owns which Blender child before killing anything — an orphaned Blender child keeps rendering correctly after its parent bash dies, which can be the desired outcome.

**Evidence.** Lana tranche-2 camera re-run, 2026-11-30 (RECORD §4 note): cam1's bash killed by PID 684629 after inspection; its orphaned seq render completed 241/241 frames with SEQ_DONE in its log.

**Applies to.** All primo lane orchestration and recovery work, every lane.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana tranche-2 lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-115 at ledger line 3705 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-116 (ledger line 3717) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-116
Ledger line: 3717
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

### L-116 — A grouped gesture channel is authoring, not rig: per-bone nodes keep the evaluator untouched (2026-11-30)

**Lesson.** When a rig extension needs a multi-joint gesture (a finger curl, a toe flex), the grouped "one channel curls three links at fixed ratios" shape is inexpressible in the lumen blend graph without evaluator changes — clip channels target single nodes. The extension that stays inside the format is per-bone leaf nodes under the admitted parent (wrist precedent), with the curl ratios living in the clip as channel values: ratios become authoring, not rig policy, and unknown-target refusals stay exact (`LMN-BLD-UNKNOWN-TARGET` naming the node). Proven on the C1 rig: 30 finger nodes (15/hand) added test-side only, the index-point clip freezing as a new artefact while all five V2 clip hashes and the wrist variant stayed bit-identical, per-node. The channel values themselves invert the rest-pose transfer in closed form (ancestor-independent), and the evaluator-space composition cross-checks exactly (middle chain plateau angle = 98° + 56° to 0.01°). Companion measurement rule: tune a curl against the real skin by distal-vert distance to the target surface (LBS over the rig's own groups) — first-guess anatomical angles buried every fingertip; the tuned table holds 2.3–7.9 mm clearance, reproduced bit-for-bit through the full graph→Blender pipeline. When reading skin-stretch at a curl, separate intra-finger edges (tear evidence) from inter-finger webbing edges (they lengthen because fingers part — 3.9× there is anatomy, not damage).

**Evidence.** `~/workspace/finger-segment-20261130/RECORD.md` §§1–6 (harness `dump_poses_v4.rs` on branch `pax/finger-segment-20261130` @ `d30f225`; probe/tuning data on primo `~/.local/share/pax/finger-segment-20261130/work/`).

**Applies to.** Any graph-driven rig extension needing coordinated multi-joint shape — fingers, toes, tails, ears — on any estate rig driven through the lumen blend graph.

origin_lane: qompassai (lumen seat) · content_label: sfw

**Status.** Recorded — proven on the finger-segment lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-116 at ledger line 3717 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-117 (ledger line 3729) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-117
Ledger line: 3729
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

### L-117 — Shader-field features: state variables clip, they never scale (2026-11-30)

**Lesson.** When a face feature is a shader field (B-5 eyes: almond, iris, pupil as distance fields on the head's faces), any animated state variable that enters the feature's own distance divisor rescales the feature whenever the state moves. Prima h-5 divided the iris's vertical coordinate by the aperture (vv = z/(0.105 × aperture)), so the iris was stretched ×1.90 horizontally at the 0.85 baseline and would have re-stretched at every blink depth — the bug-eye was a construction identity, not a tuning miss. The cure pattern: compute each feature's field in fixed object units around the feature's centre (iris Ø constant at every aperture, proven analytically and by rendered width 238 px at apertures 1.00–0.25), and let state variables act only through clip/extinction masks (almond, lash, fade) that cut the field without rescaling it. Gaze travel is preserved by mapping the old normalised gains through the old divisors once, at build time.

**Evidence.** `~/workspace/prima-eye-cure-20261130/VERDICT-PACK.md` items 1–2 (analytic field control aspect 1.000–1.003 across the sweep; census aspect 0.992 vs h-5's 1.85); build `h-6/build_h6.py` on primo.

**Applies to.** Any shader-field face feature (eyes, blush fields, mouth fields) on any estate head built with the B-5 method, and any field-based feature whose size must survive its own animation state.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Prima h-6 eye-cure lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-117 at ledger line 3729 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-118 (ledger line 3741) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-118
Ledger line: 3741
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

### L-118 — Separate material colour from pipeline colour with a flat-drive probe (2026-11-30)

**Lesson.** A rendered colour that disagrees with canon has three possible homes — the material's constants, the node chain's mixing, and the render pipeline (lights + view transform) — and they are separable in one sitting: (1) sample the constants in the saved file against canon samples (h-5's iris centre was 2.5–3.7× too desaturated in G/R at the constant level); (2) drive the BSDF base colour with a flat RGB node at the target colour, bypassing the whole chain — if it still renders washed, the chain is innocent; (3) dose the suspected BSDF term (Specular IOR Level 0.25 → 0.0 moved G/R only 0.348 → 0.316: not the sheen). What remained was the stage's AgX view transform: its channel cross-talk scales with the red channel's HDR value, so bright saturated reds render salmon/pink no matter how pure the albedo (flat (0.80, 0.008, 0.045) rendered sRGB (248, 157, 158)). Consequence for art-directed constants: pick them by the rendered artefact through the estate's own pipeline (deepen albedo, and dim bright accents — cross-talk ∝ HDR red), and record the raw canon samples beside the compensated constants so the compensation stays auditable. A census mask calibrated on flat art (B−G > 8) may also miss the rendered feature (rendered heart B−G = +6): measure with the render's own hue separation and say so in the pack.

**Evidence.** `~/workspace/prima-eye-cure-20261130/VERDICT-PACK.md` colour section (probe scripts `work/probe_spec.py`, `work/probe_vt.py`, `work/probe_flat.py`; flat-drive and dose-response numbers as recorded there).

**Applies to.** Any colour verdict on a rendered artefact estate-wide — face states, costume colours, prop paints — whenever a render disagrees with its source art.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Prima h-6 eye-cure lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-118 at ledger line 3741 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-119 (ledger line 3753) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-119
Ledger line: 3753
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

### L-119 — An upper-arm angle check cannot discriminate Arm vs clavicle shoulder mappings (2026-11-30)

**Lesson.** When a clip's shoulder channel has two candidate target bones (the arm bone vs the clavicle), measuring the UPPER-ARM direction change does not decide it: the clavicle drags its child chain, so both mappings rotate the upper arm by the authored magnitude (Sloane probe: 52.0° vs 51.99° for an authored −52°). The discriminating evidence is downstream: (1) the HAND's displacement direction (mapping A moved Sloane's hand +0.129/−0.244/+0.099 — forward toward her front; the clavicle mapping moved it −0.398/+0.153/+0.144 — backward behind her, wrong for every staged arm use in the set), and (2) forearm composition (the elbow's authored +38° stayed a clean flexion under A; under the clavicle it composed onto a re-axed joint and the forearm direction rotated 56.92°). Rule: a mapping probe must assert on the END EFFECTOR's displacement direction and the child joint's composition, never on the mapped bone's own angle alone.

**Evidence.** Sloane gating tranche, `~/workspace/sloane-gating-tranche-20261130/RECORD.md` §2 (probe scripts `probe_sloane.py` / `probe_gaze2.py` on primo `~/.local/share/pax/sloane-gating-20261130/work/`; official Blender, cured rig).

**Applies to.** Any interpretive joint-name mapping in a clip bind (shoulder/clavicle is the fleet's recurring case; the same trap shape applies to spine/chest segment choices).

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Sloane gating tranche, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-119 at ledger line 3753 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-120 (ledger line 3765) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-120
Ledger line: 3765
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

### L-120 — Clips must carry world-absolute staging; a figure-frame pose binds wrong silently (2026-11-30)

**Lesson.** Sloane's VI clip was authored as a figure-frame pose: joint angles matched from a supine keeper still, but the ~80° global tip-back that makes the figure supine was never authored into any channel. Every document-level gate passed (loop closure 0.0, contact invariant exact, twin digests identical) — only the Blender bind exposed it: bound under the estate's standard law, VI stages an upright seated fold, while its sibling clips II/XIII carry world-absolute staging and bind correctly. A binder-side −80° diagnostic (not clip data) reproduced the specced staging exactly, proving the joint work right and the global rotation missing. Rule: (1) clip staging is world-absolute — pelvis height AND torso orientation live in the channels; a pose lifted from a still must include the still's global orientation; (2) a freeze is not a staging verdict — the first bind of a frozen set is a gate, and a spec/prose-vs-bind staging conflict is a clip defect for the author lane, never silently cured inside the bind.

**Evidence.** Sloane gating tranche RECORD.md §5 defect S-1; verdict pack Item 5 (as-authored frame + labelled diagnostic frame).

**Applies to.** Every hand-authored clip set estate-wide at its first bind; any clip derived from a posed still.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Sloane gating tranche, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-120 at ledger line 3765 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-121 (ledger line 3777) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-121
Ledger line: 3777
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

### L-121 — Pose-bone `matrix.translation` is armature space; partner/staging measures need `matrix_world` (2026-11-30)

**Lesson.** `pose.bones[x].matrix.translation` ignores the armature OBJECT's transform. For a staged partner armature placed by an object offset, armature-space readouts misreport world placement in both directions: Sloane's XIII partner read hips z 0.928 ("floating at standing height") when its world height was already 0.648, and a correction computed from the armature-space number then over-shifted the origin. Rule: any measure of a bone on a non-origin armature is `(armature.matrix_world @ pb.matrix.translation)`; state which space every staging number in a bind report is in.

**Evidence.** Sloane gating tranche RECORD.md §4 (XIII partner staging corrections (a)).

**Applies to.** All multi-armature bench binds and staging measures.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Sloane gating tranche, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-121 at ledger line 3777 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-122 (ledger line 3789) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-122
Ledger line: 3789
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

### L-122 — A loop-constant contact residual is a base-separation defect, not an FK floor: decompose against the reach envelope before iterating rotations (2026-11-30)

**Lesson.** When a two-body contact residual is constant across the whole loop, it is a staging offset, not a pose problem. Before iterating arm rotations, measure the shoulder→target distance against the chain's reach (Arm+ForeArm = wrist reach; +Hand = fingertip reach): if the target sits outside the fingertip envelope, NO rotation can close the gap and rotation iterations will only wander (the tranche's "deeper iteration measured worse, 0.30 m" was this). Decompose the residual into along-arm-axis (base separation) and perpendicular (aim) terms; the cure is the base staging (hips offset, spine lean) first, arm aim second. Lana XVIII's 0.23 m "FK floor" decomposed as 0.181 m along-axis + 0.129 m perpendicular, with the target 0.701 m from his shoulder against a 0.627 m fingertip reach — a restage (partner hips z −0.12 → +0.08, spine lean, reins-arm re-aim) closed it to 0.052 m loop-wide with the receiving figure's channels untouched.

**Evidence.** Lana tranche-2 CURE-T2-D1.md §§1–3 (probe_t2d1 decomposition + sweeps, binder POSE_PROBE re-measure on the re-bound freeze).

**Applies to.** Every two-body contact defect in FK-authored clips (all rig-iteration tranches, the capstone).

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana T2-D1 cure lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-122 at ledger line 3789 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-123 (ledger line 3801) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-123
Ledger line: 3801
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

### L-123 — Prove a cure's blast radius mechanically: channel-level source diff + unchanged-side bind measures (2026-11-30)

**Lesson.** A cure that claims "only the partner staging changed" proves it two independent ways: (1) a mechanical channel-level diff of old vs new clip source — the changed set must be exactly the claimed channels (T2-D1 cure: 8 channels, all `partner:*`, plus op_log; zero of her channels); (2) the untouched figure's bind measures must return identical numbers on the re-bind (her D7 4.8/3.0 mm, D3 0, populations 743/585/26/216 — byte-for-byte the pre-cure bind's values). Either check failing means the cure touched more than it claims, whatever the builder diff looks like.

**Evidence.** Lana tranche-2 CURE-T2-D1.md §§2, 4 (source channel diff; bind report comparison binds/t2-1-xviii vs binds/t2-1-xviii-cure).

**Applies to.** All cure lanes on frozen clip sets (rig-iteration programme, defect cures generally).

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana T2-D1 cure lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-123 at ledger line 3801 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-124 (ledger line 3813) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-124
Ledger line: 3813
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

### L-124 — A gate instrument is evidence-of-record: deleting the verifier tree strands the verdict it carried (2026-11-30)

**Lesson.** The Maren finish lane's Stage A re-run (fixed-gate 24/24 byte-identity, B5 holds census) depended on two tool trees outside the lane's own workdir — `maren-motion-fix-20261119` (motion_pose, contact_membrane, render_motion, check_contact) and `laplace-video-factory-20261111` (accept_character harness). Both were deleted from primo after 2026-11-20, when continuation 7 last ran them; recovery routes (pax tree, VM mirrors, trash, GH mirrors, snapper) were exhausted in continuation 9. The archived readings stand as evidence, but no future candidate can be re-gated against them, and the milking scene's re-bind acceptance is capped at the archived record. Rule: a tree that carries a gate instrument named in any lane's gate is evidence-of-record and joins the cleanup exclusion list by name; a lane that discovers its instrument missing records the affected gates NOT RUN, never waived or re-implemented-and-compared (a re-implementation is a different instrument and its numbers are not comparable to the archive).

**Evidence.** Maren finish REPORT.md continuation-9 section (reconciliation + recovery search); same failure class as the C-01 IL2CPP rung loss and the StopKing §6.1 evidence loss, 2026-11-30.

**Applies to.** Every gated lane; cleanup passes estate-wide.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Maren finish continuation-9 lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-124 at ledger line 3813 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-125 (ledger line 3825) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-125
Ledger line: 3825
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

### L-125 — Verify a claimed material split by slot census in the same session (2026-11-30)

**Lesson.** Continuation 6 reported a two-tone lip build; the split's seam constant (z 1.5323) sat 13–20 mm below the actual lip band (poly centres z 1.5457–1.5528), so the condition never fired and all 1,920 lip polys carried the upper tone through two more continuations of judging. The defect was invisible in renders (a single dark-rose band reads as a lip) and only a per-slot polygon census exposed it. Rule: any build step whose effect is a material/slot reassignment ships its post-build slot census (polys per slot) in the same record that claims it; a claimed split with a zero count on one side is a failed step, not a style choice.

**Evidence.** Maren finish evidence/continuation-9 (model-census.json; build-build.json lip split upper 1,470 / lower 450 after the cure).

**Applies to.** All material-region builds (lips, garment splits, eye patches) on every rig lane.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Maren finish continuation-9 lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-125 at ledger line 3825 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-126 (ledger line 3837) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-126
Ledger line: 3837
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

### L-126 — Portrait colour samples read ~2 stops pale under the lane render rig; fringe locks must end above the brow (2026-11-30)

**Lesson.** Two coupled finish traps on Maren, same family as Prima's h-6 AgX floor: (1) hair materials set to the portrait's raw sRGB samples rendered pale salmon under the lane's neutral rig (key 300 + ambient 0.43 + AgX); the hues were right and the value was wrong — darken toward the rig and judge only on the rig's renders. (2) Curve-ribbon fringe locks whose tips reach eye level in front of the face read as fingers, whatever their colour; fringe points end above the brow line with the last point tucked back toward the head, and face-framing locks sit out at the cheeks (x beyond the jaw line) so they frame rather than cover.

**Evidence.** Maren finish verdict-pack/continuation-9 (v1 vs v2 face renders in the continuation-9 build record; judging-face.png).

**Applies to.** All portrait-governed finishes using ribbon hair and sampled palettes.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Maren finish continuation-9 lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-126 at ledger line 3837 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-127 (ledger line 3849) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-127
Ledger line: 3849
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

### L-127 — A binder diagnostic transform can be promoted into clip data exactly, and proven by re-render (2026-11-30)

**Lesson.** When a binder diagnostic (a binder-side transform added to expose a staging defect) proves the intended read, the cure is to compose that exact transform into the clip's channels — not to keep the binder patch and not to re-derive an approximation. The promotion is mechanical when the binding law is known: Sloane's binder assigns clip quaternions to pose bones verbatim, so the diagnostic's pre-multiplied constant (aa((1,0,0), −80°) on the hips) composes key-for-key into the hips rotation channel in the same order, and the re-bind at diagnostic 0° reproduces the diagnostic frame to within render rounding (113 of 589,824 px, max channel delta 2/255 — the documents' 6-decimal value rounding at silhouette edges). Two disciplines make it a proof rather than a claim: (1) render the cured bind from the diagnostic's exact camera with the binder transform REMOVED, and pixel-compare against the original diagnostic frame; (2) re-check the document invariants the transform could plausibly touch (here the grip invariant, channel-level, deviation 0.0 — a staging rotation about the hips origin moves no contact channel). A constant composed into every key of a channel also stages the whole loop, not just the judged frame — verify the loop point carries it too.

**Evidence.** Sloane VI S-1 cure: sloane-gating-tranche-20261130/RECORD.md §8 (derivation, gate table, cure-check comparison); verdict-pack addendum Items 5R/6R.

**Applies to.** Any clip cured after a binder-diagnostic exposure (staging rotations first of all); any lane tempted to leave a proven diagnostic as a permanent binder-side patch.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Sloane VI staging-cure lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-127 at ledger line 3849 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-128 (ledger line 3861) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-128
Ledger line: 3861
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

### L-128 — Battery bookkeeping: probe resets wipe sibling applications, and renders re-pose from the clip action (2026-11-30)

**Lesson.** Two bookkeeping traps in bend-battery adaptations, both producing confident wrong artefacts while the gate numbers look plausible. (1) A sign-probe loop that calls `reset_pose()` between probes wipes any sibling bone application already in place: a two-bone spine application (15° + 15°) read headframe 15.0° for an applied 30° and gated FAIL on a healthy rig. Rule: in any multi-bone application, probe every sign first, then apply all — never interleave probe and apply across bones. (2) On an animated GLB, Blender's render evaluates the imported clip action over pose-bone script state, so battery pose frames show the clip's frame pose (or rest), not the applied battery pose — while the measures, taken through `view_layer.update()` in the same session, read the script poses exactly. Pose frames from an animated artefact are only honest after the action is stripped for the render section; measures need no such cure, and the proof is a no-action control GLB reading identically.

**Evidence.** C-03 GLB-pack lane, 2026-11-30: `C-03-GLB-PACK-RECORD.md` §3 (incidents 1–2; first-run spine FAIL recorded and struck as an instrument artifact; post-cure measures byte-identical, control GLB identical on every read).

**Applies to.** Every A10.1 battery adaptation and any lane rendering battery poses from an animated export.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the C-03 GLB-pack lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-128 at ledger line 3861 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-129 (ledger line 3873) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-129
Ledger line: 3873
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

### L-129 — Flexion planes degenerate on axis-aligned and exactly-straight skeletons (2026-11-30)

**Lesson.** The axis-corrected battery (L-102) derives the flexion axis from the joint chain's own segment plane. On synthetic/data skeletons that plane can be degenerate or unanatomical, in three named ways: (1) an exactly straight chain (rest included 180.0°) has no segment plane — the cross product is zero and a normalized noise vector becomes the axis (here f32 rounding landed on the vertical; a different artefact could land anywhere). Give the instrument a deliberate fallback axis for the degenerate case (for a straight lateral arm: the vertical, door-swing plane) with the closure probe still choosing the sign. (2) `seg × forward` degenerates to the vertical when the segment is lateral: a shoulder "overhead" application about that axis is a yaw — and a direction-delta read still reports the full applied angle (165.0°), so the gate passes while nothing was raised. The overhead application must rotate about the forward axis itself (frontal raise plane), sign-probed by upward hand travel. (3) When every rest offset sits in one coordinate plane (all z = 0), the chain's segment plane IS that plane: the knee folds frontally, not sagittally. That is the convention's honest output on such a rig — name the plane in the verdict pack rather than letting a front-view frame imply a sagittal fold that never happened.

**Evidence.** C-03 GLB-pack lane, 2026-11-30: `C-03-GLB-PACK-RECORD.md` §3 (incident 3 + plane note); battery adaptation `measure_battery_refrig.py` on primo (`~/.local/share/pax/c03-glb-pack-20261130/`); post-cure gate reads unchanged (elbow 110.0, shoulder 165.0) with frames showing the named poses.

**Applies to.** Any battery run against a generated, synthetic, or data-rig skeleton (ingest reference rigs, template rigs before art pass), and any adaptation that derives application axes from cross products.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the C-03 GLB-pack lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-129 at ledger line 3873 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-130 (ledger line 3885) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-130
Ledger line: 3885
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

### L-130 — A toon-bundle bake is an extraction, not an authoring: census the blend's image list before commissioning one (2026-11-30)

**Lesson.** The R8 bundle bake (export_prep_r8.py) creates nothing: it extracts four data textures the character's build already authored (PackedData / Ramp / FaceSDF / SphereMap) and re-carriers the materials. A character whose shading architecture is constant-Principled material zones + shape keys has nothing to extract — the bake's inputs do not exist, and no honest bundle can be produced until a data-authoring pass (packed UV set + PackedData bake, painted FaceSDF island, palette ramp/sphere) has run on that rig. The tell is mechanical and cheap: the blend's image list is empty and every mesh carries a single UV layer. Census `bpy.data.images` + per-mesh UV layers BEFORE commissioning a bundle bake for any character; a zero-image census closes the question in one headless run. Per-girl register fact (Lana only): every blend in her lineage — rung-1 baseline/build, rung-2, rung-3 RoR and successor, tranche-1 RoR, the admitted retopo — carries zero images; her face detail is material bands (Blush/Freckle/Brow/LipShadow…) plus Fac_* shape keys, by the design her admission ratified.

**Evidence.** L-1 bundle-bake lane, 2026-11-30: capstone model census RECORD.md, L-1 appendix (headless censuses of seven Lana blends, all `images: []`; admitted GLB carries TEXCOORD_0 only, no TEXCOORD_1; planted pin control REFUSED/MATCH).

**Applies to.** Any future bundle bake or toon-contract staging for a character not built through the canonical-base data programme (Fleet-A girls first): run the image/UV census at commissioning, and price the data-authoring pass as its own tranche when the census comes back empty — never let a bake lane discover it mid-flight, and never fill the gap with borrowed or synthetic sidecars (a borrowed ramp/sphere restyles the character; a synthetic SDF is the G1-fixture failure mode).

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the L-1 lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-130 at ledger line 3885 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-131 (ledger line 3897) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-131
Ledger line: 3897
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

### L-131 — Patch-carrier winding is per-construction, and a carrier can be probe-alive yet render-occluded (2026-11-30)

**Lesson.** Two facts from Sloane's S-2 carrier graft (blush/tear/dilate/tongue patch carriers, L-35 pattern). (1) Triangle winding for radial patch fans is NOT uniform across the patch: on a face whose front is −Y, the centre-fan triangles (centre, ring[k], ring[k+1]) and the tear-strip rows need one order, while the ring quads (inner[k], outer[k], outer[k+1]) / (inner[k], outer[k+1], inner[k+1]) were already correct in the opposite order. A blanket flip "to fix the normals" fixed the fan and broke the quads — an evaluated-mesh normal census by material read 20 front / 40 inward on the intermediate blend; the split winding reads 60/60 front. Census the normals per material after any graft; never trust a uniform winding rule. Wrong-wound patches render pale/washed under the bench sun instead of taking their palette. (2) A carrier can pass every geometry probe (emergence 0→1, centre crossing the cavity plane) and still be invisible in every render: Sloane's tongue lozenge moves correctly but the template face's mouth is a flat lip-coloured trapezoid with no oral aperture, so the lozenge is occluded from all frontal views (forced-max diagnostic pixel-identical to carrier-off). "The sculpt admits a carrier" splits into admits-the-geometry vs admits-the-visibility — a verdict pack must test visibility with a carriers-off pixel pair at the judged frame, not infer it from the probe.

**Evidence.** Sloane S-2 carrier rung, 2026-11-30: `~/workspace/sloane-s2-carrier-20261130/RECORD.md` §4–§5 (normal censuses, winding cure with rule-13 strikes on the two superseded grafts, tongue forced-max diagnostic); primo lane `~/.local/share/pax/sloane-s2-carrier-20261130/` (build_carriers.py, probe_carriers.py, diag_tongue.py).

**Applies to.** Every patch-carrier graft (L-35 family) on any rig, and any Rule-10 expression verdict that rests on a probe alone.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Sloane S-2 carrier rung, 2026-11-30 (self-reported; the rung's admission is the Owner's pending eye act).

---

Provenance: rig-lessons ledger entry L-131 at ledger line 3897 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-132 (ledger line 3909) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-132
Ledger line: 3909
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

### L-132 — Pixel edits to a packed Blender image are lost on save unless re-packed; save_render is not paint of record (2026-11-30)

**Lesson.** Two image-buffer traps from the P-1 merge bake, both caught only because a buffer hash was taken before and after. (1) A packed image (`packed_file` set, SOURCE FILE) whose pixels are edited via `img.pixels.foreach_set` keeps the edit in-session — a same-session hash read-back shows the new buffer — but `save_as_mainfile` writes the ORIGINAL packed bytes; on reload the edit is gone and renders come back pixel-identical to the pre-edit artefact. The cure is `img.pack()` after the edit, before saving; the proof is a RELOAD hash in a fresh process, never the in-session hash. (2) `img.save_render()` writes the image through the scene's display transform (AgX), shifting every value — the file it produces is a display copy, not the paint of record. A paint-of-record PNG must be dumped from the raw buffer with the sRGB encode done explicitly (the R8 sidecar `.rgba` dumps already work this way). Corollary: a blend whose packed image was re-packed is not byte-twin-stable across save sessions (packed-block placement varies) even when its decoded content is bit-identical — pin such artefacts by file sha + decoded-buffer hash, and prove build determinism at the buffer level.

**Evidence.** P-1 merge lane, 2026-11-30: capstone model census RECORD.md, Appendix P-1 (first bake lost: reloaded atlas hash `6b1b0f06…` = pre-bake; after the `img.pack()` cure: `942f0e1c…` across four independent builds and after reload; save_render copy read (205,71,72) where the buffer's paint reads (250,26,38)).

**Applies to.** Every lane that edits image pixels inside a .blend (atlas bakes, texture cures, SDF repaints) and every stage record that cites a textures/ PNG as paint of record.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the P-1 merge lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-132 at ledger line 3909 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-133 (ledger line 3921) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-133
Ledger line: 3921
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

### L-133 — A shader-field cure transfers to a kit-and-atlas artefact only as a bake; the consumption form decides the transfer form (2026-11-30)

**Lesson.** The h-6 eye cure is a procedural field (node graphs evaluating an iris distance field + heart SDF in head-object space). The canonical base consumes head materials through a texture atlas (toon graphs in the blend, Principled carriers in the GLB, the engine shader) — and glTF carries no node fields — so the field cannot be "applied" as materials at all. The clean transfer is to evaluate the same field equations per surface point over the consuming artefact's atlas islands (barycentric UV→world rasterization), painting every stacked surface (sclera/iris/pupil) with the one field so the composite stays coherent across the stack; the field's other terms map to the artefact's own carriers (highlight/lash geometry, shape keys) instead of being forced into the bake. Fit constants are re-derived on the serving artefact (estate rule 4): the source's almond proportions do not survive a rounder opening, and the honest outcome is a balanced split with the residual named (sclera-above 0.055 vs canon 0.00), not a silent import of the source's numbers. Gate the transfer by the source artefact's own measures run on the new artefact's renders in BOTH pipelines, with the source render as the detector's positive control and the pre-merge artefact as its negative.

**Evidence.** P-1 merge lane, 2026-11-30: capstone model census RECORD.md, Appendix P-1 (iris aspect 0.765/0.739 → 1.000/1.000 in Blender, 0.851 → 1.000 in the engine; heart detector −0.15/−0.22 → +0.43/+0.27; GLB census identical apart from the embedded atlas image).

**Applies to.** Any future transfer of a procedural/material cure between artefacts with different shading architectures (head-phase takes → canonical bases, factory heads → game rigs): name the target's consumption form first; if it is a texture, the transfer is a bake, and the source's live graphs stay in their own tree as the reference of record.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the P-1 merge lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-133 at ledger line 3921 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-134 (ledger line 3933) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-134
Ledger line: 3933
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

### L-134 — Packed-ID bakes: per-island rasterization, painter priority, and a 1-texel dilation for the flip fixed-point row (2026-11-30)

**Lesson.** A packed material-ID channel survives the engine census when it is authored as (a) per-island triangle rasterization in wrapped UV space — never bounding-box fills (Prima's bbox bake: face 65.1%, body read as hair); (b) an explicit painter priority where islands overlap (ascending ID/mesh/zone so garments paint over body); and (c) a 1-texel dilation of every island after painting. The dilation is not cosmetic: under the engine's effective addressing (row = P−1−floor(v·P) at exporter-flipped UVs), paint on exact texel-integer rows — above all v = 0.5, the flip's fixed point, where atlas cell centres love to sit — reads one row off, and a point-UV zone (a whole island on one texel row) reads as background entirely (Lana: Mouth 0.0, Pupil 0.93, Shoe 0.82 before dilation; 1.0000 on 38,666 samples after, controls tripping). A V-flipped sidecar is NOT the cure: measured, it inverts the census (F 0.9967 → 0.2022); the unflipped dump is the engine-correct pairing.

**Evidence.** Lana data-authoring tranche, 2026-11-30: `~/workspace/lana-data-authoring-20261130/RECORD.md` (blend census 1.0000/38,460; GLB census 0.9967 → 1.0000/38,666 across the dilation; probe of the disagreeing samples showing every miss at v = 0.5, row 511 vs paint 512).

**Applies to.** Every future packed-channel bake or re-bake (any girl, any atlas): rasterize per island, order the painters, dilate one texel, and census under the engine's addressing with planted flip/wrong-UV controls in the same session.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana data-authoring lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-134 at ledger line 3933 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-135 (ledger line 3945) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-135
Ledger line: 3945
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

### L-135 — Packed-image edit persistence: img.save() between the edit and pack() silently restores the old bytes; zero-user packed images are dropped on save (2026-11-30)

**Lesson.** Sibling to L-132 (re-pack after pixel edits), with the ordering trap made explicit: on an already-packed image, `pixels.foreach_set` → `img.save()` (PNG write) → `img.pack()` → `save_mainfile()` persisted the OLD packed bytes — the PNG on disk was new, the blend was not, and the failure is silent (a later census reads the stale field and looks like a paint defect). The incantation that persists, proven by a sentinel-texel write/read-back probe: `foreach_set` → `update()` → `pack()` → `save_mainfile()`, with no `img.save()` in between (write PNG twins in a separate pass or from the saved blend). Second trap in the same lane: a packed image with zero users (a sidecar texture no material references) is dropped from the file on save; set `use_fake_user = True` on every authored sidecar image at creation.

**Evidence.** Lana data-authoring tranche, 2026-11-30: `~/workspace/lana-data-authoring-20261130/RECORD.md` process notes (SDF repair persisted to PNG only; sentinel probe isolating the ordering; SphereMap vanishing across two saves until fake-user).

**Applies to.** Any lane editing packed images in place (bakes, cures, sidecar repairs) on this Blender build: persist with the proven order, verify by re-opening and reading a texel, and fake-user every sidecar image.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana data-authoring lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-135 at ledger line 3945 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-136 (ledger line 3957) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-136
Ledger line: 3957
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

### L-136 — Painting an SDF field on a self-overlapping retopo UV: painter priority by depth, front-most last (2026-11-30)

**Lesson.** A retopo UVMap is not an atlas: Lana's eye sphere-unwraps tile the whole texture and her head's front/side/back skin share texels, so a face field painted in polygon order is overwritten by whichever surface comes last in the mesh, not the one the viewer (or the engine's forward fragments) sees — the first paint read R 0.224–0.588 with the lip/blush masks at 0.0 on their own zones. Cure: paint back-most first, front-most last (sort face triangles by centre depth descending), so at every contested texel the visible front surface's field wins; the off-face texels the sphere-unwraps spray are irrelevant because the engine samples the field at the surface's own UVs. Verify at named front-surface texels (a lip texel must carry the lip mask at 1.0), not from global channel statistics, which the spray inflates.

**Evidence.** Lana data-authoring tranche, 2026-11-30: `~/workspace/lana-data-authoring-20261130/RECORD.md` (probe proving the contested texel UV (0.708, 0.483) is covered by 16 face triangles with the side-of-head surface last in polygon order; after the depth-ordered repaint, front-face R 0.70–0.88 and G/B/A reach 1.0 on their zones).

**Applies to.** Any field painted into a character's original UVMap (SDF, masks, wear) on retopo geometry: assume overlap, order painters by depth, and probe named texels on the visible surface.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana data-authoring lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-136 at ledger line 3957 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-137 (ledger line 3969) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-137
Ledger line: 3969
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

### L-137 — Shape-key writes via kb.data do NOT sync mesh.vertices on Blender 5.3: probe all three buffers (2026-11-30)

**Lesson.** Writing shape-key coordinates with `key_blocks[i].data.foreach_set("co", …)` updates the key-block buffer only; `mesh.vertices` keeps the old positions as a separate, stale buffer. Evaluation (depsgraph, renderer, glTF exporter) follows the **key block**, so an export can be correct while every direct reader of `mesh.vertices` — measurement instruments, centroid probes, census helpers that sample `me.vertices[vi].co` — silently measures the *old* geometry. On the Lana figure build the first probe read the admitted bob (z-min 1.008) on a blend whose evaluated hair already reached 0.676. Cure: after writing key blocks, write the new Basis into `mesh.vertices` as well, and verify with a three-way probe (mesh.vertices / Basis kb.data / evaluated mesh) that all three agree before any measurement is trusted.

**Evidence.** Lana figure tranche, 2026-11-30: `~/workspace/lana-data-authoring-20261130/RECORD.md` (figure-tranche section; probe_buffers.py output: mesh.vertices z-min 1.0079 vs Basis kb.data 0.676 vs evaluated 0.676 on the unsynced build; all three 0.676 after the sync write).

**Applies to.** Any lane that authors geometry by writing shape-key data programmatically (fields, dials, cures) on this Blender build: sync both buffers, probe all three, and treat a measure instrument that reads mesh.vertices as unproven until the probe passes.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana figure lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-137 at ledger line 3969 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-138 (ledger line 3981) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-138
Ledger line: 3981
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

### L-138 — Shared-vertex (smooth) exports emit EMPTY morph accessors that the gltf crate rejects (2026-11-30)

**Lesson.** Blender's glTF exporter splits vertices per loop under flat shading and shares them under smooth shading. Under flat shading, loop-split rounding noise gives every morph target at least one nonzero delta (~1e-9), so all-zero targets export as sparse accessors and parse fine. Under smooth/shared-vertex export the same targets are honestly all-zero, and the exporter writes them as **empty accessors — neither bufferView nor sparse** — which the engine's gltf parser rejects ("bufferView: Missing data"). Lana's figure export carried 117 (all Lana_Body targets on small prims). Cure: a deterministic post-export pass that gives each empty accessor an explicit zero-filled bufferView (asserting min/max are zero first); decoded data is unchanged — the GLB census output was byte-identical before and after. Any estate rig that gains shade smoothing or any other vertex-sharing change must expect this encoding step in its export pipeline.

**Evidence.** Lana figure tranche, 2026-11-30: `~/workspace/lana-data-authoring-20261130/RECORD.md` (encoding-cure section; admitted Lip prim target 0 = sparse count 1 of 42 vs figure empty accessor, count 16; fix_empty_accessors.py; census totals F 1.0000 / 18,434 identical pre/post cure).

**Applies to.** Every estate GLB export where shading or vertex sharing changes, and any consumer-side parse failure mentioning missing bufferView data on morph accessors: check for empty accessors before suspecting the data.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana figure lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-138 at ledger line 3981 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-139 (ledger line 3993) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-139
Ledger line: 3993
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

### L-139 — Analytic field authoring on shape-keyed rigs: delta preservation, and clearances from the FINAL geometry (2026-11-30)

**Lesson.** A geometric field (lengthen, flare, project) can be authored onto a fully shape-keyed rig without touching topology or re-baking anything: compute the displacement D on Basis positions, then set every key K′ = D(Basis) + (K − Basis). Each key's delta is preserved to float32 rounding (measured max deviation 5.96e-08), morph counts and the packed-data census survive by construction, and the build is deterministic (twin builds decoded-identical). Two disciplines make it safe: (1) when fields stack, derive every clearance/profile from the geometry the earlier fields produce — hair front locks cleared against the *admitted* chest hung 3.6 cm inside the *projected* chest until profiles were re-derived post-bust-field; (2) identity regions are excluded by construction (component/zone masks with asserted counts), not by care.

**Evidence.** Lana figure tranche, 2026-11-30: `~/workspace/lana-data-authoring-20261130/RECORD.md` (method + gates: twin build A == B decoded, delta deviation 5.96e-08, ID census 1.0000 both sides, hair width 0.103 → 0.352 H, lowest point 0.422 → 0.618 H, bust depth 0.232 → 0.277 m).

**Applies to.** Any rig-iteration tranche that must change a rig's figure while its data bundle, morph set and identity lock all survive: fields + delta preservation first; sculpt/retopo only where a field provably cannot reach (and name that wall).

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — proven on the Lana figure lane, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-139 at ledger line 3993 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-140 (ledger line 4005) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-140
Ledger line: 4005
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

### L-140 — Transposition measurement findings: distal ASF convention, Prima cloth scale noise, proportion–skate tradeoff (2026-12-01)

**Lesson.** Three findings from the Mocap Transposition Programme's accuracy battery (record: `~/workspace/mocap-transposition-20261130/RECORD.md`, Phase C), each rig-relevant:

1. **Acclaim/ASF joint positions are DISTAL** — the joint named by a bone sits at that bone's far end (lfemur's position is the knee, lfoot's the toe). Any leg-length or proportion figure derived from an ASF/AMC source must use the lhipjoint→ltibia pair for hip→ankle (0.8399 m on CMU subject 02); the lfemur→lfoot pair reads knee→toe (0.4601 m) and silently inflates a retarget root scale ×1.83. The estate's generated ASF mapping carried the wrong pair; corrected in lumen-ingest asfamc.rs (2026-12-01). The same trap waits in any oracle/BVH conversion of an ASF skeleton: the estate's BVH fixture inherited the distal convention in BVH clothing — proportion pairs follow the profile's construction, not the file format's label.
2. **Prima's GLB carries decomposition-noise rest scales on 24 cloth nodes** (worst deviation 2.6e-5 from unit, Cloth_Skirt chain). Harmless to rendering, but the retarget core refuses non-unit rest scale by name (LMN-ING-RIG-SCALE) — rig documents derived from inverse bind matrices should snap near-unit scales (≤1e-4) to exactly 1.0 at extraction; Prima's document was snapped and re-verified (FK worst error 0.0162 mm vs the 1 mm gate). Per-girl fact: only Prima's document carried scale fields; the other twelve extracted rig documents carried none.
3. **Proportion differences surface as either pose error or skate — pick consciously.** World-delta rotation transfer (the core's mode) preserves contacts (added skate ≤ 0 mm vs re-expression across the battery) at the cost of limb-direction error on differently-framed rigs (legs ~33°, arms ~57° mean vs CMU source directions). A direction-faithful transfer prototype removed the direction error (legs 0.9°, foot reach 0.46 m → 0.03 m) but exposed 149 mm mean contact-interval skate on the left foot, because Prima's femur:tibia proportions differ from the source subject's: direction matching preserves directions, not foot paths. A contact-locking (IK) stage is the priced cure; per-girl femur:tibia ratios from the Phase A rig documents are its input. Per-girl fact: Lana's skeleton is node-for-node identical to Solenne's, so proportion findings transfer between those two rigs by identity, not by analogy.

**Evidence.** Mocap Transposition Programme, 2026-11-30/12-01: RECORD.md Phase C (battery tables, planted controls, direction-prototype numbers); primo `~/.local/share/pax/mocap-transposition-20261130/phasec/work/` (results-asf.json, results-part2.json, post-analysis.json).

**Applies to.** Every future mocap/transposition lane, any ASF/AMC or converted-corpus intake, and any rig-iteration tranche whose proportions change (a figure cure that alters segment lengths re-prices that girl's transposition skate).

origin_lane: qompassai · content_label: sfw

**Status.** Recorded — measured on the transposition battery, 2026-12-01.

---

Provenance: rig-lessons ledger entry L-140 at ledger line 4005 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-141 (ledger line 4021) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-141
Ledger line: 4021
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

### L-141 — Photographic pose estimation on multi-body and reclining figures: measured failure shapes (2026-11-30)

**Lesson.** Three findings from the Scene Transposition Test's Phase 1 estimator probes (record: `~/workspace/mocap-transposition-test-20261130/RECORD.md` §7.5), each measured on the estate pipeline (`tools/mocap`, MediaPipe PoseLandmarker Heavy, single-subject) against an Owner-uploaded stylized-3D three-body scene (854×480, 60 fps, 30 s):

1. **A full-frame single-subject run on a multi-body scene does not fail — it merges.** A pose was returned in 895/900 frames, but the tracked landmarks sat BETWEEN the two girl bodies (nose at image (0.490, 0.367) vs the two heads at ≈ (0.28, 0.23) and ≈ (0.73, 0.45)), with ankles/heels/feet visible < 5% of frames. Any consumer that checks only "was a pose found" will ship a merged skeleton. The identity probe — tracked-landmark mean positions vs each body's actual position — is the minimum verification for any multi-body source.
2. **Per-role crops isolate the standing body cleanly and do not save the reclining one.** The standing role's crop returned her track (head/shoulders/hips 99%+ visibility, wrists 77–98%, 66 channels). The reclining role's crop returned a pose in 80.8% of frames whose body axis was misread ("nose" on her torso). Rotating the crop 90° either way returned the SAME misread skeleton (positions within ~0.01 between rotations) at LOWER detection (59% / 41%) with face/finger channels gone — the CW rotation serving as the control that proves the failure is the estimator's person model on reclining figures, not image orientation. Do not spend iterations rotating inputs for a reclining subject on this estimator; the route is hand-authored observed motion for that role, labelled as such.
3. **Occlusion losses are source properties and read directly off visibility rates.** The standing role's ankles were visible 3.6% / 3.3% even in her clean crop (dark lower frame, bed edge) — a finishing work order, not an estimator defect. Per-landmark visibility tables belong in every extraction record so the finishing scope is priced from evidence.

**Evidence.** Scene Transposition Test, 2026-11-30: RECORD.md §7.5a–c; primo `~/.local/share/pax/mocap-transposition-test-20261130/analysis/` (run-full, run-cropA, run-cropB, run-cropBccw, run-cropBcw — clips, loss reports, stage arrays).

**Applies to.** Every future observed-motion extraction from multi-body or non-upright sources; any lane tempted to treat estimator detection rate as track validity.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — measured on the transposition test's Phase 1 probes, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-141 at ledger line 4021 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-142 (ledger line 4037) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-142
Ledger line: 4037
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

### L-142 — Byte-backed packed textures: fidelity floors and flat-value gates live in the code domain (2026-11-30)

**Lesson.** Three findings from the hair re-authoring programme's Phase 2 (record: `~/workspace/hair-reauthoring-programme-20261130/PHASE2-RECORD.md`; PLAN.md §14), measured on Prima's rung-6 artefact family, whose Prima_PackedData image is byte-backed end to end:

1. **A canonical gradient baked into a byte-backed packed image plateaus at 1/255 steps, and that — not the authoring geometry — sets the max fidelity error.** The strip-space gradient (K = 61, 8.07-texel strips) measured within-0.02 = 100.00% / off->0.05 = 0.00% against its baseline, but the max error was 0.00216, attained on a plateau at the gradient extreme (rows 0–5 share one texel value: 207/255 stored vs the float ideal 206.54/255), stacking byte rounding on the texel-centre offset. The float-ideal expectation (0.000363) is unattainable on a byte texture at any K, because the gradient is constant across the strip width. Judge such bakes on band fractions; derive any max-error expectation in the stored domain.
2. **Flat-value gates on byte-backed images are exact only as code equality.** Blender's byte→float readback of code 204 is 0.8000000715 (204 × float32(1/255)) — one float32 ulp above literal 0.80 — so a float-equality gate false-fails a perfect artefact whose every cap texel is exactly code 204. The exactness criterion for a flat region on a byte texture is: the code at every sample + one uniform buffer value. (The same readback puts spec 0.50 at a uniform 0.00196 offset — code 128 — which reads as a phantom bias in float stats.)
3. **Compose a new channel law with an admitted texture cure by surgical island-only edit, never by re-running a full packed stage.** The derivative's packed texture is the admitted base's own image with only the HairBase rectangle rewritten in place (persisted via the L-135 incantation, proven by fresh-process reload and census): packed bytes differing outside the island = 0, so the alpha-ownership cure carried untouched by construction. A full stage re-run regenerates the pre-cure bake and would have destroyed the admitted cure while still passing naive ID checks on the edited island.

**Evidence.** Hair programme Phase 2, 2026-11-30: gates.json (gates 4/5/6/10 numbers, both sampling arms), census-hairv3.json (instrument of record: hair 63.63% → 100%, non-hair regions identical to admission), primo `~/.local/share/pax/hair-phase2-20261130/` (artefact, scripts, evidence).

**Applies to.** Every lane that bakes or gates a packed/byte texture (Prima and every girl on the template), any fidelity gate written against float ideals, and any derivative that must compose with an already-admitted texture state.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — measured on the Phase 2 gate battery, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-142 at ledger line 4037 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-143 (ledger line 4053) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-143
Ledger line: 4053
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

### L-143 — The empty-morph-accessor defect (L-138) is export-shape-dependent: census accessors on every export (2026-11-30)

**Lesson.** The Lana figure-cure tranche's export (subdivision-baked meshes, shared-vertex smooth export — the exact shape that produced 117 empty morph accessors in the figure tranche) contains **zero** empty accessors in 2,102 (1,666 sparse, every morph target populated), verified by a mechanical accessor census of the shipped GLB. Its `lana_r8_fixed.glb` is the raw export byte-for-byte. The difference from the figure export: the subdivision bake writes evaluated surface positions into every key, so no prim's targets are all-zero in the exporter's encoding. Rule: never assume L-138 applies or doesn't — run the accessor census (count accessors with neither bufferView nor sparse) on every export and record the count; a "fixed" file that is byte-identical to the raw export is evidence the cure was unnecessary, not that it was applied.

**Evidence.** Lana figure-cure tranche, 2026-11-30: RECORD.md figure-cure section (accessor census, twin export from the B blend byte-identical at `7c5668f1…`); primo `~/.local/share/pax/lana-figure-cure-20261130/out/`.

**Applies to.** Every glTF export lane in the estate, and any post-export cure pass whose necessity is asserted rather than measured.

origin_lane: NTRanch · content_label: sfw

**Status.** Recorded — measured on the cure tranche's export census, 2026-11-30.

---

Provenance: rig-lessons ledger entry L-143 at ledger line 4053 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-144 (ledger line 4065) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-144
Ledger line: 4065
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

### L-144 — Direction transfer cures delta retarget reach; its failures are twist-at-amplitude and chord geometry, and its instruments have their own traps (2026-12-01)

**Lesson.** Five findings from the mocap retarget cure (lumen-ingest direction mode + IK contact lock; record: `~/workspace/mocap-transposition-20261130/RECORD.md`, Phase C cure section; landed lumen main `da64df64`):

1. **World-delta transfer is the wrong default between mismatched bone-frame conventions; segment-direction transfer is the cure for limbs.** Solving each joint's world rotation so its segment takes the source segment's direction (alignment ∘ delta-twist about the current segment axis) took leg direction error from ~33° to ≤3.6° on every measured cell and foot reach from 427–663 mm to 25–50 mm (walk/run/jump), on all five characters. The mode needs the profile's segment convention stamped (distal: segment ends at the joint — ASF/AMC; proximal: starts at the joint — BVH/Mixamo-style); refuse unstamped profiles by name rather than guessing.
2. **Direction matching preserves directions, not foot paths — the skate it introduces is concentrated, and a foot pin removes it.** The prototype's 149 mm skate was ONE mid-swing window (frames 86–93) where the direction ankle dips low+slow while translating. Pinning the ankle to its window-open position during contact intervals (two-bone IK, pole = unpinned knee, ankle rotation preserved) read 0.0 mm skate on walk — but only with single-sample half-weight ramps: a two-sample ramp leaked one frame of drift into the measuring window (56.6 mm). Contact intervals must be detected on the TRANSFERRED tracks (source foot points roll heel-to-toe and satisfy contact constants only sparsely), unioning the stance-of-record mode's windows with the shipped mode's.
3. **A chord-expectation reach metric prices limb bend as error, and the price scales with chain length.** Expected effector = chain root + chord direction × FULL chain length, so a correctly-directed bent limb reads length−chord. Proven intrinsic by measuring the re-expression against itself (Lana walk hands 218.6/234.4 mm; the shipped clip read 215/244). A reach bound calibrated on one character's proportions (Prima's 0.449 m arms → 150 mm) does not transfer to longer-armed rigs (0.537 m). Direction-error metrics (degrees) are the proportion-fair gate; reach bounds must be proportion-scaled or per-character.
4. **The single-reference twist decomposition degrades with arm amplitude.** Legs ≤3.6° everywhere; arms 7–8.6° at walk, 12.6–14.8° run, 22.7–24.4° dance. The rest-direction twist reference, rotated by the joint delta and re-projected, can swing through the segment axis at large rotations. The priced cure is a parallel-transport reference or an elbow-pole two-bone arm solve — not a tolerance loosening.
5. **Instrument traps, both directions.** (a) A clip freeze hash that covers the profile-document hash re-freezes every clip when a profile field is stamped — channel equality, not freeze equality, is the durable no-regression gate. (b) An oracle that roots top-level bones at a virtual root silently delta-transfers the spine in the EXPECTATION while the core direction-solves it — a 35–58 mm phantom upper-body divergence with legs at exactly 0.0 mm. When core and re-expression disagree on one chain only, suspect the instrument's hierarchy before the core.

**Evidence.** Cure battery 2026-12-01: 14 ASF/AMC cells + BVH + 2 mocap, planted controls tripped (mis-scaled 160.0 mm, elbow↔knee swap 34.0 mm vs the 20 mm bound), workspace gates 794/0; primo `~/.local/share/pax/mocap-transposition-20261130/phasec/work-cure/` (results JSONs, instruments `expect_dir_lock.py`, `run_battery_cure.py`).

**Applies to.** Every retarget/transfer lane (any source convention onto any rig family), every chord-style reach gate, and every core-vs-re-expression battery in the estate.

origin_lane: qompassai · content_label: sfw

**Status.** Recorded — measured on the cure battery, 2026-12-01.

---

Provenance: rig-lessons ledger entry L-144 at ledger line 4065 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-145 (ledger line 4083) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-145
Ledger line: 4083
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

### L-145 — Drop lists govern target driving, never source kinematics; the "twist degradation" of L-144 finding 4 was a frozen source FK (2026-12-01)

**Lesson.** Four findings from the retarget remainders lane (W2 bound replacement + W1 cure; record: `~/workspace/mocap-transposition-20261130/RECORD.md`, "Retarget remainders" section; landed lumen main `8dd12dfb`):

1. **Freezing a drop-listed joint in the SOURCE FK deletes its motion from every descendant's world transform — and the error masquerades as a downstream solve defect.** lumen-ingest's source sampler read a joint's channel only when the joint was mapped; the ASF mappings drop-list the articulated `upperback`/`lowerneck`, so their locals froze at rest. The result presented exactly like L-144 finding 4's "twist degradation": arm error growing with amplitude (walk 7–8.6°, dance 22.7–24.4°), legs clean. It was neither twist nor solve: the core's humerus segment direction sat 7.317° off the oracle's (the clip's measured segment error to two decimals) because the source skeleton being measured never moved its upper back. The drop list's own reasons stated the correct semantics ("folds the back into spine/chest"; a sibling entry: "its rest offset still contributes to source forward kinematics") — a drop is a statement about which TARGET joints are driven, never about the source's own kinematics. Cure: the source FK samples every channel; drops govern driving + the loss census only. Under the cure, trajectory against the independent oracle reads 0.0 mm mean / 0.0 p95 on all 14 ASF cells and arm segment error 0.0°. **L-144 finding 4's mechanism is superseded by this entry** (its numbers stand as measured; its attribution and priced cure do not).
2. **A path-dependent measure (parallel transport) is a divergence amplifier — use it as a forensic instrument.** The commissioned PT twist reference changed no arm number, but core-vs-instrument phi series under PT localized the defect exactly: legs/spine Δ = 0.00° (sd 0.00, 1,123 frames) while the upper body diverged 15–55°, and the segment-direction comparison under a fitted basis (det +1.0) pinned the first divergent segment. When two implementations of one algorithm disagree, compare their intermediate series per joint, not their outputs: the boundary between exact agreement and divergence is the defect's address. (Corollary: delta-mode locals are ancestor-invariant — an ancestor's rotation cancels between parent and child world deltas — so a frozen ancestor shows in delta mode only at boundary channels; direction mode, which reads FK positions, takes the full error. Know which mode your gate exercises before pricing a defect's blast radius.)
3. **A proportion-scaled bound needs a self-re-expression calibration check, and the floor can grow superlinearly.** The Owner-ruled hand bound (150 mm × chain ratio, Prima the calibration character) was checked per character against her own re-expression floor: Prima adopts (+8.8 mm margin); Lana/Sloane/Maren/Wrenna stop — their floors exceed their scaled bounds by 55–57 mm because the floor ratio (1.66) outgrows the chain ratio (1.195). Rule: any scaled bound ships with the calibration check as a standing gate; where the floor exceeds the bound, stop that adoption and report — never silently widen, and never gate a character on a bound she cannot pass against herself.
4. **Two-segment chord error is conserved under placement.** Measured on {upper, fore, chord} directions, the proportion error of a bent two-segment chain only redistributes: segment-exact placement reads chord 18.10° / segments 0.00°; the elbow-pole (chord-aimed) placement reads chord 0.00° / segments 18.10° (exact simulation on the gated expectation). `arms_max` is invariant at the chord angle. Before commissioning a solve to close a chord-inclusive gate, run the conservation check in the measuring instrument's own space — a solve that cannot move the max should not be ported into the core on spec.

**Evidence.** Remainders battery 2026-12-01: PT-only run (arm error unchanged, dance trajectory degraded 36.0–71.0 mm — the divergence that exposed the freeze) and FK-cure+PT run (trajectory 0.0/0.0 all cells, segments 0.0°, chord-only remainders: walk 6.9–8.6°, run 11.1–13.3°, dance 16.2–18.1°), planted controls tripped both runs, workspace gates 797/0 (+3 remainders tests over the 794 baseline); primo `~/.local/share/pax/mocap-transposition-20261130/phasec/work-rem/` (results JSONs incl. the PT-only snapshot, instruments `expect_dir_pt.py`, `run_battery_rem.py`).

**Applies to.** Every ingest/retarget lane with a mapping drop list (all source conventions), every core-vs-oracle battery, every proportion-scaled error bound, and every two-bone chain gated on segment+chord directions.

origin_lane: qompassai · content_label: sfw

**Status.** Recorded — measured on the remainders battery, 2026-12-01. Finding 1 supersedes L-144 finding 4's attribution (rule 13 cross-reference; L-144's text stands as written).

---

---

Provenance: rig-lessons ledger entry L-145 at ledger line 4083 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-146 (ledger line 4102) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-146
Ledger line: 4102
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

## L-146 — Estimator blindness on template bodies; cadence instruments fold; arm mirrors lie (Solenne × Sable scene lane, 2026-11-30)

1. **The estate pose estimator cannot see the untextured template-body rigs.** Run over the replica render, landmark visibility ≥ 0.5 held for 0.3% of frames (vs 60.6% on a textured source's front role). Replica-side per-joint px residuals via the estimator are therefore NOT RUN-able on construction-class bodies — plan FK read-back + in-scene 3D measures instead, and do not report an estimator residual you could not measure.
2. **A mean-|frame-diff| autocorrelation cadence instrument reads T/2 for sinusoidal content.** Two planted synthetic controls of known period T = 1.25 s (oscillating square; brightness pulse) both read 0.633 s — the |diff| folds any sinusoid. Calibrate the fold with a known-period control before citing any cadence from this instrument; the full-cycle claim is read × 2.
3. **Arm-mirror intuition failed twice on the same rig family.** The left arm's (z, forearm-x) response was opposite to the mirrored right-arm guess in two successive hand-tunes (0.239 m → 0.304 m from the waist target). Cure: FK grid-search inside Blender against the posed target point (found 0.112 m in one pass). Never hand-tune the second side of a two-body contact pose; search it.

**Evidence.** `~/workspace/solenne-sable-scene-20261130/RECORD.md` (cadence controls + read-back 0.0°, contact/ear measures); primo `~/.local/share/pax/solenne-sable-scene-20261130/` (analysis runs, control clips, arm_search.py).

origin_lane: ntranch · content_label: sfw (mechanism extract; the scene's worked example stays in-lane)

**Status.** Recorded 2026-11-30.

---

---

Provenance: rig-lessons ledger entry L-146 at ledger line 4102 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-147 (ledger line 4116) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-147
Ledger line: 4116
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

## L-147 — Attribution is a fit, not an elimination; nuisance inside the fit or the covariances lie (dimensional attribution lane, 2026-12-01)

1. **Nuisance parameters belong INSIDE the least-squares fit, jointly with the parameters of interest.** Fitted as a preprocessing step (align first, attribute second), the same machinery understated every covariance: clean-rig control chi² ran to 351. With the similarity nuisance (log-scale + 3 rotation axes) appended as columns of the joint design, the identical controls collapsed to chi² ≈ 14.5. Any pipeline that aligns, normalizes, or registers before it measures inherits this: the alignment consumes degrees of freedom and correlates the residuals, and a covariance computed after the fact does not know.
2. **Fixed-axis synthetic motion fabricates degeneracies real motion does not have.** Rotating every joint about one fixed axis made adjacent segment scales exactly collinear (rank loss 1 per adjacent pair, proven by bisection and by applying an SVD null vector: 0.0000 mm joint motion vs 8.67 mm for a random direction) — the fitter reported absurd cancelling deltas (±hundreds of mm) that were pure null-space. Synthetic control motion must compose at least two sinusoids about two different axes per joint, or the control certifies a degeneracy the real data never had.
3. **Zero-weight rows counted in the degrees of freedom silently shrink every standard error.** Gated-out observations (visibility < 0.5) carried weight 0 but still counted in dof; s² was diluted, SEs understated, chi² inflated ~1.55×. dof = (count of w > 0) − npar. Any weighted fit with gating has this bug until proven otherwise.
4. **Blender bone frames are not the glTF document's rest rotations conjugated.** Replicating the Phase-2 replica solver from the rig doc (B-conjugation) put every landmark 200–400 px out; the shipped blend's `matrix_local` values replicate the record exactly (0.00003 px on the by-construction landmarks). The importer's bone frames carry their own convention (Hips `matrix_local` is the B matrix itself, where the doc's Hips rest rotation is identity). Estate rule 4 in its sharpest form: read rest frames from the serving artefact (`matrix_local`), never derive them from the interchange document.
5. **A residual can be solver-caused even when a dimension-shaped knob exists.** Lana's toe residual fires a length clamp at every phase and a "required length" can be computed (0.1075 m vs the rig's 0.0807 m) — but a per-phase foot-length scan shows even the optimal length leaves 7.8–15.9 px of the 9.3–19.4 px residual, because the toe tip is over-constrained by the solver's construction (sphere about an ankle anchored by a different read; a photographic read gives a ray, not a point, so the along-ray depth is unobservable). The counterfactual battery (vary the knob, recompute exactly) is what separates a dimensional cause from a dimensional-looking symptom. Price the counterfactual before proposing the dimension.

**Evidence.** `~/workspace/mocap-transposition-test-20261130/DIMENSIONAL-ATTRIBUTION-RECORD.md`; tools + results in the phase2 toolchain (`dimfit.py`, `dimfit_results/`): controls A1/A2/B1/B2/C all PASS (forearm −10.60 ± 4.01 mm recovered vs −8 mm injected; clean max|t| 2.58; degradation trend share 0.4496 vs 0.25 bound); Prima dimensional share ≤ 16.1% with every candidate failing the joint-recompute gate (sheet empty, honestly); Lana ankle proven solver-caused by counterfactual (reach 1.00 → 0.00 px at all phases).

**Applies to.** Every attribution or rig-adjustment proposal from photographic tracks; every weighted least-squares fit with gating or pre-alignment; every synthetic control rig; every Blender-vs-glTF rest-frame question.

origin_lane: ntranch · content_label: sfw

**Status.** Recorded 2026-12-01 — measured on the validity test's own artefacts; fitter control-validated before either rig was judged.

---

---

Provenance: rig-lessons ledger entry L-147 at ledger line 4116 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-148 (ledger line 4134) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-148
Ledger line: 4134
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

## L-148 — When the retarget is exact, a reach gate compares floors, not errors (floor-aware bound lane, 2026-12-01)

1. **A reach reading can be identical to the self-re-expression floor.** With trajectory at 0.0 mm (the retarget reproduces the locked expectation to measurement precision), the hand reach reading on every one of the 14 ASF cells equalled the cell's own self-re-expression floor to within 2×10⁻⁶ mm (full-precision comparison, not rounded). The reading is not "error plus floor" — it IS the floor. Any reach gate on an exact retarget therefore discriminates only by floor arithmetic: cell floor vs bound. Before treating a reach failure as a retarget defect, compare the reading against the cell's self floor; if they agree to measurement precision, the retarget contributed nothing measurable and the gate is judging the ruler.
2. **A bound calibrated on one motion class gates other classes on their floor elevation.** The floor-aware hand bound (walk floor + Prima's 8.8 mm margin, Owner ruling 2026-12-01) passes every walk cell at exactly +8.8 by construction, passes dance for the four template characters (their dance floors sit ~35 mm BELOW their walk floors), fails dance × Prima by 2.02 mm (her dance floor is 10.8 mm above her walk floor), and fails both run cells outright (run floors 231.6 / 294.8 vs walk-calibrated bounds 150.0 / 243.2). Floors are class properties, not character constants: a single-class calibration silently becomes a class filter. Calibrate per class, or gate the reading-minus-floor — and say which one the ruler does.

**Evidence.** `~/workspace/mocap-transposition-20261130/RECORD.md`, section "W2 floor-aware bound — implementation + battery (2026-12-01)": in-run floors/bounds table, per-cell margins, the full-precision reading-vs-floor comparison, and the mechanical old-vs-new diff (non-hand check diffs 0, numeric field diffs 0) against the remainders battery. Artefacts: primo `~/.local/share/pax/mocap-transposition-20261130/phasec/work-floor/results-floor-all.json`, instrument `run_battery_floor.py` (sha256 `b2cdfb7e…`).

**Applies to.** Every reach/endpoint gate in the retarget battery and any future endpoint gate over an exact (trajectory-0.0) reproduction; every bound calibrated on a single motion class.

origin_lane: qompassai (lumen) · content_label: sfw

**Status.** Recorded 2026-12-01 — measured on the floor-aware battery run over lumen main `d0b5685`'s core; controls tripped (mis-scale 158.77 mm, joint swap 29.02 mm, Prima-bound assertion 150.007 vs 150.0 target).

---

---

Provenance: rig-lessons ledger entry L-148 at ledger line 4134 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-149 (ledger line 4149) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-149
Ledger line: 4149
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

## L-149 — A full-extension "reach" floor is the source clip's bend statistics plus the measure's chain definition, not a character property (2026-12-01)

**Finding.** Decomposing the Phase C hand self-floors exactly (counterfactual ladder over the battery's own expectation files, telescoping with zero residual) shows the floor = MEASURE-CHAIN + PROPORTION + SOURCE-BEND. The largest term on locomotion cells is SOURCE-BEND: the source arm's own extension deficit (Σ segment lengths − |clavicle→fingers chord|), character-independent to the printed digit for every character sharing a clip (walk 104.62 mm ×5 characters; run 164.14 mm ×2) — because `reach_error` charges the distance to a FULL-EXTENSION point along the source chord, every bent-elbow frame pays T − |chord| regardless of who is retargeted. Run's excess over walk (+90.4 Prima gated) is 69–121% this term: running holds the elbow at 92–103° all cycle, walk only visits those angles part-cycle (walk's per-frame error tracks its elbow at r = +0.99). The second term is the measure's own chain anatomy: source chain ends at the FINGERS, target chain starts at the clavicle NODE and ends at the WRIST — worth 91–100 mm of level on the template rigs (Shoulder→Arm offset 142.6–144.0 mm vs Prima's 47.5 mm). Only the third term (PROPORTION, segment lengths along shared directions) is the character's, and it can dominate a cell on its own (dance × Prima +56.8 mm of excess from subject 05's forearm/upper ratio 0.45 vs her 0.97).

**Excluded with probes, not argument.** Solver share = 0: the contact lock is feet-only in both the expectation generator and the core, and a planted 0.98 reach factor's exact signature (Δalong = 0.02·(A·û); 5.94 mm position-probe signal on run × Prima) is absent — the position probe |actual chain vector − (target lengths × source directions)| reads ≤ 2.2×10⁻¹³ mm on all 28 chains. Rotation-frame share = 0: per-segment direction residuals ≤ 1.7×10⁻⁶° everywhere; the probe recovers a planted +5° offset as 5.000000000000014°. The rotation-offset calibration layer dimfit named missing is a PHOTOGRAPHIC-track gap; inside a direction-transfer battery the solve is exact by construction and there is nothing to calibrate.

**Method (reusable).** When a floor looks like a subject property, decompose before calibrating: (1) replicate the recorded number from the instrument's own saved artefacts to machine precision first; (2) ladder counterfactuals that each remove exactly one definition-level choice (chain congruence, then lengths), letting the remainder identify itself; (3) build the probe for the hypothesised hidden cause and prove the probe on a planted instance of that cause in the same session. A component that is identical across subjects sharing an input is a property of the input, never of the subjects.

**Cure direction (specified in the mocap RECORD, Owner's to apply).** Measure placement, not extension: congruent shoulder-point→wrist chains and a position comparison (λ = chain-length ratio). Predicted floors drop 2.5–4.5× and the run excess shrinks to +20.7/+22.7 mm; dance becomes the largest reading (~2× walk) because its proportion mismatch is real. A bound calibrated on the old measure's walk floor inherits the clip's bend statistics — class-calibrating it calibrates to the clip, not the character.

**Applies to.** Every endpoint/reach gate in the retarget battery; any measure that compares against a synthetic full-extension or rest-pose point rather than the corresponding measured point; any per-class or per-character calibration proposed before a floor has been decomposed.

origin_lane: qompassai (lumen) · content_label: sfw

**Status.** Recorded 2026-12-01 — floor investigation under the Owner's 05:51 PT redirect; evidence primo `phasec/work-floorinv/` (decomp.json, posform.json; instruments sha256 `2aaf34a2…`, `4486ab73…`); replication ≤1.1×10⁻¹³ mm on all 14 cells; controls CTRL-LEN / CTRL-ROT / CTRL-SOLVER all TRIPPED. Refines L-148 (its reading = floor identity stands; the floor's composition is what changed). Full record: mocap-transposition-20261130/RECORD.md, "Floor investigation" section (2026-12-01).

---

Provenance: rig-lessons ledger entry L-149 at ledger line 4149 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-150 (ledger line 4165) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-150
Ledger line: 4165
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

## L-150 — A cured measure is verified two ways before its numbers are published: agreement with an independent computation of the new form, and exact identity with the old instrument on everything it does not touch (2026-12-01)

**Finding.** The hand-measure cure (L-149's direction: congruent chains + position comparison) was verified in the same session, before and during the battery re-run, by two independent clamps. (1) NEW-FORM AGREEMENT: the cured module's self floors reproduce the investigation's independent numpy computation of the position form (`floor_posform.py`, written before the cure existed) on all 28 hand chains to ≤ 1.44×10⁻⁷ mm, λ identical — the cure implements the specified form, not a nearby one. (2) UNTOUCHED-FORM IDENTITY: the cured module's feet values equal the old module's exactly (Δ = 0.0, mean and max, all cells) pre-flight, and the full-battery mechanical comparison against the previous run shows 0 non-hand diffs across all 19 shared cells (trajectory, direction, feet reach, skate, root cosine, freezes, checks). A change to one measure that silently moves another is indistinguishable from a finding; these two clamps are what make the cured table publishable.

**Applies to.** Any instrument/measure change whose output feeds a gate or a published census: redefinitions, unit or chain changes, replacement implementations. The pattern generalises the planted-control rule from gates to measures themselves — the control for a cure is the old instrument, run on the same inputs, over the measures the cure claims not to touch.

origin_lane: qompassai (lumen) · content_label: sfw

**Status.** Recorded 2026-12-01 — measure-cure lane under the Owner's 06:03 PT ruling; evidence primo `phasec/work-cured/results-cured-all.json` + `phasec/battery-cured.log`; cured measure sha256 `8a090f06…` preserved at primo `~/.local/share/pax/mocap-measurecure-20261201/transposition_measure_cured.py`. Full record: mocap-transposition-20261130/RECORD.md, "Measure cure + battery re-run" section (2026-12-01).

---

Provenance: rig-lessons ledger entry L-150 at ledger line 4165 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-151 (ledger line 4175) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-151
Ledger line: 4175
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

## L-151 — Gradient magnitude cannot measure sharpness; gradient energy can (2026-12-01)

A stated edge measure must be able to separate the cases it claims to separate. Mean |Δ| across an edge sums the total transition identically whether the transition happens in one pixel or is blurred over four — total variation is spread-invariant, so a "crispness" gate built on it passes blurred and crisp renders alike. Mean squared Δ (gradient energy) separates them by construction: the same transition spread over k pixels carries ~1/k the energy. Proven in the lumen-vector resolution-pair control (2026-12-01): native vs bilinear-upscaled renders are indistinguishable by magnitude and ≈2.7× apart by energy on the test drawing (≈5.1× on the trial character at 1080p). Applies to: any verdict-pack or gate measure over rendered frames — check the measure against a deliberately degraded control before trusting its PASS.

origin_lane: qompassai (lumen) · content_label: sfw

**Status.** Recorded 2026-12-01 — vector-medium lane (OpenToonz walk Item 2); evidence: crates/lumen-vector/tests/render.rs `resolution_pair_keeps_edges_crisp` + ITEM2-RECORD.md trial numbers.

---

Provenance: rig-lessons ledger entry L-151 at ledger line 4175 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W1 follow-on census 2026-12-01: rig-lessons ledger entry L-152 (ledger line 4183) read in full and classified an SFW transferable mechanism; recorded ledger label = sfw. NSFW-labelled post-census entries excluded under the F-4 pattern (no reclassification without an Owner ruling).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (M-5 follow-on migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-152
Ledger line: 4183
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

## L-152 — A new field on a widely-constructed struct breaks in the dependents' test targets, not the owner's tests — gate `--all-targets` across dependents before claiming the change compiles (2026-12-01)

**Finding.** Adding `exposure` to lumen-engine's `Pose` compiled and passed everywhere the engine's own suites ran; the break was in `lumen-render`'s *test* target, which constructs `Pose` literally (`crates/lumen-render/tests/render.rs`), and it surfaced only under `cargo clippy --all-targets` over the dependent set — after a full "green" test pass on the owning crate and its direct suites. A struct with literal constructors scattered across crates has as many break sites as constructors; the owner's gate cannot see them. The gate that sees them is mechanical: build/clippy with `--all-targets` over every workspace member that depends on the changed crate, run before the landing claim, not after.

**Applies to.** Any additive change to a shared struct/enum in a multi-crate tree (clip/pose/rig types especially): the acceptance run is the dependents' all-targets build, and a "tests pass" claim scoped to the owning crate is UNVERIFIED for the tree.

origin_lane: qompassai (lumen) · content_label: sfw

**Status.** Recorded 2026-12-01 — exposure-track lane (OpenToonz walk Item 1); evidence: clippy log `/tmp/item1-clippy.log` (E0063 at lumen-render/tests/render.rs:84) and the clean re-run `/tmp/item1-clippy2.log` (exit 0, zero warnings) after the one-line fixture fix. Full record: opentoonz-adaptation-20261201/ITEM1-RECORD.md.

---

Provenance: rig-lessons ledger entry L-152 at ledger line 4183 (`~/workspace/rig-lessons-20261127/LESSONS.md`, post-census follow-on to mapping M-5, 2026-12-01). origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-75 (ledger line 2427) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-75
Ledger line: 2427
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

Three medium-selection rules for staged two-figure contact scenes.
(1) A shader/plate composite can make every mechanical term of a
contact law exact (zero lock residual; a planted temporal lag
recovered at its planted value) and still fail the contact *read*,
because a pasted plate brings hard edges and a foreign background
to the contact patch. Mechanics ≠ read: contact across a plate
boundary is cured by staging inside one plate, with shaders as
secondary channels only. Shader drivers must be calibrated against
the measured folded profile, not the authored profile — folding
amplifies displacement non-linearly — and a secondary channel
placed in a region that must stay quiet breaks that quiet unless
the region is its own plate. (2) Voxelisation: check cell size
against the contact tolerance class before anything else — at the
tested grid the cell (13.2 mm) exceeded the entire interpenetration
tolerance class (≤5.46 mm), a resolvable grid was ~2.4 GB per field
per body, and identity was already unreadable at that resolution.
Contact and identity fail independently; no single cure exists.
(3) Gaussian splats: the binding constraint can be input, not
compute — a valid run needs a calibrated multi-view set (≥20 posed
views class) per subject; with zero such sets held there is no
valid training input, and a static splat representation
additionally needs a deformable variant for any cyclic scene.
Price the input-render step first in any splat proposal.

---

Provenance: rig-lessons ledger entry L-75 at ledger line 2427 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-76 (ledger line 2467) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-76
Ledger line: 2467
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

At delivery scales where the quantum is a large fraction of the
signal amplitude, author the motion profile directly in delivery
units. A pulsed profile authored as float positions at 2 px
amplitude quantised to 3 distinct integer positions, one folded
step measured exactly 0.0, and the pulse — the profile's central
signature — did not exist in the delivered pixels although it
existed in the authoring parameters. Cure: author cycle positions
directly as an integer-pixel table (measured example: table
[0,1,3,2,1] px, steps [1,2,1,1,1], peak step in the 20–40% step
matching the target attack within one-frame quantisation), and
derive every secondary channel from that table. Verified after the
cure: folded peak 1.40× against a 1.43× target, cycle period in
band, contact drift 0 px. Corollaries: (1) attack-placement
resolution at 5 frames/cycle is ±20% of cycle — a module at that
register cannot claim finer; (2) a target lag that is an exact
whole number of frames at the delivery rate is the one number the
medium hits with zero error; (3) a head-motion instrument band
counts face-state pixel swaps as head motion — at this scale,
"head quiet, face loud" requires the head position locked outright,
not a reduced sway factor, if the band number is to be claimed.
General form: the folded/delivered measure is the only witness;
authoring parameters are not evidence of delivered motion.

---

Provenance: rig-lessons ledger entry L-76 at ledger line 2467 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-74-post2 (ledger line 2531) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-74-post2
Ledger line: 2531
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

Duplicating an armature + skinned mesh in Blender leaves the
duplicate mesh's Armature modifier pointing at the ORIGINAL
armature object: the second body deforms by the first skeleton's
pose, and posing its own armature moves its evaluated vertices by
0.000 mm (measured; a +30° spine pose on the duplicate).
Retargeting the modifier to the duplicate armature restores
deformation (356.6 mm max displacement under the same pose).
Compounding mechanism: binders that resolve armatures by
first-match or by name pose the first armature with both actors'
channels when two rigs carry identical object and bone names
(measured 54/54 identical). Vertex groups are NOT implicated: they
travel per-mesh and deform correctly once the modifier target is
right. Proven route for multi-actor binds: independent GLB imports
per actor + per-actor explicit armature references in the binder
(partner channels under a namespaced prefix); the
duplicate-in-scene route is retired, not fixed.

---

Provenance: rig-lessons ledger entry L-74-post2 at ledger line 2531 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-78 (ledger line 2541) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-78
Ledger line: 2541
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

Held-cel / image-chain grammar, measured properties. (1) Timing
lives wholly in the per-cel exposure table, so a scene can be
authored to a target tempo class exactly (measured cycle 0.45 s in
a 0.33–0.57 s band; hold fraction 5.6%). (2) A pulsed profile
survives only as N samples for an N-cel chain: an authored plate-
step profile of 0.60×→1.50× realised 0.79×→1.19× under a full-frame
instrument, and the measured attack landed on the wrap step because
face-variant swaps out-diff the driver steps — report the authored
table beside the realised profile in any verdict pack. (3) Contact
lock is this grammar's outright win: rotation about a pivot pinned
at the contact point is exact by construction (zero drift, any loop
length; verified by a planted +8 px broken-contact control, ROI
diff 38.53 vs a 0.0 floor). (4) Lag is the symmetric loss: it is
expressible only in whole cels (~75 ms quantum at these exposures),
so a ~167 ms trailing class is not representable — 1 cel
undershoots, 2 cels re-reads as a beat. (5) Register frames invert
hold economics entirely (hold fraction 1.00 in the measured
register module); that inversion is the grammar working as
designed — a pack must state it, not average it away. (6)
Script-painted face overlays (lid bands, sclera fields, blush) fail
as expression art at judging size even when mechanism and phasing
are correct; conversely, the grammar's longest-hold slot is exactly
where a swapped-in expression-variant face belongs, and the swap
costs the grammar nothing.

---

Provenance: rig-lessons ledger entry L-78 at ledger line 2541 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-79 (ledger line 2574) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-79
Ledger line: 2574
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

Plate-loop closure and plate construction, three rules. (1) A
frozen plate clip whose drive carries phrase nesting (amplitude
modulation at a multiple of the action cycle) closes exactly only
when the loop length is a whole multiple of BOTH periods: at a
0.45 s cycle / 1.125 s phrase, a 2.7 s loop measured a max channel
seam delta of 0.409 px (worst on the lagged channel); re-authoring
at 2.25 s (5 cycles = 2 phrases) measured exactly 0.0 on every
channel. Rule: loop = LCM(cycle, phrase) before freezing, not
after. (2) Plates cut as figure∩rectangle seam visibly wherever the
rectangle boundary crosses the figure, even feathered 7 px —
motion-coupled binning wants silhouette-hugging cuts. (3) A face
variant made by painting a flat skin-tone rectangle over the eye
band and drawing new eyes on it reads at judging size as a censor
bar, not an expression — face variants need drawn plates, not
patched plates (the swap mechanism itself probe-verified clean:
face-region |Δ| 25.0/18.4; faces mutually distinct 57.6).

---

Provenance: rig-lessons ledger entry L-79 at ledger line 2574 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry U-07 (ledger line 2807) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): U-07
Ledger line: 2807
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

Fluid-simulation / procedural-scene trial lessons (two engines
compared). (1) Guarded optional-parameter sets are a silent-failure
class in node APIs: a parameter accessed through the wrong handle
type returns None, a guarded set silently no-ops, and the trial
simulated against a 1.0 m collider instead of the specified 0.34 m,
producing plausible counts and hashes while the flow was blocked by
the invisible collider. Only a contact metric against a known-bad
control plus first-hand stills exposed it. Rule: after building any
procedural scene, assert the resulting geometry bounding boxes
against spec — never trust parameter values. (2) Bake path is
manifest data: one cache mode does not persist bake output (files
appear only when frames are stepped) while another persists
everything, and the two paths yield geometrically different,
individually self-consistent surfaces for the same shot. Cache
type, seed, solver identity/version, and the full parameter set
belong in every shot manifest. (3) Geometry freeze ≠ file freeze,
on both engines: rebakes reproduce surface geometry identically
(ordered and sorted per-frame hashes equal) while cache file bytes
differ — artefact-level freeze (ship the cache files bit-frozen; a
rebake is a new artefact) is the strongest honest determinism rule.
(4) A contact metric needs a known-bad control: surface vertices
within a fixed radius of the animated obstacle's centre, run on a
known-bad cache (reads 0), is a cheap mechanical aiming/deflection
gate for any future fluid shot. (5) A limited licence tier may
refuse a interchange export (Alembic) — the fallback path is
geometry sequences, and the receiving importer may keep the source
axis convention verbatim: the frame conversion is a manual vertex
swap verified by a centroid assert.

---

Provenance: rig-lessons ledger entry U-07 at ledger line 2807 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-153 (ledger line 4193) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-153
Ledger line: 4193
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

Two canon-fill rules. (1) Where a character's own admitted artefact
carries a material value, the MEASURED read from that artefact is
the fill, and a cast-wide derived relation (a value computed from
another slot by a relation + scale chain) is recorded as the unused
alternative; the relation serves only subjects whose artefacts
don't carry the value. In the measured case the derived and read
values diverged on every channel (derived lighter/less saturated
than the artefact's own materials) — a derived relation is a
starting point, not a substitute for the subject's own materials.
(2) A census gap is a fact about the surface actually read: a
channel was reported missing for a subject because the census read
a merged base panel surface, while the subject's own spec declared
the channel. When surfaces disagree, name the surface (path + hash)
in the verdict, or the gap gets charged to the subject. General
form: pin every census claim to the artefact actually read,
especially when a "richest surface" substitution swaps one artefact
for another.

---

Provenance: rig-lessons ledger entry L-153 at ledger line 4193 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-154 (ledger line 4203) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-154
Ledger line: 4203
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

Derive missing face-panel keys from the panel's own algebra,
measured on the artefact of record; never transport fields across
authoring lineages. Measured basis: both the field-authored base
panel and the template panels are exact low-rank field algebras,
and missing keys are recoverable as sparse relations over a
subject's OWN stored deltas with coefficients measured on the base
artefact (viseme ladders are exact per-carrier gains — e.g. 0.62 /
0.75 / 0.80 by carrier, not a blanket figure carried in a spec;
one paired key = 1.22 × its sibling; a gaze key = a uniform slide
of a vert set at 1.375 × its reference travel; two pupil keys are
exact planar linear maps about the pupil centre, residual max
0.000 mm; two expression keys have exact 3-atom sparse recipes,
rms 0.0000 mm). Verify the algebra on the target panel's existing
keys before use (half/exact-restriction/negation relations all
verified at rms ≤ 0.0001 mm). The two transport methods FAIL on
measurement: world-space surface transfer of base deltas onto a
target mesh reconstructs its existing keys at error RMS ≈ their
travel, and region-normalised field-shape resampling is no better —
panels from a different authoring lineage are not transported
fields. Full-panel least-squares "recipes" are non-unique garbage
(cancellation weights ±500) because the space is low-rank; only
sparse structured relations are meaningful. Two baked composite
expression keys have NO exact panel-algebra realisation (sparse
matching and recorded decompositions both miss); the honest
construction is the recorded decomposition's atom set with
coefficients re-derived by least squares on the artefact, with the
achieved fidelity (rms 0.36 / 0.45 mm in the measured cases) named
in the record.

---

Provenance: rig-lessons ledger entry L-154 at ledger line 4203 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-155 (ledger line 4213) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-155
Ledger line: 4213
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

Three rig-measurement traps. (1) Measure shape keys against the
Basis key block, never raw mesh positions: a measured pin's raw
vertex positions diverged from its Basis shape-key data on 26,576
verts (max 38.1 mm), so deltas computed against raw positions
report a phantom whole-body 38 mm offset on EVERY key — the rig is
fine (it evaluates from the Basis key); the instrument was wrong.
(2) Land GLB-native rigs by binary append, not re-export: a Blender
GLB re-export of a GLB-native rig splits seam verts (measured
13,915 → 14,541 rows) and breaks pin vertex indexing; the cure is
direct binary append of the new morph accessors to the pin GLB —
every pre-existing byte preserved, identity by construction (vertex
order first proven identical per-index, ≤ 4.4e-7 m). (3) GLB parsing
for gates: exporters split meshes into per-material primitives
(aggregate ALL primitives or the census silently reads a fraction
of the body), sparse accessors use uint8 indices too, and
position-keyed comparisons need canonicalised keys (float −0.0 vs
+0.0 differ as bytes; NaN-position verts — one measured rig carries
551, all faceless orphans — are dropped by exporters and must be
excluded NaN-aware, not chased as mismatches).

---

Provenance: rig-lessons ledger entry L-155 at ledger line 4213 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-156 (ledger line 4223) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-156
Ledger line: 4223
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

Hand adjustments to hash-bound fitting inputs belong in the record
as commands. Where fitting inputs are plain documents and hand
fitting lives in a GUI outside the record, provenance forks
silently. The cure wraps the UNCHANGED documents in an envelope
whose adjustment log is a command stack (named data commands,
captured prior state, per-step result hashes). Two traps, both
measured by planted controls: (1) a prior-state payload carrying
only the replaced VALUE cannot restore a document byte-for-byte —
vectors are ordered, so undo must capture the vector INDEX
alongside the value, or an honest record's hash chain diverges
after an undo even though every value is right; (2) a single
top-level self-hash does not convict a rewritten log — editing an
entry and re-sealing the top hash passes a naive verify; what
convicts it is replaying the chain from the genesis state
(reconstructed by inverting the log) and recomputing every step
hash. Equivalence rule: provenance lives in the envelope, never in
the consumed documents — a hand adjustment that lands exactly on
the code value exports documents byte-identical to the code path's
own files (gate-proven).

---

Provenance: rig-lessons ledger entry L-156 at ledger line 4223 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-157 (ledger line 4233) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-157
Ledger line: 4233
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

Two silent weight-transfer failure modes. (1) Blender's Data
Transfer operator reports success while writing NOTHING when the
target mesh lacks pre-created vertex groups (measured 0/10,243
verts weighted; pre-creating the 54 groups first gave
10,243/10,243). Any transfer script must create the groups
explicitly and verify coverage by count, never by the operator's
return. (2) Nearest-surface correspondence is only valid where the
two bodies' rest poses coincide: where the source's rest hands lie
against its thighs, a target's hand/forearm verts mapped onto the
source's thigh surface and took leg/hip weights (hand+finger mass
exactly 0.0 on the target while coverage read "0 zero-weight
verts" — full but wrong). The tell is per-joint weight-mass
comparison against the source (measured hand mass 349.7 source vs
0.0 target). The cure is region-scoped deterministic
segment-proximity weights (inverse-square over the fitted chain,
capsule region, smooth blend band at the boundary), plus
re-transfer of any garment that inherited the broken region.
Applies to every weight-transfer pass and any coverage gate that
counts weighted verts without comparing per-joint mass.

---

Provenance: rig-lessons ledger entry L-157 at ledger line 4233 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-158 (ledger line 4243) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-158
Ledger line: 4243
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

A backing plate cloned from a body's own surface faces can project
as a mask over the wrong body region in pack cameras: judge
constructions in the render, not the data. Twice in one tranche, a
fringe backing plate cloned from the body's own surface faces (two
different height bands) rendered as a solid dark mask over the
lower face in the pack cameras while every data-level probe (vertex
ranges, evaluated depsgraph positions, face centres, normals) read
correct. The construction was rejected on render evidence both
times; the shipped cure thickens the existing fringe chunks instead
(deterministic per-chunk scaling about its own centroid). Rule:
when a construction's data reads right and its render reads wrong,
the render is the verdict — bisect by solo renders per object, and
do not ship a construction whose projection you cannot account for.
Applies to any gap-filler / backing-shell construction judged
through a render pack, and any lane tempted to certify geometry
from data probes alone.

---

Provenance: rig-lessons ledger entry L-158 at ledger line 4243 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-159 (ledger line 4253) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-159
Ledger line: 4253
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

Two findings. (1) A parametric build carries its rig by
construction: where a parametric builder authors skeleton, weights
and the morph panel from the spec in one pass, transfer-class
failure modes (empty-group writes, rest-pose correspondence errors)
cannot occur — there is no transfer. The fit-lane gates still earn
their keep as the verification surface: export census against a
blend-side expectation, a rotation-from-rest battery, planted
controls (50 zeroed verts detected 50/50; a planted bone rename
caught by census symmetric difference), and transfer tells run as
census checks (0 zero-weight verts on every mesh; hand/finger mass
present on all hand groups). A twin-run of one build reproduced its
GLB byte-identical. (2) Deriving a missing scale dial: a dial is
recoverable only where a convention validated on the recorded
population supplies it (in the measured case a height-ratio
convention reproduced all eight recorded values to 4 dp) or an
identity measurement against the shared frame supplies it
(measured ratio exactly 1.0000 on every row, corroborated by a
pilot build reading the spec at face value). A dial recorded
nowhere and not fixed by convention is unrecoverable, not
estimable. Never edit the admitted spec to carry the derived value
— the derivation lives in the lane record.

---

Provenance: rig-lessons ledger entry L-159 at ledger line 4253 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-159-post2 (ledger line 4263) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-159-post2
Ledger line: 4263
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

A spec of record is not a mesh artefact: census the artefact class
the lane consumes before dispatch. A rig-fit batch was dispatched
on the assumption that each subject's "pin" named a fittable
artefact, as the principals' pins do. Firsthand census proved the
subjects held spec records, keeper portraits, and spec-JSON pins —
and no mesh at all: an exhaustive filename search found zero
.blend/.glb for any of them, and the earlier parametric build
coverage extended only to a different subject set. The chain
therefore starts one step earlier (parametric build from the
foundry spec, then pin admission of the built artefact, then the
fit-method steps). A census that proves specs exist says nothing
about meshes; before any fit/transfer/battery lane is dispatched,
census the exact artefact class it consumes (mesh, skin, panel) per
subject and name the producing step for any class that is absent.

---

Provenance: rig-lessons ledger entry L-159-post2 at ledger line 4263 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-160 (ledger line 4273) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-160
Ledger line: 4273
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

The glTF exporter hides unskinned vertices behind a `neutral_bone`:
a GLB zero-weight count alone never carries the export-census
verdict. Planting 50 zero-weight vertices in a produced blend and
exporting showed the mechanism: Blender's glTF exporter binds
unskinned vertices to an added joint named `neutral_bone` (skin
grows 162 → 163 joints) with real weight, so a GLB-side WEIGHTS_0
sum reads 0 zero-weight vertices on an artefact that is
planted-bad. The census trips on the pair of signals — blend-side
zero count (50/50 detected) and GLB joint-count mismatch vs the
blend (163 ≠ 162) — never on the GLB weight sums alone. (The
produced artefact itself reads clean on every signal: 0 zero-weight
both sides, 162 = 162 joints, target counts equal.)

---

Provenance: rig-lessons ledger entry L-160 at ledger line 4273 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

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

---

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

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-164 (ledger line 4313) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-164
Ledger line: 4313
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

A hand-contact FK search that plateaus across placements is a
staging-geometry floor: change the staging, not the search. In a
two-figure contact tranche, one figure's waist contact was searched
three times. From a kneeling placement the best hand distance
floored at ~0.353 m (right) / 0.352 m (left) — both hands, two
placements, same plateau: the kneeling figure's shoulder sits
~0.7 m above a floor-level waist and the arm chain is ~0.55 m, so
no arm angles close the gap. The cure was staging: the searching
figure re-staged side-lying parallel to the reclining figure, and
the same search then reached 0.0484 m with the free top arm. Two
corollaries: (1) search BOTH hands and record both — a first search
covering only the far-side hand read as an arm problem for a full
cycle; (2) the numerically best hand (0.0021 m) was rejected on
anatomy: that arm is underneath the side-lying body and the FK
solve spears it through the figure's own torso — an FK distance is
a candidate, not a contact; the free arm's 0.0484 m is the honest
contact.

---

Provenance: rig-lessons ledger entry L-164 at ledger line 4313 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-165 (ledger line 4323) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-165
Ledger line: 4323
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

A placement-switch frame constant living in two places half-applies
silently. A staged scene switched segment placements at a clip
frame; moving the switch meant editing the threshold inside the
placement function — but the rotation-keyframe sampler carried its
own hardcoded copy of the same frame number, so after the edit the
armatures' locations stepped to the new placement while their
rotations stayed on the old one. Nothing errored: the downstream
search ran and returned a self-consistent result against a target
derived from the half-applied staging. The tell was the target
itself: its height coordinate was impossible for the placement it
claimed (a reclining figure's waist target at standing height).
Cure: single definition for the constant; after the fix the target
re-derived identical to the pre-change search's target — the
cross-check that proved the staging was whole again. Rule: any
switch/threshold constant that more than one code path samples gets
ONE definition, and after any staging change the derived measures
(targets, contact points) are re-derived and checked against the
scene's own geometry before results are believed.

---

Provenance: rig-lessons ledger entry L-165 at ledger line 4323 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-166 (ledger line 4333) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-166
Ledger line: 4333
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

Spine atlas `bounds` can be stored in logical (unrotated)
orientation: test the swapped reading for impossibility before
debugging UVs. Rendering a Spine 4.2 extraction fragmented for
hours under the textbook assumption that a rotated region's packed
size is `(bounds.h, bounds.w)`. The decisive check is arithmetic,
not visual: for two measured regions the swapped reading makes the
trimmed size exceed the original size in `offsets` (263 > 243;
245 > 140) — impossible — while the unswapped reading (bounds are
the logical, unrotated size; the page footprint is what swaps) is
consistent for every region. When a Spine render fragments, run
that inequality over all rotated regions first; it selects the
atlas convention mechanically.

---

Provenance: rig-lessons ledger entry L-166 at ledger line 4333 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-167 (ledger line 4343) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-167
Ledger line: 4343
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

PIL affine warps: `solve(D, S)` returns the transpose of the
dst→src map, and a translation-only probe cannot catch it.
Per-triangle texture warping with `Image.transform(..., AFFINE,
...)`: with D the destination point-rows and S the source
point-rows, the coefficient matrix PIL needs is `solve(D, S).T`,
not `solve(D, S)`. The untransposed form still passes a
pure-translation unit probe (the matrix is symmetric there) and
then samples empty space for every rotated/sheared triangle — the
failure reads as "most attachments missing" while geometry, draw
order, and UVs all verify. Probe any affine-warp helper with a
rotated triangle, never only a translation.

---

Provenance: rig-lessons ledger entry L-167 at ledger line 4343 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-168 (ledger line 4353) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-168
Ledger line: 4353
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

Flicker-safety (OE-1b) cycle counting belongs on luminance, with
amplitude + period discrimination; counting cycles in performed
face weights counts blinks as strobes. A draft instrument that
counted polarity cycles in performed FaceWeights (no amplitude
floor, no period band) FAILed a healthy scene: authored blinks are
full-amplitude eyelid swings, so any living performance "strobes"
under that instrument. The instrument of record counts extrema
cycles in **luminance** series, only when the swing reaches 8/255
**and** the half-cycle completes within 20 frames; slower/smaller
swings are reported raw, never counted. Under it the same scene
passes with the blinks visible in the raw column — reported life,
not counted hazard. When two instruments disagree, find the one the
gate's own record used before believing either.

---

Provenance: rig-lessons ledger entry L-168 at ledger line 4353 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-169 (ledger line 4363) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-169
Ledger line: 4363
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

Measure transition duration as last-exit → first-arrival span;
10–90% crossings are corrupted by plateau events and in-ramp
overshoot. The first form of a transition gate (10%/90% crossing
width between beat plateaus) failed correct clips twice over: an
event sitting on the settle plateau (a blink) crosses the *next*
segment's levels and reports a 0.3f "transition", and an emphasis
overshoot inside a 32f ramp pulls the 90% crossing early (19.95f
reported). The robust measure is span: the last exit from the start
plateau (1%-of-delta tolerance) to the first arrival at the end
plateau. Under it, authored ramps measure 31.4/15.7/23.6f against
their 32/16/24f authoring, and a 12f baseline still fails every
band — the control separation survives the instrument fix. Applies
to any gate that measures performed transition durations from
sampled channels.

---

Provenance: rig-lessons ledger entry L-169 at ledger line 4363 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-171 (ledger line 4383) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-171
Ledger line: 4383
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

Freeze hashes are toolchain-build-bound: verify admitted clips by
canonical recomputation, never by re-freeze. Re-freezing a source
clip with a later build of the freeze tool is deterministic
(identical output twice) but does NOT reproduce the admitted freeze
hash — the later build renormalises values before hashing. A frozen
document is self-consistent: the sha256 of its canonical output
(trailing newline stripped) equals its own freeze block exactly,
for both the older library and new clips. Admission verification
therefore recomputes the canonical hash of the frozen document; a
re-freeze comparison manufactures a false STALE verdict against
good clips. Applies to every motion-clip admission/verification
surface and any gate that compares freeze hashes across tool
builds.

---

Provenance: rig-lessons ledger entry L-171 at ledger line 4383 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-172 (ledger line 4393) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-172
Ledger line: 4393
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

FaceKit-class rigs distribute the morph panel: drive every carrier
mesh, and census the carriers. On the measured rigs, the body mesh
carries ZERO `Fac_` keys — the panel lives on a face plate plus
~16 face-kit part meshes (iris, pupil, sclera, lash, highlight,
mouth line, oral cavity, teeth, tongue, brows). A binder that
drives morphs on the body mesh alone silently drives nothing: gates
that only check keyframing pass while the blink never happens. The
catching check is a judged-size blink-floor face frame. Binder law:
a parameter is a face state — apply it to every mesh whose
key_blocks carry the morph, and print the carrier census in the
bind report so a zero-carrier drive is impossible to miss. Applies
to all clip binding/playback tooling that drives `Fac_` morphs on
distributed-panel rigs, and any future binder or runtime evaluator.

---

Provenance: rig-lessons ledger entry L-172 at ledger line 4393 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-173 (ledger line 4403) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-173
Ledger line: 4403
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

Two render-evidence traps. (a) Blender writes a `tEXt` Date chunk
into every PNG, so two pixel-identical renders can differ in file
bytes (and md5) whenever they cross a one-second boundary —
twin-render determinism must compare decoded pixels, never file
bytes. (b) A texture path stored as a bare relative path (no `//`
prefix) resolves against the render process's working directory,
NOT the blend's directory: a measured rig rendered uniform magenta
(missing-texture colour) until the binder ran with the asset's root
as cwd, whereupon skin/iris rendered correctly with no artefact
change. When a rig renders magenta, check path resolution
(`bpy.path.abspath()`) and `image.has_data` before suspecting
materials or textures — in the measured case both texture files
were valid all along.

---

Provenance: rig-lessons ledger entry L-173 at ledger line 4403 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.

---

---
origin_lane: restricted
content_label: sfw
evidence: W11 reclassification dossier 2026-12-01: rig-lessons ledger entry L-174 (ledger line 4413) — gate recommendation EXTRACTABLE; extract and inseparability note of record in W11-RECLASS-DOSSIERS.md. Owner ruling by tap 2026-12-02 06:38 PT approved the 27 uncontested dossiers for reclassification and bloch migration (L-170 held separately by the same ruling; L-161 NOT EXTRACTABLE and L-77 not-a-candidate are outside the set). Drift check 2026-12-02: entry heading verified at the W11-recorded ledger line and every dossier-quoted measurement verified present in the current ledger entry — no content drift.
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
Rig-lessons ledger — post-census entry (W11 reclassification migration)
Ledger: ~/workspace/rig-lessons-20261127/LESSONS.md
Entry id (by ledger position): L-174
Ledger line: 4413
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

Panel-key zone bleed is measured by displaced-vert count per morph;
travel gates alone do not catch it. A morph-travel probe (apply each
binder morph at 1.0 on its carriers, census evaluated displacement)
separates healthy panels from zone-bleeding ones where
panelbar/travel gates cannot: zone-tight panels displace
tens-to-hundreds of verts per morph (measured healthy examples:
27 verts for a mouth-open key, 36 for a brow key), while one
admitted panel displaces 3,127 verts for its mouth-open key and
10,827 for its eye-close key — and at judged size its mouth peak
visibly bunches the chin and wrinkles the neck. The clips that drive
such a panel still perform (parameters move geometry, gates pass),
but the deformation shape is a rig defect of record, named per
subject, never silently worked around by shrinking clip amplitudes.
Report displaced-vert count + max/mean travel per morph beside any
panel admission.

---

Provenance: rig-lessons ledger entry L-174 at ledger line 4413 (`~/workspace/rig-lessons-20261127/LESSONS.md`), extract per W11 reclassification dossier 2026-12-01 (`~/workspace/proving-ground-harvest-20261201/W11-RECLASS-DOSSIERS.md`); reclassified nsfw -> sfw by Owner ruling (tap) 2026-12-02 06:38 PT. origin_lane=ntranch/moondeep-rig-programme; content_label=sfw.
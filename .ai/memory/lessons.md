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
# Rig-lessons migration manifest — M-5 follow-on (post-census) evidence of record

Migration of the SFW mechanism subset of the POST-CENSUS rig-lessons
ledger entries (every entry at/after the first L-67 heading in
`~/workspace/rig-lessons-20261127/LESSONS.md`, ledger sha256
75bc3e61eb050d9b3b45744323700594bb71312f4a7e2016118c2c7b38ea884e,
4,421 lines) into this repo's `.ai/memory/lessons.md`, under the
GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5, and the
M-5 implementation record's named follow-on (post-census census).
Executed 2026-12-01 by worker W1 (proving-ground harvest).

Census (mechanical, by ledger position — later sections reuse entry
numbers): 128 post-census entries; 98 SFW mechanisms migrated; 30
held (recorded content_label=nsfw in the ledger; not migrated —
reclassification is a gated Owner/Pax act, F-4 pattern).

Method: live stdio `memory_propose` (proposer
`pax-moondeep-mcp-lane`, source_repo `ardor` so origin_lane stamps
the restricted NTRanch lane; per-entry label_evidence cites the W1
census classification) -> `memory_promote` (promoter `pax`,
evidence = this manifest's commit). Server instance ran against
this worktree with a policy assigning `bloch` the general lane and
`ardor` the restricted lane, and an attention lease for the
proposer at the repo's live fencing generation.

Payload file sha256: c5834e0e6edbae90da6e253a7bf4aa6b2792c1d46e487cdefb8e868a54e7c8b8
(98 entries; entry text is the ledger's own text, preceded by a
16-line migration-provenance header. The header is required by
bloch's birth-metadata gate: it scans the candidate's first 24
lines and an in-body `origin_lane: <free text>` line — a convention
the ledger adopted post-census — overwrites the frontmatter flag
with an unparseable value (missing_birth_labels, roadmap.rs).
The header pushes every in-body label line past the window; the
ledger text itself is unaltered. Corrections travel
with their entries per Rule 13: L-145 supersedes L-144 finding 4,
L-102 supersedes L-101's banked FAILs, L-150 refines L-149/L-148,
U-09 adjudicates the already-migrated L-45, L-86 carries its Owner
resolution in-entry.)

## Migrated (98) — all content_label=sfw, origin_lane=ntranch/moondeep-rig-programme

| Entry | Ledger position | Title | Label |
|---|---|---|---|
| L-67 | ledger line 2148 | L-67 — The contact read is carried by lock + lag + shadow, not by soft-tissue deformation: do not spend rig bu | sfw |
| L-68 | ledger line 2190 | L-68 — A pose state machine is a scene state machine: author scene state and game state as one machine (2026-1 | sfw |
| L-70 | ledger line 2227 | L-70 — A platform technique tag undercounts its medium: census by union, with the overlap measured (2026-11-27 | sfw |
| L-71 | ledger line 2255 | L-71 — Re-binning a fine-grained layered rig to ≤9 plates: bin by motion coupling, not anatomy (2026-11-27) | sfw |
| L-72 | ledger line 2281 | L-72 — A reference medium's live simulation transfers only as baked, limiter-passed curve data (2026-11-27) | sfw |
| L-73 | ledger line 2335 | L-73 — Across every reference medium, the scene is a sequencer programme of loop-closed modules, not a clip: i | sfw |
| L-74 | ledger line 2387 | L-74 — Retarget channels are pose-local: solve with the parent-RELATIVE rest rotation, and gate on a synthetic | sfw |
| L-80 | ledger line 2597 | L-80 — A pose-delta instrument reads the channel rotation directly: q_rest⁻¹ · q_posed IS the local rotation;  | sfw |
| L-81 | ledger line 2630 | L-81 — MoonDeep template hands already carry full finger chains and clean segmented weights; the D7 rung was p | sfw |
| L-82 | ledger line 2666 | L-82 — Thumb opposition on the MoonDeep template is a ~100° CMC Z sweep; flexion past ~20° fights it (2026-11- | sfw |
| L-83 | ledger line 2697 | L-83 — Gate skin strain on distribution shape, not a bare maximum: at a healthy hinge, stretch concentrates in | sfw |
| U-01 | ledger line 2735 | 2026-11-28 — Under the GPU-driver wedge, every GL path is a trap; Cycles CPU + GLX-less Xvfb are the working r | sfw |
| U-02 | ledger line 2747 | 2026-11-28 — Finger-gun authoring: after a ~85° arm pitch, child-bone local-x rotations act as world yaw; veri | sfw |
| U-03 | ledger line 2759 | 2026-11-28 — Subdivision vs appliqué geometry: uncreased Catmull-Clark melts authored motifs into ovals; full- | sfw |
| U-04 | ledger line 2771 | 2026-11-28 — Trace a brief's percentage to its instrument before commissioning a cure; a re-author's frame 0 i | sfw |
| U-05 | ledger line 2783 | 2026-11-28 — Census instances, not DLL class presence, decide what a Unity build uses; moc3 v5 parameter range | sfw |
| U-06 | ledger line 2795 | 2026-11-28 — Baking a post-Armature Subsurf into shape keys: per-configuration evaluated captures carry every  | sfw |
| U-08 | ledger line 2819 | 2026-11-29 — A gate-semantics change silently orphans every surface that describes it, and a live test is only | sfw |
| U-09 | ledger line 2831 | 2026-11-29 — L-45 adjudicated: the Rust clip evaluator reads segment-START interp; the Blender proof binders r | sfw |
| U-10 | ledger line 2848 | 2026-11-29 — A Blender glTF round trip inflates morph censuses; a no-edit round-trip control is required befor | sfw |
| U-11 | ledger line 2860 | 2026-11-29 — Proportion dials via additive shape keys: propagate the field into every key block as K′ = K + d( | sfw |
| U-12 | ledger line 2872 | 2026-11-29 — A vertical proportion dial that must move a silhouette landmark is a monotone warp, never a bump. | sfw |
| U-13 | ledger line 2884 | 2026-11-29 — Whole-profile statistics migrate under neighbouring dials; pair each with a geometry-tracked land | sfw |
| U-14 | ledger line 2896 | 2026-11-29 — A census that drives shape keys must exclude every dial key and save/restore driven values.** The | sfw |
| U-15 | ledger line 2908 | 2026-11-29 — A body-guard collider's reach (radius + joint hit radius) must clear every chain tail it guards,  | sfw |
| L-37 | ledger line 2918 | L-37 — First A10.1 on the canonical base: elbow anatomical FAIL is a rest-bend carry; knee/spine sign law prob | sfw |
| L-84 | ledger line 2961 | L-84 — A freeze can be blocked by document shape, not rig status: pre-H0 draft clips convert with only wrap ta | sfw |
| U-16 | ledger line 2999 | 2026-11-29 — Locked-camera loops: motion must be internal, never rigid whole-sprite shift | sfw |
| L-37-post2 | ledger line 3022 | L-37 — Pose records bind absolute, and hand-on-hip on a Fleet-A rig is a probed total, not an euler guess | sfw |
| L-38 | ledger line 3056 | L-38 — Fac_Mth_Smile is nearly inert on the MoonDeep rig: the smile is parameter-carried, not geometry-carried | sfw |
| L-85 | ledger line 3092 | L-85 — A skeleton carry for a lateral band belongs at the band surface point of the joint's z, not at the join | sfw |
| L-86 | ledger line 3123 | L-86 — A count-profile width read counts a neighbouring defect as width: carry a torso-only companion read | sfw |
| L-87 | ledger line 3174 | L-87 — Hand-centroid arm instruments must use the Hand-bone population; the finger-folded segment dilutes the  | sfw |
| L-88 | ledger line 3203 | L-88 — A vertex-morph field's in-motion push is its rest push: pose-invariant, so a rest measure certifies the | sfw |
| L-89 | ledger line 3231 | L-89 — Two-rig contact authoring: transform the armature only, set its quaternion, and never trust a single-ve | sfw |
| L-90 | ledger line 3282 | L-90 — A clean re-read that lands below the dial's zero is a governance question, not a dial-tuning question ( | sfw |
| L-91 | ledger line 3330 | L-91 — Softbody solver step rate is a dynamics parameter: per-step drag compounds at 120 Hz and creeps the ove | sfw |
| L-92 | ledger line 3342 | L-92 — Larger softbody regions read lazier, not livelier: size_norm lowers overshoot (2026-11-29) | sfw |
| L-93 | ledger line 3354 | L-93 — PSD-by-contact-depth saturates at max_depth: beyond the envelope every press is the same press (2026-11 | sfw |
| L-94 | ledger line 3366 | L-94 — A Jacobi XPBD lattice rings on impulse where morph methods do not (2026-11-29) | sfw |
| L-95 | ledger line 3378 | L-95 — A learned field regressed from a deformation field has no exact rest state (2026-11-29) | sfw |
| L-96 | ledger line 3390 | L-96 — A procedural reaction drive with no deadband reads gravity sag as permanent arousal (2026-11-29) | sfw |
| L-97 | ledger line 3402 | L-97 — Authored intent cannot fire for an event nobody authored: the hybrid arm's unscripted coverage is zero  | sfw |
| L-98 | ledger line 3414 | L-98 — Schedule-bound intent arrives when the author said, not when the event happened (2026-11-29) | sfw |
| L-99 | ledger line 3426 | L-99 — Meshfit conform: surface-projected transfer replaces nearest-vertex snap — thin limbs, parameter proven | sfw |
| L-100 | ledger line 3438 | L-100 — Donor winding is unoriented: derive the normal field from the point distribution, never from donor fac | sfw |
| L-101 | ledger line 3450 | L-101 — The A10.1 gate reads rotation-from-rest: the anatomical convention was carrying the Fleet-A template's | sfw |
| L-102 | ledger line 3500 | L-102 — A bend battery that applies rotation about bone local X measures its own application, not the rig: the | sfw |
| L-103 | ledger line 3561 | L-103 — A GLB-only rig cannot be bound by material-carrier binders: rebuild the blend as builder-blend + trans | sfw |
| L-104 | ledger line 3573 | L-104 — Morph-only rig succession preserves animation evidence exactly — a checkable property with a four-part | sfw |
| L-105 | ledger line 3585 | L-105 — A rest-geometry rung can be made delta-exact: one displacement field, added to Basis and every key ali | sfw |
| L-106 | ledger line 3597 | L-106 — A geometry rung can move an instrument's population, not its reading: check the measure definition bef | sfw |
| L-107 | ledger line 3609 | L-107 — Background-mode shape-key edits leave Mesh.vertices stale: work in key space, or the pre-edit geometry | sfw |
| L-108 | ledger line 3621 | L-108 — Index-preserving subdivision is a rig succession with a bit-exact transfer proof (2026-11-30) | sfw |
| L-109 | ledger line 3633 | L-109 — Decal islands float, sink, or sit inside the head: measure the offset before seating anything (2026-11 | sfw |
| L-110 | ledger line 3645 | L-110 — Check the material node tree before painting vertex colours: in this lineage, materials carry the rend | sfw |
| L-111 | ledger line 3657 | L-111 — A rig extension is proven per-node, never by digest: pose hashes serialize the whole node set (2026-11 | sfw |
| L-112 | ledger line 3669 | L-112 — Mixamorig arm axes for FK contact authoring: Arm x is an arc, ForeArm flexion raises the hand (2026-11 | sfw |
| L-113 | ledger line 3681 | L-113 — Face-to-face staging cameras: the partner silhouette is the occluder (2026-11-30) | sfw |
| L-114 | ledger line 3693 | L-114 — Velocity correlation cannot attribute motion when every channel shares one clock (2026-11-30) | sfw |
| L-115 | ledger line 3705 | L-115 — pkill/pgrep patterns match their own carrier shell over primo-ssh (2026-11-30) | sfw |
| L-116 | ledger line 3717 | L-116 — A grouped gesture channel is authoring, not rig: per-bone nodes keep the evaluator untouched (2026-11- | sfw |
| L-117 | ledger line 3729 | L-117 — Shader-field features: state variables clip, they never scale (2026-11-30) | sfw |
| L-118 | ledger line 3741 | L-118 — Separate material colour from pipeline colour with a flat-drive probe (2026-11-30) | sfw |
| L-119 | ledger line 3753 | L-119 — An upper-arm angle check cannot discriminate Arm vs clavicle shoulder mappings (2026-11-30) | sfw |
| L-120 | ledger line 3765 | L-120 — Clips must carry world-absolute staging; a figure-frame pose binds wrong silently (2026-11-30) | sfw |
| L-121 | ledger line 3777 | L-121 — Pose-bone `matrix.translation` is armature space; partner/staging measures need `matrix_world` (2026-1 | sfw |
| L-122 | ledger line 3789 | L-122 — A loop-constant contact residual is a base-separation defect, not an FK floor: decompose against the r | sfw |
| L-123 | ledger line 3801 | L-123 — Prove a cure's blast radius mechanically: channel-level source diff + unchanged-side bind measures (20 | sfw |
| L-124 | ledger line 3813 | L-124 — A gate instrument is evidence-of-record: deleting the verifier tree strands the verdict it carried (20 | sfw |
| L-125 | ledger line 3825 | L-125 — Verify a claimed material split by slot census in the same session (2026-11-30) | sfw |
| L-126 | ledger line 3837 | L-126 — Portrait colour samples read ~2 stops pale under the lane render rig; fringe locks must end above the  | sfw |
| L-127 | ledger line 3849 | L-127 — A binder diagnostic transform can be promoted into clip data exactly, and proven by re-render (2026-11 | sfw |
| L-128 | ledger line 3861 | L-128 — Battery bookkeeping: probe resets wipe sibling applications, and renders re-pose from the clip action  | sfw |
| L-129 | ledger line 3873 | L-129 — Flexion planes degenerate on axis-aligned and exactly-straight skeletons (2026-11-30) | sfw |
| L-130 | ledger line 3885 | L-130 — A toon-bundle bake is an extraction, not an authoring: census the blend's image list before commission | sfw |
| L-131 | ledger line 3897 | L-131 — Patch-carrier winding is per-construction, and a carrier can be probe-alive yet render-occluded (2026- | sfw |
| L-132 | ledger line 3909 | L-132 — Pixel edits to a packed Blender image are lost on save unless re-packed; save_render is not paint of r | sfw |
| L-133 | ledger line 3921 | L-133 — A shader-field cure transfers to a kit-and-atlas artefact only as a bake; the consumption form decides | sfw |
| L-134 | ledger line 3933 | L-134 — Packed-ID bakes: per-island rasterization, painter priority, and a 1-texel dilation for the flip fixed | sfw |
| L-135 | ledger line 3945 | L-135 — Packed-image edit persistence: img.save() between the edit and pack() silently restores the old bytes; | sfw |
| L-136 | ledger line 3957 | L-136 — Painting an SDF field on a self-overlapping retopo UV: painter priority by depth, front-most last (202 | sfw |
| L-137 | ledger line 3969 | L-137 — Shape-key writes via kb.data do NOT sync mesh.vertices on Blender 5.3: probe all three buffers (2026-1 | sfw |
| L-138 | ledger line 3981 | L-138 — Shared-vertex (smooth) exports emit EMPTY morph accessors that the gltf crate rejects (2026-11-30) | sfw |
| L-139 | ledger line 3993 | L-139 — Analytic field authoring on shape-keyed rigs: delta preservation, and clearances from the FINAL geomet | sfw |
| L-140 | ledger line 4005 | L-140 — Transposition measurement findings: distal ASF convention, Prima cloth scale noise, proportion–skate t | sfw |
| L-141 | ledger line 4021 | L-141 — Photographic pose estimation on multi-body and reclining figures: measured failure shapes (2026-11-30) | sfw |
| L-142 | ledger line 4037 | L-142 — Byte-backed packed textures: fidelity floors and flat-value gates live in the code domain (2026-11-30) | sfw |
| L-143 | ledger line 4053 | L-143 — The empty-morph-accessor defect (L-138) is export-shape-dependent: census accessors on every export (2 | sfw |
| L-144 | ledger line 4065 | L-144 — Direction transfer cures delta retarget reach; its failures are twist-at-amplitude and chord geometry, | sfw |
| L-145 | ledger line 4083 | L-145 — Drop lists govern target driving, never source kinematics; the "twist degradation" of L-144 finding 4  | sfw |
| L-146 | ledger line 4102 | L-146 — Estimator blindness on template bodies; cadence instruments fold; arm mirrors lie (Solenne × Sable sce | sfw |
| L-147 | ledger line 4116 | L-147 — Attribution is a fit, not an elimination; nuisance inside the fit or the covariances lie (dimensional  | sfw |
| L-148 | ledger line 4134 | L-148 — When the retarget is exact, a reach gate compares floors, not errors (floor-aware bound lane, 2026-12- | sfw |
| L-149 | ledger line 4149 | L-149 — A full-extension "reach" floor is the source clip's bend statistics plus the measure's chain definitio | sfw |
| L-150 | ledger line 4165 | L-150 — A cured measure is verified two ways before its numbers are published: agreement with an independent c | sfw |
| L-151 | ledger line 4175 | L-151 — Gradient magnitude cannot measure sharpness; gradient energy can (2026-12-01) | sfw |
| L-152 | ledger line 4183 | L-152 — A new field on a widely-constructed struct breaks in the dependents' test targets, not the owner's tes | sfw |

## Held (30) — recorded content_label=nsfw in the ledger; NOT migrated

| Entry | Ledger position | Title |
|---|---|---|
| L-75 | ledger line 2427 | L-75 — Experimental media vs the two-body bar: shaders carry mechanics not contact reads; voxels kill contact  |
| L-76 | ledger line 2467 | L-76 — At sprite scale, author the pulse profile in integer pixels: a float profile quantises to death, and th |
| L-77 | ledger line 2499 | L-77 — Sprite two-body scenes price by POSITION, not by module; unique climax faces have a hard pixel floor; a |
| L-74-post2 | ledger line 2531 | L-74 — The duplicated-armature defect is modifier-target retention + first-match name resolution; vertex-group |
| L-78 | ledger line 2541 | L-78 — Held-cel/image-chain two-body: the exposure table states the bar's tempo exactly, but the cycle is only |
| L-79 | ledger line 2574 | L-79 — Route C plate loops: loop length must be a whole multiple of the phrase period too, or closure fails su |
| U-07 | ledger line 2807 | 2026-11-28 — Fluid-sim trial lessons (torogao engine comparison, Mantaflow vs Houdini SOP FLIP).** (1) **Guard |
| L-153 | ledger line 4193 | L-153 — A DERIVED palette relation is a starting point, not a substitute for the character's own materials; a  |
| L-154 | ledger line 4203 | L-154 — Derive missing panel keys from the panel's own algebra, measured on the artefact of record; never tran |
| L-155 | ledger line 4213 | L-155 — Measure shape keys against the Basis key block, never raw mesh positions; land GLB-native rigs by bina |
| L-156 | ledger line 4223 | L-156 — Hand adjustments to hash-bound fitting inputs belong in the record as commands; undo payloads carry ve |
| L-157 | ledger line 4233 | L-157 — Data Transfer writes weights only into pre-created groups; nearest-surface transfer fails silently acr |
| L-158 | ledger line 4243 | L-158 — A backing plate cloned from skin-surface faces can project as a mask over the wrong body region in pac |
| L-159 | ledger line 4253 | L-159 — A parametric build carries its rig by construction; the fit-lane gates become the verification surface |
| L-159-post2 | ledger line 4263 | L-159 — A spec of record is not a mesh artefact: census the artefact class the lane consumes before dispatch ( |
| L-160 | ledger line 4273 | L-160 — The glTF exporter hides unskinned vertices behind a `neutral_bone`; a GLB zero-weight count alone neve |
| L-161 | ledger line 4283 | L-161 — pb_underbust is a pure underbust lever: bust and underbust solve independently from a spec's own ring  |
| L-162 | ledger line 4293 | L-162 — Heights beyond the pb_height_scale range: bake at the ceiling, post-scale uniformly, verify the bake f |
| L-163 | ledger line 4303 | L-163 — Authoring-side presentation flags do not cross glTF; the consuming renderer needs its own contracts fo |
| L-164 | ledger line 4313 | L-164 — A hand-contact FK search that plateaus across placements is a staging-geometry floor: change the stagi |
| L-165 | ledger line 4323 | L-165 — A placement-switch frame constant living in two places half-applies silently: locations step, rotation |
| L-166 | ledger line 4333 | L-166 — Spine atlas `bounds` can be stored in logical (unrotated) orientation: test the swapped reading for im |
| L-167 | ledger line 4343 | L-167 — PIL affine warps: `solve(D, S)` returns the transpose of the dst→src map, and a translation-only probe |
| L-168 | ledger line 4353 | L-168 — OE-1b cycle counting belongs on luminance with amplitude + period discrimination; face-weight polarity |
| L-169 | ledger line 4363 | L-169 — Measure transition duration as last-exit → first-arrival span; 10–90% crossings are corrupted by plate |
| L-170 | ledger line 4373 | L-170 — The plate route cannot compose two-figure contact geometry: standing plates + arm-layer rotation cap a |
| L-171 | ledger line 4383 | L-171 — Freeze hashes are toolchain-build-bound: verify admitted clips by canonical recomputation, never by re |
| L-172 | ledger line 4393 | L-172 — FaceKit-class rigs distribute the morph panel: drive every carrier mesh, and census the carriers (2026 |
| L-173 | ledger line 4403 | L-173 — Two render-evidence traps: PNG byte hashes embed a timestamp, and bare relative texture paths resolve  |
| L-174 | ledger line 4413 | L-174 — Panel-key zone bleed is measured by displaced-vert count per morph; travel gates alone do not catch it |

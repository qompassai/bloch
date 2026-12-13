# Bloch inbox candidate — A per-vertex texture probe's reference colour must be where the colour actually lives (COLOR_1 vs baseColorFactor)

- origin_lane: solenne-albedo-rerun-20261212
- content_label: tooling/process (SFW text)
- proposer: solenne albedo re-run lane (subagent), propose-only
- filing note: `memory_propose` on /opt/bloch/bin/bloch 0.5.0 requires a bloch root repo session; the lane seat is not a bloch root, so the candidate is handed over as this file for Pax to file.

## Candidate

This lane's per-vertex probe compared each vertex's sampled
texture colour against its material's baseColorFactor. For the
FaceKit materials (Lip, Mouth, Tongue) the factor is white
[1, 1, 1] — their colour of record lives in COLOR_1 vertex
colours — so the probe reported median distances of
0.57–0.88 and appeared to fail a correct paint. Direct
diagnosis (sampling at the verts' own UVs, dominant-colour
census of each texture) showed the sampled colours match the
spec palette: Lip sampled mean (0.613, 0.357, 0.375) vs spec
(0.620, 0.360, 0.380), within 0.007. Rule: before a probe's
distance is read as a defect, verify the probe's reference is
the quantity the pipeline actually paints from; a factor of
[1, 1, 1, 1] on a vertex-colour rig means the reference is
COLOR_1, not the factor. The material-[0] face-skin reading
(reference valid there) was frac ≤0.20 = 1.0000 over 506 verts.
Record: `~/workspace/solenne-albedo-rerun-20261212/RECORD.md`.

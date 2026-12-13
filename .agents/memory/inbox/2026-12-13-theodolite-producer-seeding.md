# Bloch candidate — a diagnostics bridge serves the graph the producer completed; gate on producer completion and subject-reached evidence before reading it

Source: theodolite producer-seeding cure lane, 2026-12-13
(`~/workspace/theodolite-producer-seeding-cure-20261213/RECORD.md`).
origin_lane: theodolite-producer-seeding-cure-20261213
content_label: sfw
evidence: the cure record's P1/P2 sections (reproduction run 2 and
the confirmed root cause), P4 (proof discharge + post-cure control),
and the protocol of record,
`~/workspace/theodolite-producer-seeding-cure-20261213/DISCHARGE-PROTOCOL-v2.md`.

The lesson, for any future discharge or LSP-bridge gate:

1. A producer run that does not complete leaves the bridge serving
   a partial graph, and every read against it is void — clean legs
   and plant legs alike read 0. Three estate discharges failed this
   way (Her_Fall, AP-05-THEO, AP-08 landed tree) before the cause
   was isolated: the harness launched the bacon producer with a
   stripped environment, the cudarc build script's `nvcc --version`
   probe panicked (nvcc lives only on the interactive-shell PATH),
   and cargo aborted the workspace build upstream of the plant's
   crate. The dual check's plant half was the only thing that kept
   the failure reading as NOT DISCHARGED instead of a false pass.

2. The completion criterion is subject-relative, not global:
   `build-finished` reached (graph fully processed) AND the
   subject crate provably checked in that run — an artifact for
   the subject target, or the subject's diagnostic in the settled
   export (a failing target emits diagnostics, not artifacts).
   Cargo's global success is telemetry: a tree carrying a
   pre-existing unrelated defect (torogao-gen E0433) builds
   `success: false` while the subject's subgraph completes, and a
   global-success gate makes discharge impossible on such trees.

3. The cure of record is theodolite discharge protocol v2.2
   (completion-gated producer): environment of record set
   explicitly in the harness, completion gate before any bridge
   read, first build error quoted on a producer-class abort, dual
   check unchanged. Proven 2026-12-13: the AP-08 landed tree
   `c86c9764` DISCHARGED end-to-end on a cold target dir under
   v2.2, and the pre-cure harness re-run afterwards still failed
   in the producer-seeding class.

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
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
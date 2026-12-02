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
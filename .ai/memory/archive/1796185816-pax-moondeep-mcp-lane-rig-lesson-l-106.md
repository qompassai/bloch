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
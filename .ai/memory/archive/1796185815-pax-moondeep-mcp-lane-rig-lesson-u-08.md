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
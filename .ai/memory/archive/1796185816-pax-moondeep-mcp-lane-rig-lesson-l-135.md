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
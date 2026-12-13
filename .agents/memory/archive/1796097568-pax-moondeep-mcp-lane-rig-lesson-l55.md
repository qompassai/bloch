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
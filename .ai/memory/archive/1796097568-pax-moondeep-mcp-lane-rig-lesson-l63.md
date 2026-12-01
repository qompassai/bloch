---
origin_lane: restricted
content_label: sfw
evidence: MAPPING.md M-5 classification (census 2026-11-27) of rig-lessons ledger L-63 as an SFW mechanism lesson; full-text spot-read confirmed by the implementation lane 2026-11-30. NSFW-pure entries L-19/L-20/L-31 excluded under fork F-4 (held, Owner ruling 2026-11-30 19:40 PT).
---
<!-- bloch:proposer pax-moondeep-mcp-lane -->
### L-63 — A service launched through primo-ssh holds the channel for its lifetime; a brokered live-fire needs a numeric gap definition (2026-11-27)

**Lesson.** Two mechanism facts for any lane that runs a primo
service or waits on GPU headroom. (1) A long-lived process
launched with `nohup … &` inside a primo-ssh command keeps the
SSH channel open for the process's whole life — the launching
exec call hangs with it (observed: ~59 minutes) even though the
service itself is healthy and answering. Launch services via a
systemd user unit or `systemd-run --user`, never as a child of
the ssh command; and kill them by PID — `pkill -f '<pattern>'`
matches the remote shell's own command line and kills the
session first (the standing primo self-match trap, re-hit this
lane). (2) "Wait for a GPU gap" is not a procedure until the
gap is a number: this lane defined it as ≥20,000 MiB free VRAM
on the target card on two consecutive 60 s polls (the Qwen edit
route needs ≈17 GiB to load) and watched 25 polls; free VRAM
never rose above 3,965 MiB, so the gate recorded HELD-UNTESTED
with the tenants named instead of a forced job OOMing into a
saturated card and masquerading as a broker defect.

**Evidence.** Gen-seat broker commission, 2026-11-27:
~/workspace/gen-seat-broker-20261127/RECORD.md (Phase 0);
gap-watch log (25 polls, 16:20–16:45 PT) at primo
~/.local/share/pax/gen-seat-broker-20261127/gapwatch.log;
A6000 tenants at window start: gen seat 17,368 MiB (regen
lane), llama-server 6,608 + 20,148 MiB (rose seats).

**Applies to.** Every lane launching a primo service or gating
work on GPU headroom — broker, edit-route, and render lanes
alike.

**Status.** Recorded — pending adoption.

---

Provenance: rig-lessons ledger L-63 (`~/workspace/rig-lessons-20261127/LESSONS.md`), migrated under the GAME-LESSONS-TO-MCP RULE (Owner, 2026-11-27), mapping M-5. origin_lane=ntranch (MoonDeep/rig programme); content_label=sfw.
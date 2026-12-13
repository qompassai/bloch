# Bloch candidate — live-box space audits budget their own footprint and reconcile churn by enumeration

Source: primo space audit lane, 2026-12-13
(`~/workspace/primo-space-audit-20261213/RECORD.md`).

Two lessons from auditing a pool on a box that never goes quiet:

1. The audit itself is a tenant. This lane's two-enumeration census
   wrote 8,253,313,317 B of scratch onto bulk2 while bulk2 free fell
   18,393,513,984 B during the census window — the audit's own
   footprint was ~45% of the window's consumption. A space audit on
   a live box must state its own scratch footprint in its record
   and count it in the pool it audits, or its relief arithmetic is
   fiction.

2. Live-tree censuses reconcile by enumerating their churn, not by
   re-running until quiet. Both pools read DISAGREE on first pass —
   by 23 records (home) and 20 records (bulk2) — and every single
   differing record was a named live lane log, app state file, or
   the audit's own output file, extracted mechanically with comm.
   The delta class closed completely both times. The box never goes
   quiet; a census that waits for quiet never lands. Rule: two
   enumerations + a mechanical diff of the symmetric difference +
   every differing record attributed to a live writer = AGREE
   modulo enumerated churn, with the churn bound stated in bytes.

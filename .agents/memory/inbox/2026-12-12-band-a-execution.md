---
origin_lane: primo-band-a-execution-20261212
content_label: band-a-execution-outcome
---

# Candidate — Band A execution outcome vs the audit estimate

The primo space audit (2026-12-12) classified 47,434,109,792 B
apparent as Band A (class-removable). The Owner ruled "execute Band
A in full now" the same day. Execution result, for the fleet's
cleanup doctrine:

- 21 of 25 listed paths deleted, one by one, each re-verified
  (exists, du == audit row, not excluded, not hot) immediately
  before deletion. Summed du deleted: 34,265,687,979 B apparent.
- Every deleted path's du matched its audit row byte-for-byte —
  the audit's figures were execution-grade.
- 4 skips, all discipline working as designed: .cargo/registry was
  HOT (a live build extracting from registry/src); /var/log and
  /var/cache/pacman are root acts beyond the lane's sudo scope;
  /var/tmp is a live system temp dir whose row was its contents.
- One report/list disagreement (.cache row in the report, absent
  from the execution list) was skipped per the disagreement rule —
  worth a checker: an audit's report table and its execution list
  should be mechanically reconciled before either is sealed.
- Realised space lags apparent: df climbed 128 MB -> 5.2 GB during
  the run and kept climbing after (btrfs async release + concurrent
  lane writes). Report df as a series, never a single freed number.

Evidence: ~/workspace/primo-space-audit-20261212/RECORD.md (audit +
execution halves, sealed); REPORT.md and bandA-paths.txt beside it.

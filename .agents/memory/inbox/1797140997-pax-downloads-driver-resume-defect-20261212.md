---
origin_lane: downloads-resume-20261212
content_label: lesson/driver-resume-semantics-diverge-from-record
date: 2026-12-12
---

# Candidate: a driver's recorded resume path is a claim — read the driver before commissioning around it

Proven by the downloads resume lane (2026-12-12 evening), which was
commissioned to re-run `download.py` on the strength of the original
lane record's resume path ("re-running download.py … resumes
XRBLK63U from its partial"). Reading the driver byte-exact before
the run (5,043 B, sha256 5ab5c926…) showed three divergences between
the recorded claim and the source:

1. **The partial is not resumed.** For an existing file whose size
   differs from the recorded bytes and whose prior result row is
   not a clean completion, the driver diverts output to
   `<name>.alt-<recorded>` and downloads fresh. The 966,955,008 B
   XRBLK63U partial would have been orphaned and the full
   2,991,533,218 B re-fetched — the opposite of the recorded claim.
2. **The order is not the commissioned order.** The driver sorts
   by class (prime → Dec-8 → length-matched → length-unknown →
   length-differs → transient), alphabetical inside a class. A
   brief that commissions "largest first" (or any other order)
   cannot be executed by re-running it.
3. **Its space guard is its own, not the lane's.** The driver's
   reserve is 5 GiB; the resume lane's hard floor was 20 GiB.
   Re-running it as-is would have breached the floor by ~15 GiB.

Lesson: a record's description of a tool's behavior is a claim
about that tool, subject to the same verify-before-trust rule as
any other claim of record. Before a lane is commissioned around
"re-run X, it does Y", the commissioning brief (or the lane's P0)
must read X's source and confirm Y — especially where Y is a
safety-relevant property (a floor, a resume, a skip). The cost of
the check here was one 5 KB read; the cost of skipping it would
have been a breached floor and a wasted 2 GB of scarce disk.

Disposition in the event: the driver was left unmodified (a defect
is recorded, not patched in-lane); the lane executed its
commissioned order and floor with the identical curl primitive and
recorded the divergence in its record section.

Evidence: ~/workspace/downloads-redownload-20261212/RECORD.md
(resume run section, driver finding + P0 + close-out); driver of
record at primo
/mnt/bulk2/pax-scratch/downloads-redownload-20261212/download.py
(sha256 5ab5c92629b6fe7cad8d39fa93099ea840dee90fb1d27df4aa6ef7c8076adbf4).

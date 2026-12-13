# Candidate — liveness evidence does not prove a tree exists

Source lane: bulk2 relief census, 2026-12-12
(record: ~/workspace/bulk2-relief-census-20261212/RECORD.md).

Lesson: a census (or any liveness check) that treats "a process is
executing from path P" as evidence that the tree at P exists can be
exactly wrong. On 2026-12-12 the bulk2 census found /mnt/bulk2/ocr —
the fleet OCR home of record, 4,885 files / 7,045,091,829 B at the
05:31 census the same day — emptied to 0 B at 18:08 PT, while its
runner processes (up ~15.7 h) were still executing from the deleted
inodes and still showed the path in the process table. The same
census found the 63 GB models/ holding gone from the top level
entirely. Neither change was attributed by any record the lane read.

Proposed rule for census/liveness instruments: existence is proven
only by enumeration of the tree itself (paths + sizes, this run);
process tables, lock files, and mtimes are liveness evidence about
activity, never about presence. A holding whose process evidence and
enumeration evidence disagree is a named finding, not a rounding
error.

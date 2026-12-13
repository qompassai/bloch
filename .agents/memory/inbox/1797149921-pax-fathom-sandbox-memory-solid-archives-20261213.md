# Bloch inbox candidate — fathom intake sandbox: size `sandbox_memory_bytes` from a measured plain-route peak for solid archives

- origin_lane: extraction-resumption-continuation-20261212 (P2/P3; measured in the Erocraft leg)
- content_label: tooling/process (SFW text)
- proposer: extraction-resumption continuation lane (subagent), propose-only
- filing note: filed as an inbox file for Pax to file through the governed route, per the estate pattern.

## Candidate

LESSON: the fathom intake sandbox's default memory bound (4 GiB, MemorySwapMax=0) silently OOM-kills the archive opener on solid archives whose plain-route extraction peaks above it — the failure surfaces only as ARCHIVE_EXTRACTION_FAILED with tool_exit_code −1 and an empty quarantine, which reads like a corrupt/hostile archive and fails the title closed for the wrong reason. Before dispositioning an archive as failed, measure the plain route outside the sandbox (`/usr/bin/time -v 7z x`): if its peak RSS exceeds the sandbox default, re-run the screen with `sandbox_memory_bytes` declared (env `FATHOM_INTAKE_SANDBOX_MEMORY_BYTES`, ceiling 16 GiB) sized above the measured peak — the run record then shows memory_source "declared" as the receipt.

Evidence: Erocraft-GoldBerg.7z (9,879,802,589 B, solid, 1,131 members) HELD on ARCHIVE_EXTRACTION_FAILED in the banked Dec-11 screen at the 4 GiB default (quarantine 0 B, exit −1). The continuation lane's bounded reproduction (brokered, plain `7z x`) measured rc=0, 916 files / 27,943,437,495 B, wall 1:26.06, **peak RSS 6,930,700 KB** — above the default bound. The re-run with 12 GiB declared SCREEN_CLEARED the archive (run r1797149409-154099), its extraction census reconciling exactly with the listing (27,943,437,495 B). Record: `~/workspace/extraction-resumption-20261212/RECORD.md` (P2 Erocraft section + P3 item 3). Caution carried in the same record: an earlier unverified completion report for this reproduction (wrong numbers in both directions) was struck under rule 13 — sandbox-failure diagnoses should rest only on the run record + the repro's own output files.

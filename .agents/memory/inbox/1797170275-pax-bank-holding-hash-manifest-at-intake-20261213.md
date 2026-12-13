# Bank the holding's per-file hash manifest at intake — it is what makes a post-loss restoration provable

Lesson from the Elf_Ravager placement (2026-12-13). At intake, the title's
cleared-batch lane banked a per-file hash manifest of the holding
(`holding-manifest.json`: 34 entries, path + size + sha256) alongside its
aggregate census. When the holding's 33-file loose tree was deleted in the
unattributed 2026-12-12 11:18 PT event, that manifest was the difference
between an argued restoration and a proven one: under the Owner's
"re-extract from the surviving zip" ruling, the rebuilt tree reconciled
34/34 files sha256-identical against values recorded before the loss
(0 missing, 0 extra, 0 mismatch). Aggregate census figures (file count +
total bytes) can only show a restoration is the right size; the per-file
manifest shows it is the same tree.

Rule proposed: every intake/declaration over a holding banks a per-file
hash manifest (path, size, sha256) in the lane seat, names it in the
record, and retains it with the gate evidence for the title's life in the
programme. Cost is one hashing pass the declaration already pays. Any
later re-extraction, re-homing, or loss recovery for that title then has
an exact reconciliation target instead of a plausibility argument.

Evidence: extraction-resumption record (Elf_Ravager sections) and the
elf-ravager placement append of 2026-12-13 in the same record; seat
artefact `/mnt/bulk2/pax-scratch/elf-ravager-20261211/holding-manifest.json`.

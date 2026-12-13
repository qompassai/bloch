---
origin_lane: downloads-redownload-20261212
content_label: lesson/path-integrity-after-moves-of-record
date: 2026-12-12
---

# Candidate: a move of record must re-verify its destination at every later census

Pattern proven the hard way by the downloads-redownload lane
(2026-12-12):

1. On 2026-12-04 `~/.Downloads` was migrated to bulk2 with a symlink
   left at the original path (migration record of record, verified
   byte-level at move time). On 2026-12-08 an intake moved that day's
   completed downloads out of the symlink target into originals,
   hash-verified 44/44. At some later point the symlink's bulk2
   target directory itself disappeared; the symlink dangled silently.
   Downloads the Owner believed were landing in `~/.Downloads` had
   nowhere to go, and the loss was only visible when the folder was
   opened by hand days later.
2. The lesson: a verified move proves the destination existed AT MOVE
   TIME. Any later census, intake, or cleanup that relies on a
   symlinked path must resolve the link and verify the target still
   exists BEFORE trusting writes or reads through it — a one-line
   `test -e` on the resolved path at census time would have caught
   this on the first pass after the target vanished.
3. Companion lesson from the same lane's reconciliation: destinations
   of record drift (the Dec-8 originals were reorganised into
   per-title folders within days). A manifest's path is a claim to
   re-verify, not a fact; the hash is the identity. Reconciliation
   should hash at the FOUND path (located by a bracket-safe,
   whole-filesystem find), never fail a file for not sitting at its
   recorded path.
4. Recovery corollary: the browser's own download history (Chromium
   History DB, read from a copy) is an authoritative recovery index —
   target path, byte count, state, and URL chain for every download.
   Of 860 files proven missing by the definitive find, every file
   whose URL was still live and reachable was recovered byte-exact;
   the classes that could not be recovered (blob:/data: session URLs,
   expired signed URLs, bot-gated hosts) are enumerable from the same
   record.

Evidence: ~/workspace/downloads-redownload-20261212/RECORD.md
(P0–P2, sealed at lane completion); migration record
~/workspace/primo-bulk2-migration-20261204/RECORD.md §10; intake
record ~/workspace/downloads-intake-20261208/RECORD.md; lane state
incl. the 860-row outcome table at primo
/mnt/bulk2/pax-scratch/downloads-redownload-20261212/outcomes.tsv
(copy beside the record, sha256 756d8e1e…).

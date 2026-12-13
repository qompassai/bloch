---
origin_lane: cleanroom-duplication-verify-20261212
content_label: sfw
---

# Candidate — the cleanroom originals tree is NOT a duplicate of bulk2's originals

Verdict of record (primo space audit RECORD.md, VERIFICATION section,
sealed at lane completion): `originals-cleanroom-20261204` on the
pool (1,036,923 non-excluded files / 439,923,206,842 B) is
**NOT A DUPLICATE** of `/mnt/bulk2/originals`. Hash-confirmed
byte-identical counterparts: 90,584 files / 68,305,168,929 B
(15.5% of denominator bytes). 347,289,479,014 B of the cleanroom
has no bulk2 file of equal size at all. No title in the tree is
fully duplicated (the single all-matching title is 0 B); 201 of
406 titles have zero confirmed files. The two trees also share
zero relative paths — the cleanroom holds extracted per-game
dirs under slug names, bulk2's originals holds download-named
archives/dirs.

Lesson worth banking: a "copies" tree created for cleanroom work
diverged in kind from the canonical originals tree (extracted
contents vs archives) — duplication between holdings must be
verified at hash level before any space ruling assumes it;
path/size correspondence alone would have overstated the overlap
(92.6 GB size-matched vs 68.3 GB hash-confirmed), and layout
assumptions alone would have missed the overlap that does exist.

Evidence: ~/workspace/primo-space-audit-20261212/RECORD.md
(VERIFICATION §§V0–V2); instruments + hash manifests in primo
/mnt/bulk2/pax-scratch/cleanroom-dup-verify-20261212/.

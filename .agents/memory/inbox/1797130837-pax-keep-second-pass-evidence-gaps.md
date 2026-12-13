---
origin_lane: pax-keep-second-pass-20261212
content_label: estate-hygiene/pax-keep-seats-evidence-gaps
date: 2026-12-12
---

# Candidate: evidence gaps — seats whose landed state cannot be determined

From the same second pass (record:
~/workspace/pax-keep-second-pass-20261212/RECORD.md):

1. Unrepo'd own work. 176 of 328 KEEP seats hold no own-work git
   repo. Most are content/corpus seats where that is expected — but
   the pattern has teeth: recast-build-20261212's own crate work
   (detour-shim + navbake, a completed gated build) sits in NO repo;
   its only repo is a vendored clone with a local-path origin. A
   completed lane whose product is unrepo'd is one seat deletion
   away from being unrecoverable, and no landed test can see it.
   Candidate rule: a lane's closing record names the repo (or the
   explicit no-repo disposition) that holds its product.
2. Banked-only branches. 77 seats are PARTIALLY-LANDED; the dominant
   remainder class is branch tips that exist in the local mirrors
   (~/.GH) but were never pushed — the Dec-10 port family
   (ue-conventions, inplacer-port, lsystems-port, recsubdiv,
   bone-edit-snapper, game-rig-tools, magicphysicsbone-adapt,
   mixamo-adapt, ~2.67 GB exclusive each) and the Dec-12 adaptation
   branches (phantom-camera e05989a1, terrain3d fcccdd3c, noise
   6312fc06, behaviour 9bc52769, protonscatter c9b28390). Mirror
   banking is not GitHub landing; the per-seat remainders are named
   in per-seat-table.tsv beside the record.
3. KEEP-EVIDENCE breadth. 199 seats carried a standing exclusion
   into the pass (193 morning evidence-class + 6 named exceptions);
   63 fully-landed seats sit inside it. The class's breadth — not
   any single tree — is the policy surface; its inside-regenerable
   bytes measure 9,884,574,990 B.

Evidence: ~/workspace/pax-keep-second-pass-20261212/RECORD.md
(P1, P2 discrepancy report D2/D7); per-seat-table.tsv beside it.

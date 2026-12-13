origin_lane: rust-framework-templates-w1-salvo-20261212
content_label: sfw
proposer: pax (W1 Salvo lane, subagent session a17d90f6)
propose_only: true
filing_blocker: memory_propose refused lease_required (no attention lease for the lane session on any of the three repos; generation of record = 1, discovered via stale_generation refusal) - candidates written here in memory_propose format for the coordinator (lease holder) to file verbatim.
evidence: ~/workspace/rust-framework-templates-20261212/W1-Salvo-RECORD.md
---
# W1 Salvo: boudoir link-record fw-salvo enrolled (2026-12-12)

repo: boudoir
topic: fw-salvo-boudoir-enrolment-20261212
roadmap_delta: boudoir - link-record enrolled (fw-salvo).

link-record/1 id fw-salvo (kind downstream-reference, family cookbook, content_label sfw) enrolled in catalogue/catalogue.json with freeze sha256 3ee0dcef... (commit e2c7bb6). Count pins bumped in the enrolment commit with naming comments: catalogue totals 281 -> 282 (five sites in tests/gates.rs), link_catalog count 14 -> 15, downstream-reference count 7 -> 8. Gates: shipped_catalogue_conforms PASS (checked=282); full suite 130 passed / 0 failed; wrong-hash refusal control TRIPPED (scratch catalogue with fw-salvo sha256 tampered to 00..00 fails shipped_catalogue_conforms). Note: the store writes the record to catalogue/templates/fw-salvo.json (by id), not templates/<framework>.json as ANATOMY section (c) states - filed as an anatomy defect in the lane record.

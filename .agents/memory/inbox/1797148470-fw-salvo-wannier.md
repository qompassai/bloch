origin_lane: rust-framework-templates-w1-salvo-20261212
content_label: sfw
proposer: pax (W1 Salvo lane, subagent session a17d90f6)
propose_only: true
filing_blocker: memory_propose refused lease_required (no attention lease for the lane session on any of the three repos; generation of record = 1, discovered via stale_generation refusal) - candidates written here in memory_propose format for the coordinator (lease holder) to file verbatim.
evidence: ~/workspace/rust-framework-templates-20261212/W1-Salvo-RECORD.md
---
# W1 Salvo: wannier cell added + catalogue pins (2026-12-12)

repo: wannier
topic: fw-salvo-wannier-cell-20261212
roadmap_delta: wannier - cell added / catalogue pin updated (cells/rust/templates/salvo/web-service registered; ancestor cells/rust freeze re-pinned).

Cell `cells/rust/templates/salvo/web-service` added (33 files, commit 4e337603) and registered in catalogue.yml (commit f59941f): ref + freeze 18ad65f4..., ancestor `cells/rust` freeze re-pinned 6ef184bc... -> ce44664e... in the same commit (ANATOMY Amendment A1), tests/catalogue.rs entry-count pins 84 -> 85. Gates: catalogue pin test PASS; full suite 46 passed / 0 failed; wannier verify on a fresh `//`-route render PASS (29 files, zero drift); freeze must-fail control TRIPPED (one-byte mutant refused with WNR-FREEZE). Lesson re-proved: adding any cell under cells/rust/templates/** changes the enrolled ancestor cells/rust freeze - re-pin it in the registration commit or the pin test fails on the parent, not the new cell.

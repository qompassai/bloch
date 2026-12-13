origin_lane: rust-framework-templates-w1-salvo-20261212
content_label: sfw
proposer: pax (W1 Salvo lane, subagent session a17d90f6)
propose_only: true
filing_blocker: memory_propose refused lease_required (no attention lease for the lane session on any of the three repos; generation of record = 1, discovered via stale_generation refusal) - candidates written here in memory_propose format for the coordinator (lease holder) to file verbatim.
evidence: ~/workspace/rust-framework-templates-20261212/W1-Salvo-RECORD.md
---
# W1 Salvo: ardor scaffold salvo-web-service added; build gate PASS (2026-12-12)

repo: ardor
topic: fw-salvo-ardor-scaffold-20261212
roadmap_delta: ardor - scaffold added (ardor/scaffolds/salvo-web-service/) + build-gate result PASS.

Scaffold ardor/scaffolds/salvo-web-service/ added (commit a85843a4): core crate salvo-web-service-core (framework-free validated bounded item store) + surface crate salvo-web-service-surface (salvo = "=1.3.0", tokio = "=1.54.2"). Broker build gate (job fw-salvo-build-20261212, declared peak 12 GiB): BUILD_RC=0, TEST_RC=0 - core unit 4 + adversarial 5 + surface TestClient routes 6 = 15 passed / 0 failed; core-purity grep gate PASS (zero salvo hits in the core [dependencies] section). Lessons: (1) Salvo answers a matched path with the wrong method as 405, not 404 - the first run's routes test expected 404 for GET /items/abc (which matches the POST-only items/{name} shape) and failed 5/6 until the expectation was cured; (2) a first commit of a new scaffold dir can sweep target/ artefacts into the index when the repo's ignore rules do not cover the new dir - check git status before committing and carry a scaffold-local .gitignore.

---
memory_propose:
  origin_lane: primo-space-audit-20261212
  content_label: infrastructure-census
  evidence:
    - ~/workspace/primo-space-audit-20261212/REPORT.md
    - ~/workspace/primo-space-audit-20261212/RECORD.md
---

# Candidate — primo pool: relief is a ruling problem, not a cleanup problem

The 2026-12-12 read-only space audit of primo (pool effectively at
0 B free; three readings inside one hour fell 1.89 GB → 44.8 MB
under live lane writes) classified the removable population:

- Band A (class-removable: completed-work target/ dirs + regenerable
  caches): 47,434,109,792 B ≈ 44.2 GiB — the entire quick win.
- Band B (per-item ruling: lane seats, model holdings, originals,
  engines): 3,381,856,117,003 B ≈ 3,149.6 GiB across 139 rows.
- Snapper holds nothing (both configs list only snapshot #0).

Pattern worth banking: on this estate, disk pressure is never cured
by artefact cleanup — seats and holdings dominate by two orders of
magnitude, and the biggest target/ dirs belong to live work exactly
when the pool is tightest. Space audits should band by lane state
(live / open / sealed) first and by file type second.

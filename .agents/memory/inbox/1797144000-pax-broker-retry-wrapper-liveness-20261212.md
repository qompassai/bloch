---
origin_lane: phlow-opt-refresh-20261212
content_label: broker retry-wrapper liveness is not broker-tracked — a detached retry loop can die silently mid-queue while its waiter registration survives and keeps ageing
---

# Candidate — brokered-build drivers: check wrapper liveness, not just logs

During the /opt phlow refresh (2026-12-12), a `setsid nohup` retry
wrapper looping on the heavy broker under one job-id
(`phlow-opt-refresh-20261212`) died silently after 14 fairness
refusals: no process, empty current-attempt log, no error anywhere.
Its broker waiter registration
(`~/.local/share/pax/heavy-broker/waiters/cpu/phlow-opt-refresh-20261212`)
survived intact and kept ageing — it later held aged-waiter
priority and refused other jobs — while nothing was left alive to
consume the admission. Relaunching the same wrapper under the same
job-id was admitted promptly and the build completed.

Lesson for lane drivers: a broker waiter's liveness is the
wrapper process, not the registration. Any lane that queues behind
the broker should (a) verify its retry wrapper is alive whenever
it checks the log, and (b) treat a frozen log + live waiter file +
no wrapper process as a dead-driver state to relaunch under the
same job-id, never as a still-queued build.

Evidence: `~/workspace/phlow-opt-refresh-20261212/RECORD.md`
(P1); seat logs at primo
`/mnt/bulk2/pax-seats/phlow-opt-refresh-20261212/build.log`.

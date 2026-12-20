# ADR-47 — Prometheus metric names

| Field | Value |
|---|---|
| ADR number | ADR-47 |
| Title | Metric names (`ucs_` prefix, single constants module) |
| Status | Approved (owner decision `DEC-PF-10`, 2026-12-18; logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`) |
| Gate | none |
| Date recorded | 2026-12-21 (ADR file written at `PF-T00`; the decision was taken 2026-12-18) |
| Owner | Product Owner |
| Supersedes / superseded by | none |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1–§26.2; motivating sections §24.1, §13.6, §7.1 |

## Context

SAD §24.1 (`NFR-SCL-003`) requires OpenTelemetry tracing and names the core metrics: p95, the concurrency
quota, the pools (§13.6), `outbox_lag`, the DLQ, and replication lag. The SAD does not fix the Prometheus
metric names or namespace. `PF-T03` (`ums-observability`, `OBS-03`) and the per-module pool borrow-time metric
in `PF-T06` need one canonical naming scheme so dashboards and alerts do not drift.

## Decision

From `DEC-PF-10` (owner decision, 2026-12-18; `pf-decisions-log.md`):

- Prometheus metric names use the **`ucs_` prefix**.
- A **single constants module** owns the canonical list.

## Alternatives considered

The sources record only the accepted naming rule; rejected alternatives are not recorded and are not
invented here.

## Consequences

- **Accepted:** `OBS-03` asserts metric names from the one constants module; no literal metric names are
  scattered through modules.
- **Accepted:** the constants module is the only place a metric name is defined; `ums-observability` owns it.
- **To watch:** the canonical list is enumerated in `PF-T03` (`OBS-01..04`); the `PF-T06` borrow-time metric
  and the quota/DLQ/outbox metrics must be added there rather than invented locally.
- **To watch:** existing Phase 0 metrics or dashboards, if any, are not renamed by this ADR outside `PF-T03`.

## Open items

- The canonical list of metric names is an implementation deliverable of `PF-T03`; this ADR fixes only the
  prefix and the single-owner rule.

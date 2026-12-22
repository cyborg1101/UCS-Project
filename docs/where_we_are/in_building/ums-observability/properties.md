# ums-observability — JSON tracing, OpenTelemetry export and Prometheus metrics

| Field | Value |
|---|---|
| Component ID | `ums-observability` |
| Name | `ums-observability` — tracing, OpenTelemetry export and metrics |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.3, §9.5 `PF-T03` |
| Status lane | `in_building` |
| Status | `active` |
| Owner | WS-1 / Platform lead |

## Purpose

Provide JSON tracing with a `correlation_id` in every log record inside a request span,
OpenTelemetry trace export to an OTLP collector, and the minimum Prometheus metrics under the single
canonical `ucs_` constants module (`DEC-PF-10`, ADR-47; SAD §24.1, §13.6).

## Scope and boundaries

- **In scope:** JSON subscriber, request span with `correlation_id`, incoming Correlation-ID
  resolution (`OBS-02`), OTLP trace export (`OBS-04`), metric names constants and `/metrics` text
  exposition (`OBS-03`).
- **Out of scope:** the HTTP server/middleware that mounts `/metrics` and extracts headers
  (`PF-T17`/`PF-T19`); module-specific metric recording (`PF-T06`+).

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T02` | plan dependency (`T03 -> T02`) | `pf-t02-completion-2026-12-22.md`; `ums-test-kit` dev-dependency |
| `ums-problem` | `CorrelationId` | `server/crates/platform/problem/src/lib.rs` |
| `ums-config` | platform layering | `server/crates/platform/config/` |
| `DEC-PF-10` / ADR-47 | decision | `docs/where_we_are/others/decisions/adr/ADR-47-metric-names.md` |

## Expected behaviour

- Logs are JSON records; every record emitted inside a request span carries the span's
  `correlation_id`.
- A valid incoming ULID Correlation-ID is reused; an invalid or absent one is replaced by a fresh
  valid ULID.
- `/metrics` returns Prometheus text exposition with every minimum metric name from the single
  constants module.
- A trace emitted through the initialized subscriber is exported to and received by an OTLP
  collector.

## Acceptance criteria

From the plan §5.3 and the `PF-T03` card (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `OBS-01` Every log record inside a request span carries `correlation_id` | `cargo test -p ums-observability` (`obs_01_*`) |
| AC-2 | `OBS-02` A valid incoming ULID Correlation-ID is reused; an invalid one is replaced | `cargo test -p ums-observability` (`obs_02_*`) |
| AC-3 | `OBS-03` `/metrics` exposes the minimum metrics under the names in the single constants module | `cargo test -p ums-observability` (`obs_03_*`) |
| AC-4 | `OBS-04` A trace is exported to an OTLP collector container and received | `cargo test -p ums-observability --test obs_otlp` in CI |
| AC-5 | `PF-T03` done-when: all tests green; `check-arch` confirms no higher crate dependency | CI run on the accepted commit; `execution_log.md` |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.3, §9.5 `PF-T03`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`

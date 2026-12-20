# CI-03 — Execution log

**Newest summary at the top; chronology underneath.** This record was instantiated on 2026-12-20 from
the existing report `reports/ci-03.md` and `g0-exit-report.md`; no new command was run for the
acceptance.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-20 | Accepted and moved to `what_is_built/` under the owner decision of 2026-12-20 | `reports/ci-03.md`; `g0-exit-report.md` EC-23 / EC-26; owner decision `component-acceptance-2026-12-20.md` | — accepted |
| 2026-12-16 | Three pipelines dispatched and observed failing with the exact NI-15 message; recorded in §0.8 | Runs `49884455963`, `49884512360`, `49884519718`; `sad-0.8-status.md` | — |
| 2026-12-08 | Workflows implemented; zero runs at that date — not accepted | `reports/ci-03.md` "Run history" | dispatch by owner |

## 2026-12-20 — Acceptance and lane move

- **Goal:** record the component in its accepted lane after the owner accepted all `in_building`
  records (decision of 2026-12-20).
- **Observed evidence carried from the report:** each of `release.yml`, `mobile-release.yml`,
  `load-tests.yml` dispatched on 2026-12-16 failed with `NOT IMPLEMENTED (NI-15)`; `actionlint` exit 0;
  trigger shape and `permissions: {}` verified.
- **Outcome:** `accepted`; folder moved via `git mv`; the report `reports/ci-03.md` kept unchanged.
- **Not re-run in this round:** no workflow was dispatched on 2026-12-20.

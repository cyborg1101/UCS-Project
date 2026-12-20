# CI-02 — Execution log

**Newest summary at the top; chronology underneath.** This record was instantiated on 2026-12-20 from
the existing report `reports/ci-02.md` and `g0-exit-report.md`; no new command was run for the
acceptance.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-20 | Accepted and moved to `what_is_built/` under the owner decision of 2026-12-20 | `reports/ci-02.md`; `g0-exit-report.md` EC-23; owner decision `component-acceptance-2026-12-20.md` | — accepted |
| 2026-12-16 | Nightly green at `059a02b3` including stage 7 | Nightly run `49907982584` SUCCESS (`g0-exit-report.md`) | — |
| 2026-12-16 | Monitored dispatch green; stage-7 blockers cleared in `fa8e5d95` | Nightly `49903950554` (`50e5fe4b`), `49906123819` (`5c2ec61c`) | — |
| 2026-12-08 | Workflow implemented; zero runs at that date — not accepted | `reports/ci-02.md` "Run history" | dispatch by owner |

## 2026-12-20 — Acceptance and lane move

- **Goal:** record the component in its accepted lane after the owner accepted all `in_building`
  records (decision of 2026-12-20).
- **Observed evidence carried from the report:** Nightly `49907982584` at `059a02b3` SUCCESS
  (CI and Nightly both green, EC-23 met); earlier SUCCESS runs `49903950554` (`50e5fe4b`) and
  `49906123819` (`5c2ec61c`).
- **Outcome:** `accepted`; folder moved via `git mv`; the report `reports/ci-02.md` kept unchanged
  (its header already records ACCEPTED 2026-12-16; historical sections kept as history).
- **Not re-run in this round:** no workflow was dispatched on 2026-12-20.

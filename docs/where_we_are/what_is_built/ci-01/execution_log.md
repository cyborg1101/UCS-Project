# CI-01 — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten; a later
entry corrects one that was wrong, and says so.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-08 | Accepted on observed run `48109686742` (11/11 jobs) | `gh run view 48109686742` | — accepted |
| 2026-12-07 | Stages 1–8 implemented by path filter | `77ebfc9` | — |

---

## 2026-12-08 — Acceptance on an observed run

- **Commit:** `94e43e7` (run `48109686742`, `CI` #17)
- **Goal:** satisfy CI-01's acceptance criterion, which is a *monitored* run, not a local pass.
- **Observed:**

  | Check | Result |
  |---|---|
  | `gh run view 48109686742` | `success`, 11/11 jobs, 114/114 steps |
  | `just check-blocked` | PASS — `check-sql` 43, `check-trace` 46 still pinned |
  | `just rust-check` | PASS (arch, pools, contracts, vectors, gen, migrate) |

- **Outcome:** `PASS` — EC-04 ("a run id and its state") is met at `94e43e7`.
- **Not proven by this round:** EC-23 (needs `ci.yml` **and** `nightly.yml` green with run ids);
  stage 7 lives in `nightly.yml`, which had zero runs.
- **Next action:** none for CI-01; CI-02 acceptance is a separate external dependency.

## 2026-12-07 — Stages 1–8 implemented

- **Commit at start:** `635f148`
- **Goal:** rewrite `ci.yml` from one `verify` job to SAD §23.1 stages 1–8 with path filters, keeping
  the quarantined TS kernel in its own job.
- **Outcome:** `PASS` locally; acceptance deferred until a run is observed.
- **Not proven:** any remote execution. Local green is not a run id.

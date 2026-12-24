# ums-db — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-24 | Component claimed for `PF-M3` (`PF-T06`, `PF-T07`, `PF-T08`); exploration starts | starting commit `9f5dcffc` (branch `main`, clean tree) | finish exploration, pin dependencies, red-first `DB-T11/12/16/17` (`PF-T06`) |

---

## 2026-12-24 — Claim and start `PF-M3` / `PF-T06`–`PF-T08` `ums-db`

- **Commit at start:** `9f5dcffc` (branch `main`, clean tree).
- **Goal:** implement `ums-db` parts A/B and P-05 guard/locks per plan §5.6 / `PF-T06`, `PF-T07`, `PF-T08`: pool registry and timeouts, transaction-local `tenant_tx()`, task-local P-05 guard, epoch leases and `kernel.leader_lease`, transaction lock helpers, with red-first tests `DB-T01..T17` and gates `check-pools`/`check-runtime`/`check-sql`.
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — component claimed and exploration started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-db/*`.
- **Next action:** finish live-repo exploration (pools, migrations, test-kit, gates), pin dependencies, and commit failing `PF-T06` tests.

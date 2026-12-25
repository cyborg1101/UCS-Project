# ums-idempotency — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-25 | Component claimed for `PF-M4` (`PF-T10`); exploration starts | starting commit `0645373f` (branch `main`, clean tree) | red-first `IDM-01..06`, `DBM-04`; migration after its RLS test commit |

---

## 2026-12-25 — Claim and start `PF-T10` `ums-idempotency`

- **Commit at start:** `0645373f` (branch `main`, clean tree).
- **Goal:** implement `ums-idempotency` per plan §5.9 / `PF-T10`: `claim`/`complete`/`purge_expired` inside `tenant_tx`
  (P-07), `Claim`/`ClaimToken`/`StoredResponse`/`IdemKey`/`IdemError`, template SQL fragment and
  `kernel.idempotency_key` migration with FORCE RLS, `IDM-01..06` and `DBM-04`, K-10 parity rows.
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — component claimed and exploration started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-idempotency/*`.
- **Next action:** finish live-repo exploration (migrations, `new-module` template set, legacy K-10 oracle,
  parity-matrix K-10 rows), then commit failing `IDM`/`DBM-04` tests.

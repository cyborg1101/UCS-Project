# ums-db — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-DB-01 | `tools/dev/make_gate_fixtures.py` is behind the committed fixture tree | The script adds the `DB-T15` Rust fixture trees `tests/fixtures/gates/sql/{set-session-rust,listen-rust}`, but `prove_gates.py` runs against the committed fixture tree directly; regenerating with the script is not run in CI, so script drift would go unnoticed. | open (low) | make `prove_gates.py` or a CI check verify fixture regeneration determinism (PF-T20 tooling cleanup) |
| ISSUE-DB-02 | K-04 parity tests were added after the implementation | `14b47ca9` adds `k04_t06_1`, `k04_t07`, `k04_t08_1`, `k04_t08_2`, `k04_t09_1` after `tenant_tx`/leases already existed (no production code change). Disclosed honestly: this is coverage, not red-first evidence for T08. | open (disclosed, not a PFP-01 violation — no production commit) | none; disclosed in `execution_log.md` and `pf-evidence.jsonl` |
| ISSUE-DB-03 | `K04-T10.x` `DIFF-D` classification is proposed, not owner-confirmed | `K04-T10.1..T10.13` and `T10.15` are classified `DIFF-D` in `parity-matrix.md`: Rust `tenant_tx(pool, &TxContext, f)` has an explicit context with no ambient `ContextStore`; the request-boundary guarantee belongs to `PF-T14`/`PF-T17`. Marked **proposed** and reported to the Product Owner. | open (owner confirmation) | owner confirms or rejects the classification; no scope change made |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| ISSUE-DB-04 | `k04_t09_1` panicked in CI run `51613760664` | `b0c1a444` | blocking `db.client_as` was opened inside the Tokio runtime (`postgres` `config.rs:465`); test now checks the three session timeouts on the single-backend PgBouncer connection through the pool | `b0c1a444` | 2026-12-24 |

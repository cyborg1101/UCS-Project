# contracts/

Versioned contracts, vectors and OpenAPI snapshots.

**Owner task:** CON-01..CON-04 (M5). **Status:** implemented (M5). This directory is the
single home for every wire-level definition the SAD names in §11.6.

The legacy JSON event schemas under `legacy/ts-kernel/db/schemas-contract/` remain the
**oracle** for anything not yet migrated; they are never edited to make a check pass.

## Layout

| Path | SAD §11.6 row | Format | State |
| --- | --- | --- | --- |
| `events/envelope.schema.json` | Events | JSON Schema 2020-12 | DEC-09 APPROVED 2026-12-16 |
| `events/kernel/job_due.v1.schema.json` | Events | JSON Schema 2020-12 | migrated from the oracle |
| `errors/error-codes.json` | Errors | JSON | registry: `EXAM-012` format exemplar + assigned `KERNEL-001..005` (`DEC-PF-19`) |
| `sync/sync-item.cddl` | Sync | CDDL | COSE_Sign1 per §6.5 |
| `sync/receipt.cddl` | Sync | CDDL | ACCEPTED / DUPLICATE |
| `realtime/ws-messages.schema.json` | WS | JSON Schema 2020-12 | server frame root |
| `test-vectors/` | Vectors | JSON | 6 implemented, 3 declared |
| `generated/rust/` | — | Rust | **generated**, do not edit |
| `openapi/` | HTTP | OpenAPI 3.1 | **generated**, do not edit |

## Deliberate exclusions

- **`sample.*` stays in legacy.** The M5 work block resolves that `sample` is not a SAD
  §6.1 module, so `sample.item_created` / `sample.item_renamed` are **not** carried into
  `contracts/events/`. The legacy files remain the oracle. `cargo xtask check-contracts`
  raises `CONTRACT-DOUBLE-HOME` if a copy reappears here, and `CONTRACT-EVENT-LOST` if
  the oracle disappears.
- **`kernel/due-job` vs `kernel/job_due`.** The legacy directory is `due-job`; the
  `event_type` inside it is `kernel.job_due`. The event type is authoritative, and the
  contract file is named after it.

## Regenerating

`contracts/generated/` and `contracts/openapi/` are outputs. Never hand-edit them; edit
the source schema and re-run:

```bash
cd server && cargo xtask gen --write --root /home/user/webapp   # rewrite
cd server && cargo xtask gen --root /home/user/webapp            # verify only
```

`gen` exits 51 (`EXIT_CONTRACT_VIOLATION`) on a mismatch, so a hand-edited snapshot or a
schema change without regeneration fails the gate.

## Gates

```bash
cd server
cargo xtask check-contracts --root /home/user/webapp   # 51 on violation
cargo xtask vectors --root /home/user/webapp           # 50 on a mismatched case
cargo xtask gen --root /home/user/webapp               # 51 on snapshot drift
```

## Decisions and the M5 exit audit

`docs/where_we_are/remediation/reports/m5-exit-audit.md` records the exit audit. Two outcomes concern this
tree:

- **R-M5-01 resolved, no envelope change.** §17.2 orders events by `log_seq`, which the log
  assigns at append time and no producer can know, so it can never be a wire field. §17.4
  G3 and §17.5 E-09 (`aggregate_seq`) are therefore satisfied by **columns on
  `messaging.event_log`**, exactly as the legacy table already had them. The legacy Zod
  envelope was wrong only in putting `aggregate_*` on the wire. Carried forward as **D-01**
  (an event-store column obligation for Phase 1), not a contract defect.
- **DEC-09** is implemented to §17.3's eight fields and verified; the owner `APPROVED` it on
  2026-12-16 (`docs/where_we_are/others/decisions/phase0-decisions-log.md`).
- **DEC-08** was `APPROVED` on 2026-12-16 (`hmac8` per SAD AC-039). The public-id vectors
  still assert only the undisputed `tenantCode` + `base32(UUIDv7)` parts because the Rust
  public-id codec is not implemented yet (see `test-vectors/public-id/NOTES.md`); **no MAC or
  cryptographic guarantee is claimed anywhere** until the MAC vectors are added.


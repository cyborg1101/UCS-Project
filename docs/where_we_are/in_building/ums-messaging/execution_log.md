# ums-messaging — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-25 | Component claimed for `PF-M4` (`PF-T12`); exploration starts | starting commit `3f50d540` (branch `main`; untracked graphify files and modified `AGENTS.md` preserved) | red-first `MSG-T01/T02/T03/T06/T07/T08/T09`, `MSG-E01..E04`; K-08 parity rows |

---

## 2026-12-25 — Claim and start `PF-T12` `ums-messaging`

- **Commit at start:** `3f50d540` (branch `main`; pre-existing untracked `.graphifyignore`, `.opencode/plugins/`,
  `.opencode/skills/graphify/`, `graphify-out/` and modified `AGENTS.md` left untouched).
- **Goal:** implement `PF-T12` part A of `ums-messaging` per plan §5.11: Envelope types generated from
  `envelope.schema.json` with the `CF-PF-11` aggregate-ordering fields in a new `schema_version`; outbox SQL template
  fragment; Rust `outbox_write`; `Relay::run_once` per §5.11.2; failpoints (`DEC-PF-13`); publish `relay:wake`;
  `relay-harness` test binary; `purge_retention`; `MSG-T01/T02/T03/T06/T07/T08/T09`; `MSG-E01..E04`; `K-08` parity.
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — component claimed and exploration started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-messaging/*`.
- **Next action:** inspect existing `messaging.*`/`kernel.*` SQL, `contracts/events/envelope.schema.json`,
  `contracts/generated/rust/envelope.rs`, `xtask gen`/`contracts` paths, legacy K-08 oracle and parity rows; commit
  failing `MSG` tests.

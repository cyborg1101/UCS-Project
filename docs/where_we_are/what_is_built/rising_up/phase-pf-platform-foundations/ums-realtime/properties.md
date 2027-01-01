# ums-realtime — WS gateway, tickets, and Pub/Sub (no database)

| Field | Value |
|---|---|
| Component ID | `ums-realtime` |
| Name | `ums-realtime` — WS gateway with signed single-use tickets and Pub/Sub (no database) (`PF-T18`) |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.13, §5.16, §9.4 `PF-T18` |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | WS-5 / Runtime lead |
| Starting commit | `a7e13646` (branch `pf-t18`, from `origin/main`) |

## Purpose

Provide the `PF-T18` capability of SAD v3.2 §15.3 (WebSocket tickets, ADR-33): a WS gateway with no database on
top of Valkey Pub/Sub that accepts a connection only with a signed ticket. The ticket is a JWS ES256 with `exp` 30 s;
the verification key is loaded at startup; `SET NX jti` in Valkey makes the ticket single-use. Connections close
with code `4001` after 15 min; an unauthorized channel request closes with `4003`; the server pings every 25 s. The
library provides `TicketSigner` for Kernel to use in P1 and completes the `ATH-12.8` realtime continuity leg
deferred from `PF-T14` (`ISSUE-AUTHN-01`).

## Scope and boundaries

- **In scope:** `TicketSigner` / `TicketVerifier` (ES256 JWS, `exp` 30 s, `jti`, tenant, user, channels/exam);
  `SET NX` single-use through `ums-cache`; the axum WS gateway (`/ws?ticket=...`); channel authorization and close
  codes `4001` / `4003`; ping every 25 s; the injected clock (`RT-04`); subscription to the `identity.tokens_revoked`
  Pub/Sub channel from `ums-authn` closing revoked sessions within 5 s (`RT-05`); the no-database operational test
  (`RT-06`); `RT-01..RT-07`; `ATH-12.8`; `CFG-06` zeroize bound for the ticket key type; `K-10`/`K-11` parity rows
  where they exist.
- **Out of scope:** the `compose.rs` static check that the `realtime` role opens no database connection and the
  `ums-server` role wiring/readiness (`PF-T19`, recorded as an open issue here); the ticket issuance HTTP endpoint
  and rate limit wiring (`PF-T17`/P1); the Relay and message producers (`PF-T12`); database tables/migrations (none:
  the gateway has no database); Nginx configuration and Compose (`PF-T20`); the contract schema `ws-messages` (CON-02,
  already declared).

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T03` | plan dependency (`T18 -> T03`); `ums-problem`, `ums-observability` | `ums-problem`/`ums-observability` accepted |
| `PF-T04` | plan dependency (`T18 -> T04`); `ums-crypto` primitives (P-256) | `ums-crypto` accepted |
| `PF-T09` | plan dependency (`T18 -> T09`); `ums-cache` `SET NX EX` | `ums-cache` accepted |
| `PF-T14` | `ATH-12.8` continuity leg + `identity.tokens_revoked` channel (`ISSUE-AUTHN-01`) | `ums-authn` accepted; `TOKENS_REVOKED_CHANNEL` |
| `DEC-PF-01` | JOSE/JWS library set (RustCrypto `p256`, base64url, independent Node `jose` reference) | `ADR-39` |
| `ADR-33` | WebSocket tickets (proposed; SAD §15.3 behaviour) | `SAD_v3.2.md` §15.3 |
| `SAD v3.2 §15.3, §15.9, §11.2, §10.5, §7.5` | requirement / architecture | `docs/what_to_build/SAD/SAD_v3.2.md` |
| `contracts/realtime/ws-messages.schema.json` | declared frame schema (`CON-02`) | `contracts/realtime/` |

## Expected behaviour

- A valid ticket (ES256 JWS, `exp` 30 s) opens the connection and subscribes to the authorized channels (`RT-01`).
- Expired, duplicated (`SET NX`), other-exam or other-tenant tickets are all rejected (`RT-02`, `S-06`).
- A request for an unauthorized channel closes the connection with code `4003` (`RT-03`).
- After 15 min of connection lifetime (injected clock) the connection closes with code `4001` (`RT-04`).
- A session revocation (`identity.tokens_revoked`) closes the connection within 5 s (`RT-05`, `S-06`). Because the gateway has no database, it fails closed: while the Pub/Sub revocation feed is unhealthy, new connections are rejected (503) and existing connections are closed (`4001`, the only lifetime/revocation code named by `contracts/realtime/ws-messages.schema.json` besides `4003`; CON-03 forbids inventing codes), and a revoked session is rejected at connect (401).
- Security review fixes (`f108946b`): ticket header accepts only `alg`/`typ`/`kid` (unknown members including `jku`/`x5u`, even `null`, are rejected); channels are capped at 32; WS frames are capped at 16 KiB (message 64 KiB); each send is bounded (5 s) so a stalled client cannot outlive its lifetime/revocation close; Valkey URLs are not echoed in errors/logs. A new
  connection for an already-revoked session is rejected at connect (401). Because the gateway has no database, the
  revocation feed **fails closed**: while the `identity.tokens_revoked` subscription is unhealthy, new connections are
  rejected (503) and existing connections close (`4001`, the only application close code named by
  `contracts/realtime/ws-messages.schema.json` besides `4003`; CON-03).
- The realtime role opens no database connection: an operational run with no DB environment variables succeeds, and
  the `compose.rs` static check will prove the role composition (`RT-06`; static half is `PF-T19`).
- WS frames are bounded (64 KiB message / 16 KiB frame) and a connection carries at most 32 channels; the ticket
  header accepts only `alg`, `typ` and `kid` (any `jku`, `x5u`, `jwk`, `x5c`, `crit` or other member is rejected,
  including JSON `null`). Every send has a 5 s timeout so a stalled client cannot outlive the 15-minute/revocation
  close.
- Valkey stopped: new connections are rejected because `SET NX` cannot be performed, with no panic (`RT-07`).
- Tickets signed with the in-memory `TicketSigner` are accepted by the gateway during an OpenBao outage and
  single-use is still enforced (`ATH-12.8`, `ISSUE-AUTHN-01`).
- The ticket key type satisfies `ZeroizeOnDrop` (`CFG-06`).

## Acceptance criteria

From plan §5.13, §5.16 (`ATH-12.8`), §5.4 (`CFG-06`) and task card `PF-T18` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `RT-01` A valid ticket opens the connection and subscribes to authorized channels | **PASS** — `tests/rt_01_07.rs::rt_01_valid_ticket_opens_connection_and_subscribes_to_authorized_channels`, green locally (9 passed with Docker/Valkey) and in CI run `53140048823` Stage 3 at `4619c08a` |
| AC-2 | `RT-02` `S-06`: expired, duplicated, other-exam, or other-tenant ticket: all rejected | **PASS** — `tests/rt_01_07.rs::rt_02_expired_duplicated_other_exam_other_tenant_tickets_rejected` (exact 401/401/403/403), green locally and in CI run `53140048823` |
| AC-3 | `RT-03` An unauthorized channel closes with `4003` | **PASS** — `tests/rt_01_07.rs::rt_03_unauthorized_channel_closes_with_4003`, green locally and in CI run `53140048823` |
| AC-4 | `RT-04` After 15 min (injected clock) the connection closes with `4001` | **PASS** — `tests/rt_01_07.rs::rt_04_connection_closes_with_4001_after_15_minutes_injected_clock`, green locally and in CI run `53140048823` |
| AC-5 | `RT-05` Session revocation closes the connection within 5 s (`S-06`) | **PASS** — `tests/rt_01_07.rs::rt_05_session_revocation_closes_connection_within_5s` (also rejects a new ticket for the revoked session with 401), green locally and in CI run `53140048823` |
| AC-6 | `RT-06` The `realtime` role opens no database connection: static check in `compose.rs` plus an operational test with no DB variables | **PASS** within `PF-T18`: operational half `tests/rt_01_07.rs::rt_06_operational_run_without_database_variables` (no DB env vars, no `ums-db`/`sqlx` dependency, `Role::Realtime.uses_database() == false`, gateway serves a valid ticket) locally and CI run `53140048823`; the `compose.rs` static check is created by `PF-T19` (plan §5.15) and is a named follow-up (`ISSUE-REALTIME-01`) outside the accepted criteria, same pattern as `PF-T16` `ISSUE-KRN-03` |
| AC-7 | `RT-07` Valkey stopped: new connections rejected (no `SET NX`), no panic | **PASS** — `tests/rt_01_07.rs::rt_07_valkey_stopped_rejects_new_connections_without_panic` (HTTP 503 on both attempts; Valkey stopped outside the Tokio runtime in `20c7d2f4`), green locally and in CI run `53140048823` |
| AC-8 | `ATH-12.8` Realtime continuity: tickets signed with the in-memory `TicketSigner` are accepted by the gateway during the outage; single-use is still enforced | **PASS** — `tests/rt_01_07.rs::ath_12_8_ticket_signer_works_during_openbao_outage_single_use_enforced`, green locally and in CI run `53140048823` |
| AC-9 | `PF-T18` Steps: `TicketSigner` / `TicketVerifier`; axum WS gateway; `SET NX`; close codes; ping every 25 s | **PASS** — unit tests `ticket::tests::*` (4 passed) + `tests/rt_01_07.rs` 9 passed locally and in CI run `53140048823` |
| AC-10 | `CFG-06` Compile-time assertion: every key type in `ums-realtime` satisfies `ZeroizeOnDrop` (generic bound function compiled in the test crate) | **PASS** — `tests/rt_01_07.rs::cfg_06_realtime_key_types_zeroize_on_drop` PASS locally and in CI run `53140048823` |
| AC-11 | `PF-T18` Done when: tests green; `RT-06` proves no database | **PASS** — tests green locally and in CI runs `53140048823`/`53142375492`; `RT-06` proves no database in the crate (operational test + no `ums-db`/`sqlx` dependency + `Role::Realtime.uses_database() == false`); the `compose.rs` static assertion for the role composition is delivered by `PF-T19` (`ISSUE-REALTIME-01`) |

## Acceptance record

| Field | Value |
|---|---|
| Component | `ums-realtime` (`PF-T18`) |
| Accepted by | ucs-agent (Orchestrator), evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md`, on explicit owner instruction of 2027-01-01 to merge `pf-t18` into `main` as the component-end declaration |
| Date | 2027-01-01 |
| Commit | `030bde36` + acceptance docs commit on `pf-t18`; CI runs `53140048823` and `53142375492` success (Stage 1/2/3/4/5/6/8 and blocked gates; Stage 3 `ums-realtime` `rt_01_07` 9 passed; red `7e06c8f8` precedes green `536ce295`) |
| Criteria accepted | AC-1..AC-11 (`RT-01..RT-07`, `ATH-12.8`, `CFG-06`, `PF-T18` steps, done-when) |
| Criteria **not** accepted | — |

Disclosed: red commit `7e06c8f8` has no CI run pushed before PR #2 (`ISSUE-REALTIME-05`); intermediate CI runs failed only on pre-existing `PF-T16`/`PF-T13` tests (`53068584077`: `krn_09`/`krn_10`, fixed on main `7fb8d3b4`/`fe611474`; `53137773498`: `msg_t08` date-bug, fixed on main `c83bc478`) and on the local `RT-07` harness defect (`ValkeyServer::stop()` inside Tokio, fixed `20c7d2f4`). Independent code and security reviews (`ucs-code-reviewer`, `ucs-security-engineer`) completed on retry (first attempt failed with provider error `The last message must have role=user`); findings resolved in `f108946b` (fail-closed revocation feed + reject revoked session at connect, send timeout, frame/channel bounds, strict JWT header allowlist, URL redaction, `NotImplemented` removal, env guard, exact HTTP status assertions). Residual risk recorded: transient `SigningKey` copy (p256 0.13 has no zeroize feature) in `secret-handling.md`; revocation close uses `4001` because CON-03 names only `4001`/`4003`. Open follow-ups: `ISSUE-REALTIME-01` (`compose.rs` static half of `RT-06` in `PF-T19`), `ISSUE-REALTIME-03` (no K-10/K-11 row applies), `ISSUE-REALTIME-05` (no red CI run).

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.13, §5.16, §9.4 `PF-T18`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`

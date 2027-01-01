# ums-realtime — WS gateway, tickets, and Pub/Sub (no database)

| Field | Value |
|---|---|
| Component ID | `ums-realtime` |
| Name | `ums-realtime` — WS gateway with signed single-use tickets and Pub/Sub (no database) (`PF-T18`) |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.13, §5.16, §9.4 `PF-T18` |
| Status lane | `in_building` |
| Status | `active` |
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
- A session revocation (`identity.tokens_revoked`) closes the connection within 5 s (`RT-05`, `S-06`).
- The realtime role opens no database connection: an operational run with no DB environment variables succeeds, and
  the `compose.rs` static check will prove the role composition (`RT-06`; static half is `PF-T19`).
- Valkey stopped: new connections are rejected because `SET NX` cannot be performed, with no panic (`RT-07`).
- Tickets signed with the in-memory `TicketSigner` are accepted by the gateway during an OpenBao outage and
  single-use is still enforced (`ATH-12.8`, `ISSUE-AUTHN-01`).
- The ticket key type satisfies `ZeroizeOnDrop` (`CFG-06`).

## Acceptance criteria

From plan §5.13, §5.16 (`ATH-12.8`), §5.4 (`CFG-06`) and task card `PF-T18` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `RT-01` A valid ticket opens the connection and subscribes to authorized channels | `tests/rt_01_07.rs::rt_01_valid_ticket_opens_connection_and_subscribes_to_authorized_channels` — container test (Valkey); local BLOCKED (no Docker, `DEC-17`), pending Linux CI |
| AC-2 | `RT-02` `S-06`: expired, duplicated, other-exam, or other-tenant ticket: all rejected | `tests/rt_01_07.rs::rt_02_expired_duplicated_other_exam_other_tenant_tickets_rejected` — container test (Valkey); local BLOCKED (no Docker, `DEC-17`), pending Linux CI |
| AC-3 | `RT-03` An unauthorized channel closes with `4003` | `tests/rt_01_07.rs::rt_03_unauthorized_channel_closes_with_4003` — container test (Valkey); local BLOCKED (no Docker, `DEC-17`), pending Linux CI |
| AC-4 | `RT-04` After 15 min (injected clock) the connection closes with `4001` | `tests/rt_01_07.rs::rt_04_connection_closes_with_4001_after_15_minutes_injected_clock` — container test (Valkey); local BLOCKED (no Docker, `DEC-17`), pending Linux CI |
| AC-5 | `RT-05` Session revocation closes the connection within 5 s (`S-06`) | `tests/rt_01_07.rs::rt_05_session_revocation_closes_connection_within_5s` — container test (Valkey); local BLOCKED (no Docker, `DEC-17`), pending Linux CI |
| AC-6 | `RT-06` The `realtime` role opens no database connection: static check in `compose.rs` plus an operational test with no DB variables | operational half `tests/rt_01_07.rs::rt_06_operational_run_without_database_variables` PASS locally (no DB env vars, no `ums-db`/`sqlx` dependency, `Role::Realtime.uses_database() == false`, gateway serves a valid ticket); static `compose.rs` half BLOCKED on `PF-T19` (`ISSUE-REALTIME-01`) |
| AC-7 | `RT-07` Valkey stopped: new connections rejected (no `SET NX`), no panic | `tests/rt_01_07.rs::rt_07_valkey_stopped_rejects_new_connections_without_panic` — container test (Valkey); local BLOCKED (no Docker, `DEC-17`), pending Linux CI |
| AC-8 | `ATH-12.8` Realtime continuity: tickets signed with the in-memory `TicketSigner` are accepted by the gateway during the outage; single-use is still enforced | `tests/rt_01_07.rs::ath_12_8_ticket_signer_works_during_openbao_outage_single_use_enforced` — container test (Valkey); local BLOCKED (no Docker, `DEC-17`), pending Linux CI |
| AC-9 | `PF-T18` Steps: `TicketSigner` / `TicketVerifier`; axum WS gateway; `SET NX`; close codes; ping every 25 s | unit tests `ticket::tests::*` (4 passed locally) + `tests/rt_01_07.rs` — pending Linux CI for container tests |
| AC-10 | `CFG-06` Compile-time assertion: every key type in `ums-realtime` satisfies `ZeroizeOnDrop` (generic bound function compiled in the test crate) | `tests/rt_01_07.rs::cfg_06_realtime_key_types_zeroize_on_drop` PASS locally (compile-time bound on `TicketKey`) |
| AC-11 | `PF-T18` Done when: tests green; `RT-06` proves no database | targeted checks locally PASS; container tests pending Linux CI (`DEC-17`); `RT-06` static half BLOCKED on `PF-T19` (`ISSUE-REALTIME-01`) |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.13, §5.16, §9.4 `PF-T18`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`

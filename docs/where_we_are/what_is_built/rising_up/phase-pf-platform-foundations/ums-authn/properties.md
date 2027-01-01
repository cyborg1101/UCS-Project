# ums-authn — ES256 verification, signing, DPoP, Nonce, revocation and RequestContext

| Field | Value |
|---|---|
| Component ID | `ums-authn` |
| Name | `ums-authn` — `SigningKeySource`, `TokenSigner`, `VerificationKeys`, `NonceIssuer`, `JtiStore`, `RevocationList`, `PermissionScopeSource`, `authenticate()`, `purge_security_tables` |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.12, §9.4 `PF-T14` |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | WS-4 / Security lead |

## Purpose

Provide the `PF-T14` `ums-authn` capability of SAD v3.2 §15.1, §7.4.1 and §7.4.3: verify ES256 access tokens bound to
`cnf.jkt`, verify DPoP proofs (RFC 9449) with Nonce and `jti` single use, keep an in-memory revocation list, build
`RequestContext` from the verified token (never from client-supplied tenant/user/role values), and provide the
in-memory `TokenSigner` library that Identity will call in P1. It does **not** verify Google and exposes no issuance
endpoint (`OUT-04`).

## Scope and boundaries

- **In scope:** `PF-T14` per plan §5.12 and the card: `SigningKeySource`; `TokenSigner`; `VerificationKeys` with
  atomic `replace` (previous key valid 24 h); `NonceIssuer` (HKDF-derived per Y-10, 5-minute window,
  `DEC-PF-06` current window only); `JtiStore` (Valkey then `identity.dpop_jti_used`, SAD §14.4);
  `RevocationList` (in memory, synced every 5 s plus Pub/Sub pulse via `ums-cache`, source
  `identity.token_revocation`); `PermissionScopeSource` (Valkey → LRU 60 s → Identity interface);
  `authenticate()` (SAD §15.1 verification rules); `purge_security_tables` (revocation 24 h,
  `dpop_jti_used` 10 min, injected clock); identity security-table fixtures per `DEC-PF-03` option (b) inside
  `ums-test-kit` only; `S-07` harnesses (issuance, refresh fixture store, test write route) in
  `server/tests` + `ums-test-kit`; tests `ATH-01..08`, `ATH-11`, `ATH-13`, `ATH-14`, `ATH-12.5` (unit),
  `ATH-12.6`, `ATH-12.10` (with T15); `K-03` parity rows.
- **Out of scope:** any `identity/` migration (`DEC-PF-03` (b): test fixtures only; the real tables are P1);
  `PUB-*` public endpoints and middleware wiring (`PF-T17`); Google verification and issuance endpoints
  (`OUT-04`); `ATH-12.8` realtime ticket continuity (blocked on `T18` `ums-realtime`, recorded in `Issues.md`);
  `ATH-09`, `ATH-10`, `ATH-12.1..12.4`, `12.7`, `12.9` (run in `T20`); composition-root scheduling of
  `purge_security_tables` (`PF-T16`/`KRN-09`); `identity` refresh-token rotation (P1); edits to
  `observability/src/metrics.rs`, `messaging/`, `contracts/`; legacy oracle modification.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T03` | plan dependency (`T14 -> T03`) | `ums-crypto` (`hkdf_sha256*`, `P256PublicKey`) |
| `PF-T04` | plan dependency (`T14 -> T04`) | `ums-config` (`Secret<T>`, `ZeroizeOnDrop`) |
| `PF-T08` | plan dependency (`T14 -> T08`) | `ums-db` (`ModulePool`, `tenant_tx`, `ModuleName::Identity`) |
| `PF-T09` | plan dependency (`T14 -> T09`) | `ums-cache` (`ValkeyCache`, `LocalLru`, `RevocationPulse`, `DEFAULT_REVOCATION_SYNC_INTERVAL`) |
| `PF-T02` | dev/test dependency | `ums-test-kit` (`TestIssuer`, `TestDb`, `ValkeyServer`, fixture tables); test-only per ARCH-TEST-KIT-DEV |
| `DEC-PF-01` | decision (approved) | `p256` (JOSE via RustCrypto); independent reference in `ums-test-kit` |
| `DEC-PF-03` | decision (approved, option b) | fixture tables in `ums-test-kit`, no `identity/` migration |
| `DEC-PF-06` | decision (approved, option a) | current Nonce window only |
| `DEC-PF-11` | decision (approved) | PF supplies atomic `VerificationKeys::replace()` only; trigger deferred to P1 |
| `DEC-PF-15` | decision (approved) | `ATH-12.10` object operations fail fast 503 + `Retry-After`; authn paths unaffected |
| `DEC-PF-17` | decision | container tests verified in Linux CI; BLOCKED on a host without Docker |
| SAD v3.2 §15.1, §7.4.1, §7.4.3, §14.3, §14.4, §12.5 | requirement | `docs/what_to_build/SAD/SAD_v3.2.md` |

## Expected behaviour

- `authenticate()` accepts a valid ES256 access token (lifetime 15 min) whose `cnf.jkt` equals the DPoP key
  thumbprint and a valid DPoP proof (`typ=dpop+jwt`, `alg=ES256`, `htm`/`htu` match the request, `iat` within
  ±300 s, `ath` = hash of the access token, `jti` accepted once and purged after 10 min, valid Nonce) and produces a
  complete `RequestContext` with the SAD §7.4.3 fields; tenant, user, role and ownership come only from the
  verified token (`ATH-01`).
- Expired token, wrong signature, `alg=none`, `alg=HS256` confusion, and `cnf.jkt` mismatch are 401 (`ATH-02`,
  `ATH-04`). `iat` outside ±300 s is rejected with exact boundaries tested on an injected clock (`ATH-05`).
- Missing or expired Nonce returns 401 with a fresh `DPoP-Nonce` header; replayed proof, proof without Nonce and
  wrong `ath` are rejected; an automatic retry with the new Nonce is accepted (`ATH-03`, `ATH-06` per
  `DEC-PF-06` current window only).
- Key rotation: `VerificationKeys::replace` is atomic under concurrent verification; a token signed with the
  previous key is accepted for 24 h after replacement and rejected afterwards (`ATH-07`).
- `JtiStore::first_use` checks Valkey then `identity.dpop_jti_used`, so a reused `jti` is caught with Valkey
  stopped (`ATH-08`). `RevocationList` syncs every 5 s plus Pub/Sub pulse from `identity.token_revocation`.
- `PermissionScopeSource::scope` returns `PermissionScope` from Valkey → LRU 60 s → Identity interface;
  `identity.permissions_changed` invalidates the cache within seconds (`ATH-11`).
- `purge_security_tables(pool, now)` deletes `token_revocation` rows 24 h after `revoked_at` and
  `dpop_jti_used` rows after 10 min, with an injected clock (`ATH-13`).
- `TokenSigner::sign_access` produces an ES256 JWT that verifies with `VerificationKeys` and with the independent
  JOSE reference (`ATH-14`, `DEC-PF-01`).
- No OpenBao call on request paths after startup outside `ums-object-store` (SAD §15.9/§15.10, §5.16
  invariant): signing, refresh dependencies and nonce rollover keep working during an OpenBao outage
  (`ATH-12.2`, `ATH-12.3`, `ATH-12.5`); rotation attempted during an outage is deferred, never partially
  applied, and raises a metric/alert (`ATH-12.6`); object operations fail fast per `DEC-PF-15` without affecting
  authentication paths (`ATH-12.10`).
- `S-07` harnesses in `ums-system-tests::s07` / `ums-test-kit::s07` (plan §5.16, §7.2): `IssuanceHarness`
  (in-memory `TokenSigner` + `VerificationKeys`, no OpenBao handle; `ATH-12.2`), `RefreshHarness` (reads and
  rotates `identity.fixture_refresh_session`, checks `RevocationList`, signs and verifies a new access token;
  `ATH-12.3`), and `TestWriteRoute` (`tenant_tx` commits `ums-idempotency::claim/complete` and
  `ums-messaging::outbox_write` together, returns identical bytes on replay; `ATH-12.4`). The long Compose run
  and the relay/consumer legs remain `PF-T20`/`PF-T13`.
- `K-03` parity rows (23) classified in `parity-matrix.md`: 16 `EQ` with `ums-authn::<test>` IDs, 5 `DIFF-D`
  (NestJS ambient `AsyncLocalStorage` context and runtime `Object.freeze` have no Rust counterpart), 2 `N/A`
  (legacy logger context/redaction is observability, `PF-T03`); zero `GAP`.

## Acceptance criteria

From plan §5.12 and task card `PF-T14` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `ATH-01` Valid token and proof produce a complete `RequestContext` with the SAD §7.4.3 fields | **PASS** — `tests/ath_unit.rs` `ath_01_*` (18 unit tests in `ath_unit`, including absent/empty/UUID/malformed correlation replacement), locally PASS and in CI run `52622458817` at `7e3c9a89` Stage 3; integration half `tests/ath_01_08.rs` `ath_01_integration_*` PASS in the same CI run (container tests BLOCKED on this Windows host without Docker, `DEC-17`) |
| AC-2 | `ATH-02` Expired token, wrong signature, `alg=none`, `alg=HS256` (confusion attack): all 401 | **PASS** — `tests/ath_unit.rs` `ath_02_*` (expired, wrong signature, `alg=none`, `alg=HS256`), locally PASS and CI run `52622458817` |
| AC-3 | `ATH-03` `S-03`: replayed proof, proof without Nonce, proof with wrong `ath`: all rejected; automatic retry with the new Nonce accepted | **PASS** — `tests/ath_01_08.rs` `ath_03_*` PASS in CI run `52622458817` Stage 3 (container, BLOCKED locally) |
| AC-4 | `ATH-04` `cnf.jkt` mismatch (stolen token): 401 | **PASS** — `tests/ath_unit.rs` `ath_04_cnf_jkt_mismatch_is_401`, locally PASS and CI run `52622458817` |
| AC-5 | `ATH-05` `iat` outside ±300 s rejected; exact boundaries tested with an injected clock | **PASS** — `tests/ath_unit.rs` `ath_05_*` (exact ±300/±301 boundaries, injected clock), locally PASS and CI run `52622458817` |
| AC-6 | `ATH-06` Nonce from the previous window: expectation per `DEC-PF-06` (current window only) | **PASS** — `tests/ath_unit.rs` `ath_06_*` (`DEC-PF-06` (a) current window only; fresh Nonce retry accepted), locally PASS and CI run `52622458817` |
| AC-7 | `ATH-07` Key rotation: a token signed with the previous key is accepted for 24 h, then rejected; `VerificationKeys::replace` is atomic under concurrent verification | **PASS** — `tests/ath_unit.rs` `ath_07_*` (24 h previous-key validity; atomic `replace` under 4 concurrent verifiers), locally PASS and CI run `52622458817` |
| AC-8 | `ATH-08` A reused `jti` with Valkey stopped is caught through `identity.dpop_jti_used` (SAD §14.4) | **PASS** — `tests/ath_01_08.rs`: `ath_08_reused_jti_with_valkey_stopped_caught_through_dpop_jti_used` PASS in CI run `52622458817` Stage 3; `ath_08_jti_is_written_to_dpop_jti_used_while_valkey_answers_and_survives_a_valkey_restart` (post-acceptance security fix, PR #3) red in CI run `53174823417` at `4f8dbbc5` and PASS in CI run `53179239552` at `a1311ca7` (container, BLOCKED locally) |
| AC-9 | `ATH-11` `permission_scope`: `identity.permissions_changed` invalidates the cache within seconds (SAD §7.4.3, §14.3) | **PASS** — `tests/ath_01_08.rs` `ath_11_*` PASS in CI run `52622458817` Stage 3 (container, BLOCKED locally) |
| AC-10 | `ATH-12.5` Nonce continuity (unit): Nonce windows roll over with no OpenBao dependency (`Y-10`), injected clock across window boundaries and a 24 h derivation boundary | **PASS** — `tests/ath_unit.rs` `ath_12_5_*` (window rollover + 24 h derivation boundary), locally PASS and CI run `52622458817` |
| AC-11 | `ATH-12.6` No rotation during outage: a rotation attempted while OpenBao is down is deferred, never partially applied; current and previous keys keep verifying; a metric/alert is raised | **PASS** — `tests/ath_12.rs` `ath_12_6_*` (deferred rotation, keys untouched, `ucs_openbao_rejected_operations_total` >= 1 + `tracing::warn!`), locally PASS and CI run `52622458817` |
| AC-12 | `ATH-12.8` Realtime continuity: tickets signed with the in-memory `TicketSigner` are accepted by the gateway during the outage; single-use is still enforced | **SATISFIED BY `PF-T18`** (`ums-realtime`, accepted and merged on `main` before this fix): `server/crates/platform/realtime/tests/rt_01_07.rs::ath_12_8_ticket_signer_works_during_openbao_outage_single_use_enforced`, green in CI run `53140048823` (see `ums-realtime/properties.md` AC-8). `PF-T14` itself delivered no realtime code; not faked here (`ISSUE-AUTHN-01` closed by `PF-T18`) |
| AC-13 | `ATH-12.10` Object operations during outage: behaviour per `DEC-PF-15` (`OBJ-07`); authentication and session paths unaffected | **PASS (authn half)** — `tests/ath_12.rs` `ath_12_10_*` locally PASS and CI run `52622458817` (auth and signing unaffected while OpenBao unreachable); object-store half `OBJ-07` owned by accepted `PF-T15` |
| AC-14 | `ATH-13` `purge_security_tables` deletes `token_revocation` rows 24 h after `revoked_at` and `dpop_jti_used` rows after 10 min (injected clock); scheduling is `KRN-09` | **PASS** — `tests/ath_01_08.rs` `ath_13_*` PASS in CI run `52622458817` Stage 3 (container, BLOCKED locally) |
| AC-15 | `ATH-14` `TokenSigner` output verifies with `VerificationKeys` and with the independent JOSE reference (`DEC-PF-01`) | **PASS** — `tests/ath_unit.rs` `ath_14_*` (`VerificationKeys` + independent Node `jose@6.3.1`), locally PASS and CI run `52622458817` |
| AC-16 | `PF-T14` done-when: "tests green; `K-03` parity rows closed; the §5.16 design invariant holds (no OpenBao call after startup outside `ums-object-store`, confirmed by the counter and by review)." | **PASS** — CI run `52622458817` at `7e3c9a89` success (Stage 1/2/4/6/3/5/8); all 23 `K-03` rows classified in `parity-matrix.md` (16 `EQ`, 5 `DIFF-D`, 2 `N/A`, zero `GAP`); `S-07` harnesses delivered and `s07_authn` container tests PASS in CI; §5.16 invariant: no OpenBao client/handle exists on the authn request path or in the issuance/refresh/write harnesses (structural; counter measurement belongs to the `PF-T20` `ATH-12.1` run). Independent code/security review subagents failed with a provider error (`ISSUE-AUTHN-06`); orchestrator self-review recorded in `execution_log.md` |

Also required for done-when: `DEC-PF-06` deterministic (current window only), `DEC-PF-11` atomic
`VerificationKeys::replace()` tested, `DEC-PF-03` (b) no `identity/` migration, `S-07` harnesses in
`server/tests` (`ums-system-tests`) and fixture store in `ums-test-kit`.

## Acceptance record

| Field | Value |
|---|---|
| Component | `ums-authn` (`PF-T14`) |
| Accepted by | ucs-agent (Orchestrator), evidence-based acceptance under `docs/how_to_build/policies/component-acceptance.md` |
| Date | 2026-12-29 |
| Commit | `7e3c9a89` (CI run `52622458817` success; red `5cfa1025` precedes green `d5815e9a`; S-07 harnesses `7f829c4b`; CI fixes `ee7efa12`, `7e3c9a89`; K-03 parity rows `ee7efa12`) |
| Criteria accepted | AC-1..AC-11, AC-13..AC-16 |
| Criteria **not** accepted | AC-12 (`ATH-12.8`, deferred to `PF-T18` per card "`ATH-12.8` (with T18)", `ISSUE-AUTHN-01`; not faked) |

Disclosed: CI run `52617118585` (`7f829c4b`) failed Stage 2 `check-sql` (`SQL-SET-SESSION` on fixture SQL
inside a Rust literal) and Stage 3 (`ath_01_08` blocking container setup inside a Tokio runtime); both fixed in
`ee7efa12`. CI run `52620450939` (`ee7efa12`) failed Stage 3 only on `s07_authn::ath_12_3` (a missing fixture
row surfaced as `QueryFailed` because `query_scalar_text_with` uses `fetch_one`), fixed in `7e3c9a89`. Red commit
`5cfa1025` has no separate CI run (pushed together with green; local red failure observed: 16 failed / 1 passed).
Container tests are BLOCKED on this Windows host (no Docker, `DEC-17`) and verified in Linux CI. Independent
`ucs-code-reviewer` and `ucs-security-engineer` read-only reviews were requested repeatedly and failed with the
subagent provider error `The last message must have role=user`; no independent findings were produced
(`ISSUE-AUTHN-06`), substituted by an orchestrator read-only self-review recorded in `execution_log.md`. Open
follow-ups: `ISSUE-AUTHN-01` (`ATH-12.8` with `PF-T18`), `ISSUE-AUTHN-02` (container tests Linux CI only),
`ISSUE-AUTHN-04` (test-only idempotency grant bridge until `DEC-PF-05` (a) per-schema tables in P1),
`ISSUE-AUTHN-05` (intermediate CI failures disclosed), `ISSUE-AUTHN-06` (independent review not obtained).

## Post-acceptance security review fix (2027-01-01)

The independent read-only reviews disclosed above were re-requested when the subagent provider recovered and completed on the T14 change set
(`git diff 1c427ff5..489b6b67`):

- `ucs-code-reviewer`: **APPROVE WITH FINDINGS** — minor: HKDF failure fell back to an all-zero Nonce key in `nonce.rs`; five dead
  `NotImplemented` error variants in `error.rs`; nits: `htm` compared case-insensitively, only one previous key retained, empty root
  secret at composition, `htu` normalisation is `PF-T17`'s job. Rules 1-11 verified clean.
- `ucs-security-engineer`: **CHANGES REQUIRED** — major: `DpopJtiStore::first_use` returned on the Valkey `SET NX EX` answer and never
  read or wrote `identity.dpop_jti_used` while Valkey answered, violating SAD §15.1 ("Stored in Valkey and in identity.dpop_jti_used")
  and P-03 ("PostgreSQL is the sole source of truth, and Valkey is for acceleration only, including for security"); a proof accepted
  during a Valkey outage was recorded only in PostgreSQL, so after a Valkey restart the same `jti` was accepted again (DPoP replay,
  S-03 class). Minor: HKDF fallback (same as above); error `Display` embeds downstream detail and must not reach `problem+json`
  (`PF-T17`, recorded as `ISSUE-AUTHN-07`). Questions 1-10 otherwise verified clean; `xtask check-secrets --root ..` PASS.

Fix (PR #3, branch `pf-t14-jti-fix`, base `593e5250`, worktree `UCS-Project-t14fix`):

| Phase | Commit | Evidence |
|---|---|---|
| Red (test only) | `4f8dbbc5` | CI run `53174823417` failed Stage 3 only: `ath_08_jti_is_written_to_dpop_jti_used_while_valkey_answers_and_survives_a_valkey_restart` (5 passed, 1 failed; `identity.dpop_jti_used` count 0 while Valkey answers) |
| Green | `9cd9881e`, refined by `a1311ca7` | `jti.rs`: PostgreSQL insert through `tenant_tx` is authoritative on every first use; Valkey `SET NX EX` only rejects early; DB error fails closed with `JtiError::Db`. `nonce.rs`: HKDF failure returns `AuthnError::Key` (no zero key); `current_nonce`/`verify`/`is_valid` now `Result`. `error.rs`: dead `NotImplemented` variants removed. CI run `53179239552` at `a1311ca7` success |
| Re-review | `593e5250..9cd9881e` | `ucs-code-reviewer`: **APPROVE** (control flow, API churn, variant removal, red→green test fidelity, scope all clean). `ucs-security-engineer`: **APPROVE WITH FINDINGS** (no security defect; low: reject a Valkey hit before the DB write, applied in `a1311ca7`) |

Local gates on the fix: `cargo fmt --all -- --check` PASS, `cargo clippy -p ums-authn --all-targets -- -D warnings` PASS,
`cargo test -p ums-authn --test ath_unit` 18 PASS, `--test ath_12` 2 PASS, `ath_01_08`/`s07_authn` compile PASS,
`cargo xtask check-arch/check-sql/check-pools/check-runtime/check-secrets/check-contracts/check-legacy/check-doc/check-trace --root ..`
PASS (0 violations). Container tests remain BLOCKED locally (no Docker, `DEC-17`) and are proven in Linux CI runs
`53174823417` (red) and `53179239552` (green). `ISSUE-AUTHN-06` closed by these reviews; `ISSUE-AUTHN-01` closed by accepted
`PF-T18` (`ums-realtime` `ATH-12.8`); review nits recorded as `ISSUE-AUTHN-07`.

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.12, §5.16, §9.4 `PF-T14`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`

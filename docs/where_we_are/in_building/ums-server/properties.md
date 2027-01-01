# ums-server — Middleware and concurrency quota

| Field | Value |
|---|---|
| Component ID | `ums-server` |
| Name | `ums-server` — the §5.14 middleware stack: Correlation-ID, body limits, panic capture, concurrency quota, authentication, tenant, rate limit, `Idempotency-Key`, timeout (`PF-T17`) |
| Parent General plan | `what_to_build/General_plans/rising_up/rising_up.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.14, §5.15, §11.1 `PF-T17` |
| Status lane | `in_building` |
| Status | `active` |
| Owner | WS-5 / Runtime lead |

## Purpose

Provide the `PF-T17` capability of SAD v3.2 §5.2 (the second line of defence behind Nginx), §7.1 (concurrency
and overload), §11.1–§11.3 (problem+json, rate limits, headers) and §15.1 (authentication context): one stack of
nine `tower`/`axum` layers applied in the fixed §5.14 order, plus the exam and upload route-group
classification read from `ums-config`. The stack is built by `ums_server::middleware::stack` and wrapped around
the `api` role router; the composition root itself stays `PF-T19`.

## Scope and boundaries

- **In scope:** `PF-T17`: the nine layers in the §5.14 order (1 Correlation-ID, 2 body size limit
  1 MB/256 KB/25 MB, 3 panic capture → 500 + `ucs_captured_panics_total`, 4 concurrency quota 512 in-flight
  with 256 reserved for the exam group per `DEC-PF-16`/ADR-52, 5 authentication through `ums-authn::authenticate`,
  6 tenant from the verified token, 7 rate limit through `ums-cache::RateLimiter`, 8 `Idempotency-Key` mandatory
  for `POST`/`PATCH`/`DELETE`, 9 request timeout); exam and upload route groups from `ums-config`
  (`RouteGroups`); `problem+json` rejections with the correlation id; `KRN-04`, `KRN-05`, `KRN-06`, `KRN-08`,
  `IDM-07`; the platform half of `KRN-07` (`S-09`, `DEC-13`).
- **Out of scope (and who owns it):** role wiring, readiness, graceful shutdown, `compose.rs`/`ModuleRegistration`
  (`PF-T19`); the idempotency claim/replay store, `Idempotency-Replayed` and `DUPLICATE` headers and the canonical
  payload hash (`ums-idempotency` `PF-T10`; the middleware only enforces the header, `IDM-07`); the `/metrics`
  route body (`ums-observability`, `PF-T03`); the metric-name registry — `metrics.rs` is not modified; the rate
  limiter itself (`ums-cache`, `PF-T09`, not modified); token verification, Nonce and `jti` (`ums-authn`,
  `PF-T14`); the realtime WS gateway (`ums-realtime`, `PF-T18`, not modified); the error-code registry
  (`contracts/errors/error-codes.json`, ISSUE-PF17-01).

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T03` | plan dependency (`T17 -> T03`); `ums_observability::metrics::Metrics::inc_captured_panics`, `resolve_correlation_id`, `ums_problem::Problem` | `ums-problem`/`ums-observability` accepted |
| `PF-T05` | plan dependency (`T17 -> T05`); public ids (not used by the stack yet) | accepted |
| `PF-T09` | plan dependency (`T17 -> T09`); `ums_cache::RateLimiter::check_exempt` | `ums-cache` accepted |
| `PF-T10` | plan dependency (`T17 -> T10`); `ums_idempotency::IdemKey` (`IDM-07` accepts the header) | `ums-idempotency` accepted |
| `PF-T14` | plan dependency (`T17 -> T14`); `ums_authn::authenticate`, `AuthnDeps`, `RequestParts` | `ums-authn` accepted |
| `DEC-PF-16` / ADR-52 | quota before authentication; 512 in-flight, 256 reserved for the exam group | `plan.md` §4 decisions; `adr/ADR-52-middleware-quota-before-authentication.md` |
| `DEC-13` | `search_path` pinning of `SECURITY DEFINER` functions (`KRN-07`) | `plan.md` §4 decisions; `server/xtask/sql-policy.toml` |
| `DEC-PF-10` / ADR-47 | canonical metric names (`ucs_captured_panics_total`) | `ums-observability` |
| `SAD v3.2 §5.2, §7.1, §7.3, §7.5, §11.1, §11.2, §11.3, §12.4, §13.3, §15.1` | requirement / architecture | `docs/what_to_build/SAD/SAD_v3.2.md` |
| `server/crates/platform/config` | `RouteGroups` (exam/upload prefixes) | `server/crates/platform/config/src/routes.rs` |

## Expected behaviour

- Every request leaves with an `x-correlation-id` response header: a valid incoming ULID is reused, anything
  else is replaced by a generated ULID, and middleware rejections carry the same id in `instance` and
  `correlation_id`.
- A body over the route-group limit is refused with `413` `application/problem+json` before authentication runs;
  the limits are 1 MB for `/api` and `/sync`, 256 KB for `/bff`, 25 MB for the configured upload prefixes.
- A panicking handler returns `500` `problem+json` without the panic text, increments
  `ucs_captured_panics_total`, and the process keeps serving.
- When 256 non-exam requests are in flight the 257th gets `503` with `Retry-After: 1`, while an exam-group route
  is still served (its own 256 permits).
- An unauthenticated request is refused `401` by layer 5 and consumes nothing from the rate limit of layer 7;
  an authenticated request over the limit gets `429` with `Retry-After`.
- A `POST`, `PATCH` or `DELETE` without a valid `Idempotency-Key` is refused `400` `problem+json`.
- The tenant scope of a request is the tenant of the verified access token; no client header can set it.
- A handler that outlives the request timeout gets `503` with `Retry-After` and is cancelled.

## Acceptance criteria

From plan §5.14 and task card `PF-T17` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `KRN-04` Quota: 257 concurrent requests on a non-exam route; the last gets 503 + `Retry-After` while an exam route is still served | `krn_04_257th_non_exam_request_gets_503_while_an_exam_route_is_still_served` — pending |
| AC-2 | `KRN-05` A panic in a test handler returns 500 and increments the metric; the process survives | `krn_05_a_handler_panic_returns_500_increments_the_metric_and_the_process_survives` — pending |
| AC-3 | `KRN-06` Middleware order: an unauthenticated request consumes nothing from the user's rate limit | `krn_06_an_unauthenticated_request_consumes_nothing_from_the_rate_limit` — pending |
| AC-4 | `KRN-07` `S-09` (platform part): RLS bypass attempt, `search_path` hijack (temp table shadowing a real table, then calling a `SECURITY DEFINER` function), and session-level `SET` are all rejected, and CI checks pass | `krn_07_s09_rls_bypass_search_path_hijack_and_session_set_are_rejected` (container, CI) + `cargo xtask check-sql`/`check-runtime`/`check-arch` — pending |
| AC-5 | `KRN-08` A body over the limit is rejected with 413 `problem+json` | `krn_08_a_body_over_the_limit_is_rejected_with_413_problem_json` — pending |
| AC-6 | `IDM-07` `POST`, `PATCH`, or `DELETE` without `Idempotency-Key` is rejected with `problem+json` by middleware | `idm_07_a_write_without_an_idempotency_key_is_rejected_with_problem_json` — pending |
| AC-7 | `PF-T17` steps: `tower` layers in the §5.14 order; exam-group classification from configuration; panic capture | `stack()` layer order + `RouteGroups` (`ums-config`) + `krn_04`/`krn_06`/`krn_08` ordering assertions — pending |
| AC-8 | `PF-T17` done-when: "tests green including `KRN-07` (`DEC-13` is approved; no `STOP-B` path remains for it)." | pending |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.14, §5.15, §9.4 `PF-T17`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`

# ums-server — Issues

> **Class:** Record · **Canonical rules:** `docs/how_to_build/policies/component-records.md`,
> `docs/how_to_build/workflows/issue-handling.md`.

Global issue status is owned by `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md`.

## Open

### ISSUE-PF17-01 — The `500` internal-error refusal has no registered error code

| Field | Value |
|---|---|
| ID | `ISSUE-PF17-01` |
| Severity | `Low` |
| Status | `OPEN` |
| Impact | `DEC-PF-19` registered `KERNEL-001..005` for the `400`, `413`, `429`, `503` and `504` refusals (each now carries its code and Arabic `title_ar` in the `problem+json` body). The `500` returned by the panic-capture layer is still `ums_problem::Problem::internal`, which carries `"code": ""`; a client switching on `code` cannot separate a captured panic from another internal failure. |
| Evidence | `contracts/errors/error-codes.json` (`KERNEL-001..005`, no `500` code); `server/bin/ums-server/src/middleware/problem.rs` (`response` returns `Problem::internal` for `500`); `krn_middleware.rs` asserts the empty code |
| Root cause | `DEC-PF-19` assigned five codes and none for `500`; no further code is invented (`DR-01`). |
| Master Tracker row | — (residual of the closed registry gap) |

**Resolution:** an owner decision assigns a `5xx` kernel code (number and Arabic `title_ar`), `cargo xtask gen` regenerates the registry, and `problem::response` maps it.
**Reopen condition:** an error-registry decision covers the `500` refusal.

### ISSUE-PF17-02 — Upload route prefixes are working defaults (`DEC-PF-20`)

| Field | Value |
|---|---|
| ID | `ISSUE-PF17-02` |
| Severity | `Medium` |
| Status | `OPEN` |
| Impact | SAD v3.2 §5.2 fixes the sizes (1 MB `/api` and `/sync`, 256 KB `/bff`, 25 MB upload) but no source names an upload path. `DEC-PF-20` fixes the working defaults `/api/v1/files/` and `/bff/v1/files/` (`UCS_UPLOAD_ROUTE_PREFIXES`), so an upload route added under a different prefix would get the 1 MB limit until the list is configured. |
| Evidence | `server/crates/platform/config/src/routes.rs` (`DEFAULT_UPLOAD_PREFIXES`); `DEC-PF-20`; `docs/what_to_build/SAD/SAD_v3.2.md:430,1237`; `contracts/openapi/*.json` path objects are empty |
| Root cause | The files/payment upload contracts do not exist yet (PF has no business endpoint, `NI-02`). |
| Master Tracker row | — (PF scope note) |

**Resolution:** when the files or payment-notification upload route lands, confirm the prefix in `DEFAULT_UPLOAD_PREFIXES` (or through `UMS_UPLOAD_ROUTE_PREFIXES`) and add it to `krn_08`.
**Reopen condition:** the files/payment contract names an upload path.

### ISSUE-PF17-04 — The `KRN-07` container half is BLOCKED on this host (no Docker)

| Field | Value |
|---|---|
| ID | `ISSUE-PF17-04` |
| Severity | `Medium` |
| Status | `OPEN` |
| Impact | `krn_07_s09_rls_bypass_search_path_hijack_and_session_set_are_rejected` needs PostgreSQL 17 through `ums-test-kit`; Docker is not installed on the development host, so the test compiles and is NOT RUN locally. It is the evidence for `KRN-07`/`S-09`, so `PF-T17` cannot be closed from local evidence alone. |
| Evidence | `docker` not found on the host; `server/bin/ums-server/tests/krn_07_s09.rs`; `DEC-17` (Linux CI with Docker is the reference) |
| Root cause | Host environment: no Docker (`DEC-17`). |
| Master Tracker row | — |

**Resolution:** CI stage 5 runs `cargo test -p ums-server` on `ubuntu-latest` with Docker; attach the run id to the evidence record.
**Reopen condition:** the CI run for the green commit is red or missing.

### ISSUE-PF17-05 — The stack is not wired into the `api` role yet

| Field | Value |
|---|---|
| ID | `ISSUE-PF17-05` |
| Severity | `Low` |
| Status | `OPEN` |
| Impact | `ums_server::middleware::stack` exists and is proven through the in-process test harness only. No role starts a listener and the binary still exits `78` for every role, so nothing in a running process applies the middleware or serves `/health`, `/readiness` or `/metrics` through it. |
| Evidence | `server/bin/ums-server/src/roles/mod.rs` (all roles `NotImplemented`); `server/bin/ums-server/src/middleware/stack.rs` |
| Root cause | Plan §5.15 puts the composition root, roles and readiness in `PF-T19`. |
| Master Tracker row | — |

**Resolution:** `PF-T19` calls `stack()` from the `api` role with the loaded keys, limiter and metrics; `SRV-02`/`SRV-03` then prove the wiring.
**Reopen condition:** — (planned scope).

### ISSUE-PF17-06 — Idempotency replay headers and the payload hash are not part of `IDM-07`

| Field | Value |
|---|---|
| ID | `ISSUE-PF17-06` |
| Severity | `Medium` |
| Status | `OPEN` |
| Impact | Layer 8 enforces the `Idempotency-Key` header (`IDM-07`: 400 `problem+json` for `POST`/`PATCH`/`DELETE`) and publishes the validated key to the handler (`Idempotency` extension). The canonical payload hash, the claim/replay around the handler, and the `Idempotency-Replayed`/`DUPLICATE` response markers (`K10-T02.1`, `K10-HTTP.1`, `LEG-idempotency.adapter.1/2`) need the database claim of `ums-idempotency` and therefore the composition root; they cannot be proven before `PF-T19`. |
| Evidence | `server/bin/ums-server/src/middleware/idempotency.rs`; `server/crates/platform/idempotency/src/types.rs` (`Claim`, `StoredResponse`); `docs/where_we_are/others/engineering_records/phase-pf/parity-matrix.md` (`K10-T02.1`, `K10-HTTP.1`) |
| Root cause | The replay path is a handler-level transaction (`tenant_tx` + idempotency claim + outbox), wired in `PF-T19` and the first write command. |
| Master Tracker row | — |

**Resolution:** `PF-T19`/the first write route claims the key with the canonical request hash inside `tenant_tx` and the middleware replays the stored response with the recorded headers; `K10-HTTP.1` and `K10-T02.1` then map to a Rust test.
**Reopen condition:** — (planned scope).

### ISSUE-PF17-07 — The `/sync/v1` delivery rate-limit exemption has no configured path

| Field | Value |
|---|---|
| ID | `ISSUE-PF17-07` |
| Severity | `Low` |
| Status | `OPEN` |
| Impact | SAD v3.2 §11.2 always allows the `/sync/v1` delivery and return-event path and consumes nothing from the 12/min limit. No contract names that path, so `MiddlewareSettings::rate_limit_exempt_prefixes` defaults to an empty list and the layer passes `exempt = false` (the limiter's `check_exempt` stays honest). Until configured, a delivery request counts against the sync limit. |
| Evidence | `server/bin/ums-server/src/middleware/rate_limit.rs`; `server/crates/platform/cache/src/rate_limit.rs:331-346`; SAD v3.2 §11.2 |
| Root cause | The sync gateway contract is P4 (`/sync/v1` endpoints are not in `contracts/openapi/sync-v1.json` yet). |
| Master Tracker row | — |

**Resolution:** set `rate_limit_exempt_prefixes` from the sync contract when it lands and add a test that a delivery request is allowed after the limit is exhausted.
**Reopen condition:** the sync contract names the delivery and return-event path.

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| `ISSUE-PF17-01` (registry gap) | Middleware error codes were absent from the registry | `DEC-PF-19`: `KERNEL-001..005` registered and regenerated | `contracts/errors/error-codes.json`; `problem::tests::each_middleware_status_maps_to_its_registered_kernel_code`; `KERNEL-001..005` asserted in `krn_middleware.rs`. The `500` residual is tracked above as the reopened `ISSUE-PF17-01` | `9a8ef8c8` (codes), green commit (mapping) | 2027-01-01 |
| `ISSUE-PF17-03` | Request-timeout value and status | `DEC-PF-21`: 45 s (`UMS_REQUEST_TIMEOUT_MS`, max 75 000), `504` `KERNEL-005` | `server/crates/platform/config/src/middleware.rs`; `middleware::timeout`; `a_handler_that_exceeds_the_request_timeout_gets_504_with_the_timeout_code` | green commit | 2027-01-01 |

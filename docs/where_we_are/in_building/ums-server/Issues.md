# ums-server — Issues

> **Class:** Record · **Canonical rules:** `docs/how_to_build/policies/component-records.md`,
> `docs/how_to_build/workflows/issue-handling.md`.

Global issue status is owned by `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md`.

## Open

### ISSUE-PF17-01 — Platform middleware error codes are not in the error registry

| Field | Value |
|---|---|
| ID | `ISSUE-PF17-01` |
| Severity | `Medium` |
| Status | `OPEN` |
| Impact | `contracts/errors/error-codes.json` still holds only the `EXAM-012` format exemplar, so the middleware rejections (`400` missing `Idempotency-Key`, `413` body too large, `429` rate limited, `503` quota/timeout, `500` internal) carry `"code": ""` in the `problem+json` body, exactly as `ums_problem::Problem::internal` already does. A client that switches on `code` cannot tell the `503` causes apart. |
| Evidence | `contracts/errors/error-codes.json` (`codes` has one entry); `server/bin/ums-server/src/middleware/problem.rs`; `server/crates/platform/problem/src/lib.rs:188-204` |
| Root cause | The registry has no assigned platform code; assigning one needs a code number and an Arabic `title_ar` (registry rule 4), which is an owner/contract decision (`DR-01`: no code is invented). |
| Master Tracker row | `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` (to be added with the other registry gaps ISSUE-KRN-02, ISSUE-IDEM-01, ISSUE-AUDIT-04) |

**Resolution:** register the platform/idempotency codes in `contracts/errors/error-codes.json`, run `cargo xtask gen`, and map them in the middleware `problem` helper; prove it with a test asserting the `code` of each rejection.
**Reopen condition:** the error-registry task (PF-T17/P1) assigns the codes.

### ISSUE-PF17-02 — The SAD fixes no upload route path for the 25 MB body limit

| Field | Value |
|---|---|
| ID | `ISSUE-PF17-02` |
| Severity | `Medium` |
| Status | `OPEN` |
| Impact | SAD v3.2 §5.2 fixes the sizes (1 MB `/api` and `/sync`, 256 KB `/bff`, 25 MB upload) but no source names an upload path. The upload group is therefore configuration (`ums_config::routes::RouteGroups`, `UCS_UPLOAD_ROUTE_PREFIXES`) with the placeholder default `/api/v1/files`; an upload route added under a different prefix would get the 1 MB limit until the list is configured. |
| Evidence | `server/crates/platform/config/src/routes.rs` (`DEFAULT_UPLOAD_PREFIXES`); `docs/what_to_build/SAD/SAD_v3.2.md:430,1237`; `contracts/openapi/*.json` path objects are empty |
| Root cause | The files/payment upload contracts do not exist yet (PF has no business endpoint, `NI-02`). |
| Master Tracker row | — (PF scope note) |

**Resolution:** when the files or payment-notification upload route lands, set the confirmed prefix in `DEFAULT_UPLOAD_PREFIXES` (or through `UCS_UPLOAD_ROUTE_PREFIXES`) and add it to `krn_08`.
**Reopen condition:** the files/payment contract names an upload path.

### ISSUE-PF17-03 — Request-timeout value and status are not fixed by a source

| Field | Value |
|---|---|
| ID | `ISSUE-PF17-03` |
| Severity | `Low` |
| Status | `OPEN` |
| Impact | Plan §5.14 layer 9 requires a request timeout but neither the SAD nor the plan states a value or a status. The stack uses 30 s (the maximum configurable `statement_timeout` of SAD §13.3, so a request never outlives its database work) and answers `503` with `Retry-After: 1` (the SAD §12 overload shape) rather than `408`/`504`. A different owner choice changes one constant and one status. |
| Evidence | `server/bin/ums-server/src/middleware/mod.rs` (`DEFAULT_REQUEST_TIMEOUT`), `server/bin/ums-server/src/middleware/timeout.rs`; `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.14 (no number); SAD v3.2 §13.3, §12 |
| Root cause | Not established — no source decides it. |
| Master Tracker row | — |

**Resolution:** the owner confirms the timeout value and the status (or an ADR records them); adjust `DEFAULT_REQUEST_TIMEOUT` and the timeout layer, and `a_handler_that_exceeds_the_request_timeout_gets_503_with_retry_after`.
**Reopen condition:** owner decision.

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
| — | — | — | — | — | — |

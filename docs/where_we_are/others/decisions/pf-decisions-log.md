# PF Decisions Log — owner decision sessions 2026-12-18 and 2026-12-19

- **Source:** owner-approved resolutions to the open items in
  `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` (§2.1, §2.2, §2.3, §16, Appendix D).
- **Dates recorded:** 2026-12-18; updated 2026-12-19.
- **Owner / approving authority:** Product Owner (Ramez, `cyborg1101`).
- **Scope:** PF (`EP-PF` / `TTP-PF`) entry conditions, inherited decisions, conflicts and
  `DEC-PF-01..16`. It does not change the BRD or SAD product scope; the 2026-12-19 session also
  records the owner's signature of the SAD change request `CR-02`, the written Phase 1 scope
  decision (`EN-04`; separate record
  `docs/where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md`) and the signature of
  the PF plan v1.5 (`SIG-EP-PF`, `EN-07`). Both signatures were written on the owner's behalf
  under the owner's explicit instruction of 2026-12-19.
- **Status vocabulary:** `APPROVED` (owner decision in writing), `[O]` (still open), `RESOLVED`
  (conflict closed by an owner decision). Implementation and verification remain separate states.

## 1. Entry conditions and inherited decisions

| ID | Decision | Accepted value | Status | Date | Owner |
|---|---|---|---|---|---|
| `EN-02` | `CF-01` / `SAD-OI-13`: BRD signature | BRD is signed and approved by the Product Owner on 2026-09-28; the owner confirmed the signed SAD and BRD complete the signing picture (2026-12-18). SAD `§0.6` item 9 and `SAD-OI-13` are closed in the SAD. No separate signed CR file was created. | `RESOLVED` (Met in writing) | 2026-12-18 | Product Owner |
| `EN-03` | `SAD-OI-19`: team readiness | Owner written decision: the team is fully ready («الفريق جاهز تماما»). `SAD-OI-19` is closed in the SAD; `EN-03` is met. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-11` | Idempotency key TTL | 24 hours (SAD §11.1; replaces legacy 48 h). | `APPROVED` | 2026-12-18 | Product Owner |
| `ADR-0001` | Timer recurrence semantics | Option A: keep the current replay-all behaviour (`publish_due_jobs` advances `due_at` by one interval). No code or schema change. | `APPROVED` | 2026-12-18 | Product Owner |

## 2. Conflicts resolved

| ID | Decision | Accepted value | Status | Date | Owner |
|---|---|---|---|---|---|
| `CF-PF-11` | Where per-aggregate ordering fields travel relative to the eight-field Envelope | Add nullable `aggregate_id` and `aggregate_seq` fields to the Envelope in a new `schema_version`, and update `contracts/events/envelope.schema.json` through the contract change path. The schema change and regenerated Rust types are implemented in `PF-T12`; until then the eight fields of SAD §17.3 remain the live schema. | `RESOLVED` (design decision) | 2026-12-18 | Product Owner |
| `CF-PF-12` | ADR number allocation | Sequential allocation after `ADR-38`; update `docs/how_to_build/policies/adr-process.md` and its index. Exclude the consumed numbers (`ADR-13`, `ADR-14`, `ADR-18`, `ADR-19`, `ADR-26`, `ADR-27`) and the reserved `ADR-35`. New PF ADR files stay `Proposed` until the owner approves them. | `RESOLVED` (process defined) | 2026-12-18 | Product Owner |
| `CR-02` | SAD change request: withdrawing MinIO and KES and selecting the alternative (`SAD-OI-23`) | Signed by the Product Owner on 2026-12-19 (Path A): MinIO and KES withdrawn; SeaweedFS adopted for PF development/test and as the primary `SAD-OI-23` candidate; Ceph RGW is the production WORM fallback; Garage is not chosen. `SAD-OI-23` remains open for production/WORM validation. | `RESOLVED` (CR-02 signed) | 2026-12-19 | Product Owner |

## 3. PF decision register (`DEC-PF-01..16`)

| ID | Decision | Accepted value | Status | Date | Owner |
|---|---|---|---|---|---|
| `DEC-PF-01` | JOSE / COSE / CBOR libraries and independent reference | `ciborium` + `coset` for COSE/CBOR. JOSE: Rust verify-only library with `alg=ES256` pinned, no `jku`/`x5u`, manual claims validation (`jsonwebtoken` / `josekit` pinned, or RustCrypto `p256`). Independent reference: RFC vectors plus Node `jose`, Python `cryptography`, and `pycose`, recorded in `ums-test-kit`. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-PF-02` | Rust Valkey client | `redis` crate 1.8.x (latest stable 1.8.5; pin `1.8`, do not use `2.0.0-rc`), with features `tokio-comp`, `aio`, `sentinel`, and `connection-manager`. Covers Sentinel (`sentinel`), async Pub/Sub (separate connection), `SET NX EX` (`SetOptions`), and reconnection via `connection-manager`; the Pub/Sub connection needs an explicit reconnect loop in `RevocationPulse`. BSD-3-Clause. Add `tokio-rustls-comp` only if TLS is enforced on Valkey connections. | `APPROVED` | 2026-12-19 | Product Owner |
| `DEC-PF-03` | Location of the identity security tables required by `ums-authn` | Option (b): test fixtures now; the real identity security tables (`token_revocation`, `dpop_jti_used`, `signing_key_ref`) are created in P1. PF creates no `identity/` migration. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-PF-04` | Consumer backoff schedule | Base 1 s, exponential ×2, jitter ±30%, cap 5 min applied after jitter, DLQ after 10 attempts (SAD §17.5 E-11). `BackoffPolicy` remains configurable. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-PF-05` | Idempotency table placement | Option (a): one idempotency table per schema (`{module}.idempotency_key`), template in `ums-idempotency`; Kernel copy first. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-PF-06` | Previous Nonce window | Option (a): current window only. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-PF-07` | S3 client crate | `aws-sdk-s3`. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-PF-08` | SBOM tool and CI image registry | CycloneDX: `cargo-cyclonedx` for Rust and `cyclonedx-npm`/`cyclonedx-pnpm` for JavaScript. GHCR is the temporary CI registry only; this is explicitly not a decision on `SAD-OI-26`. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-PF-09` | S3-compatible container for development and test | **Path A (owner approved 2026-12-19):** `CR-02` is signed. SeaweedFS is the S3-compatible container for PF development and test (`PF-T02`, `PF-T15`, `PF-T20`) and the primary candidate for `SAD-OI-23`. Ceph RGW is the production WORM fallback if the SeaweedFS Object Lock test fails; Garage is not chosen (AGPL-3.0; no bucket versioning or Object Lock); MinIO remains withdrawn. `SAD-OI-23` remains open for production/WORM validation and the final product decision. | `APPROVED` (conflict resolved by signed `CR-02`) | 2026-12-19 | Product Owner |
| `DEC-PF-10` | Metric names | Prometheus metric names use the `ucs_` prefix, owned by one constants module. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-PF-11` | Signing/ticket key rotation propagation | PF provides an atomic `VerificationKeys::replace()` API with tests. The propagation trigger is deferred to P1 with Identity rotation. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-PF-12` | Audit chainer lease | Lease in `kernel.leader_lease` via the `app_kernel` scheduler pool; `chain_pending()` is called on the `app_audit_chainer` pool. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-PF-13` | Failpoint mechanism | Cargo feature flag `failpoints`, enabled in test builds only; no external library. CI checks that the release build does not include the feature. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-PF-14` | `S-07` schedule and load profile | Weekly `nightly.yml` plus manual `workflow_dispatch`. Load initial value remains `PENDING-CONFIRM` (e.g. 1 rps per `api` instance) until `SAD-OI-05` measurement. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-PF-15` | Object operations needing OpenBao Transit during an outage | Fail fast with a classified error mapped to 503 and `Retry-After`; no partial write; no effect on authentication or session paths. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-PF-16` | Middleware order: concurrency quota vs authentication | Quota before authentication (load shedding before crypto cost); 512 in-flight, 256 reserved for the exam group per §5.14. | `APPROVED` | 2026-12-18 | Product Owner |
| `DEC-PF-17` | Presigned URLs vs DEK encryption (`PF-T15`) | SAD §18.7 presigned uploads and SAD §15.4 DEK encryption conflict because a presigned URL bypasses the DEK envelope. Owner chose (2026-12-24): `presign_get`/`presign_put` are allowed **only** for buckets explicitly marked as not DEK-encrypted; encrypted buckets reject presign with a classified error. `OBJ-04` tests TTL expiry on an unencrypted bucket. | `APPROVED` | 2026-12-24 | Product Owner (answer to orchestrator question) |
| `DEC-PF-18` | Middleware route-group prefixes (`PF-T17`): where they are configured | Exam-group and upload route prefixes are a `ums-config` settings group read by `ums-server` from `Settings` (plan §5.14 "route prefixes from configuration"): `UMS_EXAM_ROUTE_PREFIXES`, default `/sync/v1,/bff/v1/exam/` (covers the unlock key `POST /bff/v1/exam/{id}/key`; the SAD's unnamed "delivery" route is assumed under `/sync/v1`), and `UMS_UPLOAD_ROUTE_PREFIXES` (see `DEC-PF-20`). Comma-separated, matched as path prefixes. Editing `ums-config` is approved; `ums-cache` and `metrics.rs` remain untouched. | `APPROVED` | 2027-01-01 | Product Owner (answer to orchestrator question) |
| `DEC-PF-19` | Error codes for the `PF-T17` middleware refusals | Register five codes in `contracts/errors/error-codes.json` and regenerate `contracts/generated/rust/error_codes.rs` with `cargo xtask gen`: `KERNEL-001` 400 (Idempotency-Key missing or invalid), `KERNEL-002` 413 (request body over the size limit), `KERNEL-003` 429 (rate limit exceeded), `KERNEL-004` 503 (concurrency quota full), `KERNEL-005` 504 (request timeout). Each is `binding: assigned` with `http_status` and an Arabic `title_ar` (NFR-USE-005). `EXAM-012` remains a format exemplar only and is never emitted. | `APPROVED` | 2027-01-01 | Product Owner (answer to orchestrator question) |
| `DEC-PF-20` | Upload route prefixes for the 25 MB limit (`PF-T17`) | Upload prefixes are configurable (`UMS_UPLOAD_ROUTE_PREFIXES`); default `/api/v1/files/` and `/bff/v1/files/`. Every other path takes the SAD §5.2/§11.1 limits (1 MB for `/api` and `/sync`, 256 KB for `/bff`). The SAD names no upload route; the default list is a working value to confirm against the real files endpoints when they exist (recorded as a `PF-T17` ISSUE). | `APPROVED` | 2027-01-01 | Product Owner (answer to orchestrator question) |
| `DEC-PF-21` | Request timeout value and response (`PF-T17`, plan §5.14 layer 9) | Request timeout defaults to 45 s (`UMS_REQUEST_TIMEOUT_MS`, default `45000`), below Nginx `proxy_read_timeout` 75 s. A timed-out request is cancelled (its transaction rolls back) and returns 504 `application/problem+json` with `KERNEL-005` and the Correlation-ID. One timeout for all groups in PF; no separate exam-group value (revisit with LT-01/LT-02). | `APPROVED` | 2027-01-01 | Product Owner (answer to orchestrator question) |

## 4. Entry conditions resolved 2026-12-19

| ID | Item | Accepted value | Status | Date | Owner |
|---|---|---|---|---|---|
| `EN-04` | `AD-01` (PF as a standalone phase) and the written Phase 1 scope decision required by Remediation §11.4 | `AD-01` approved; Phase 1 scope = PF §1.2/§1.3; `SAD-OI-13`/`SAD-OI-19` confirmed closed 2026-12-18; verification environment = Linux GitHub Actions `ubuntu-latest` with real container dependencies (`DEC-17`). Recorded in `docs/where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md`. | `RESOLVED` | 2026-12-19 | Product Owner (signed on the owner's behalf under explicit instruction) |
| `EN-07` | `SIG-EP-PF` signature on the PF plan | PF plan v1.5 approved and signed 2026-12-19 (Approval table in the plan). | `RESOLVED` | 2026-12-19 | Product Owner (signed on the owner's behalf under explicit instruction) |

**No PF entry condition or owner decision remains open after 2026-12-19.** `EN-01..EN-07` are all
recorded met. `SAD-OI-23` remains open for production/WORM validation and does not block PF
development/test on SeaweedFS; it is a launch-level item, not a PF entry condition.

## 5. Inherited decisions (plan §2.2) — indexed at `PF-T00` (2026-12-21)

Plan §9.5 names the PF successor decisions log (`[TBC]` at `PF-T00`): this file,
`docs/where_we_are/others/decisions/pf-decisions-log.md`, alongside the Phase 0 file
`docs/where_we_are/others/decisions/phase0-decisions-log.md`. The owner decisions behind the §2.2
inherited items are recorded in the Phase 0 log unless noted; this table indexes them so every §2.2
and §2.3 item has an entry in the PF successor log. Statuses were re-read at `PF-T00`; nothing below
changes a decision.

| ID | Decision | Accepted value (per plan §2.2) | Status | Date | Recorded in | Blocks |
|---|---|---|---|---|---|---|
| `DEC-05` | Technical tenant table | `tenancy.tenant` — already migrated (`V202612061035`) | `APPROVED` | not recorded | `phase0-decisions-log.md` | `PF-T16` |
| `DEC-07` | Pinned tool versions | PostgreSQL 17, PgBouncer 1.23.1, Rust 1.100.1 as pinned in the repository | `APPROVED` | 2026-12-16 | `phase0-decisions-log.md` | `PF-T02` |
| `DEC-08` | MAC width in the public identifier | `hmac8` = first 8 bytes (SAD AC-039) | `APPROVED` | 2026-12-16 | `phase0-decisions-log.md` | none (was `PF-T05`) |
| `DEC-09` | Envelope fields | The eight fields of SAD §17.3 (see `CF-PF-11` for the aggregate-ordering gap) | `APPROVED` | 2026-12-16 | `phase0-decisions-log.md` | none (was `PF-T12`) |
| `DEC-11` | Idempotency key TTL | 24 h (SAD §11.1; legacy 48 h) | `APPROVED` | 2026-12-18 | this log §1 and `phase0-decisions-log.md` | `PF-T10` (working value only) |
| `DEC-12` | DR-A7 enforcement mechanism | `cargo xtask check-runtime` (source gate; exit 53): DR-A6 `PgPool` in module crates, DR-A7 `tokio::spawn` in a function holding a transaction helper | `APPROVED` | 2026-12-16 | `phase0-decisions-log.md` | none (was `PF-T07`) |
| `DEC-13` | `search_path` in SECURITY DEFINER | `{schema}, public, pg_temp`; one recorded exception `messaging.outbox_unpublished_age` = `public, pg_temp`; policy in `server/xtask/sql-policy.toml`; SAD §12.2 text not amended (`CF-06`) | `APPROVED` | 2026-12-16 | `phase0-decisions-log.md` | none |
| `DEC-16` | MVP scope | Full SAD scope | `APPROVED` | not recorded | `phase0-decisions-log.md` | none |
| `DEC-17` | Verification environment | Linux: GitHub Actions `ubuntu-latest`; container tests are verified there | `APPROVED` | 2026-12-04 | `phase0-decisions-log.md` | `PF-T02`, `PF-T21` |
| `EC-03` | Repetition count N for concurrency tests | N = 20 (the Phase 0 evidence for E-08 was 20/20) | PF working value | — | PF plan §2.2 (Phase 0 evidence, `g0-exit-report.md` EC-03) | §7.5 |
| `ADR-0001` | Timer recurrence semantics (engineering ADR) | Option A: current behaviour kept — `publish_due_jobs` advances `due_at` by one interval (replay-all) | `APPROVED` | 2026-12-18 | this log §1 and `adr-0001-timer-recurrence-semantics.md` | `PF-T16` (`KRN-01`, `KRN-03`) |

**§2.2 status after `PF-T00`:** every item is `APPROVED` or a recorded PF working value; no inherited
decision remains `PENDING-CONFIRM`. §2.3 `DEC-PF-01..16` are all `APPROVED` (§3). ADR files
`ADR-39..ADR-52` were written at `PF-T00` on 2026-12-21 in
`docs/where_we_are/others/decisions/adr/`.

## Approval

| Role | Name | Signature | Date |
|---|---|---|---|
| Product Owner | Ramez | cyborg1101 | 2026-12-18 |
| Product Owner | Ramez | cyborg1101 | 2026-12-19 |

The 2026-12-19 signature covers the `CR-02`/`DEC-PF-02`/`DEC-PF-09` session and the two
activation acts of that date: `EN-04` (written Phase 1 scope decision,
`phase1-scope-decision-2026-12-19.md`) and `EN-07` (`SIG-EP-PF`, PF plan v1.5). Both were signed
on the Product Owner's behalf under the owner's explicit instruction of 2026-12-19.

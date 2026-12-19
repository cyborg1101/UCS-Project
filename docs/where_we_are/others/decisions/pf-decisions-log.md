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

## 4. Entry conditions resolved 2026-12-19

| ID | Item | Accepted value | Status | Date | Owner |
|---|---|---|---|---|---|
| `EN-04` | `AD-01` (PF as a standalone phase) and the written Phase 1 scope decision required by Remediation §11.4 | `AD-01` approved; Phase 1 scope = PF §1.2/§1.3; `SAD-OI-13`/`SAD-OI-19` confirmed closed 2026-12-18; verification environment = Linux GitHub Actions `ubuntu-latest` with real container dependencies (`DEC-17`). Recorded in `docs/where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md`. | `RESOLVED` | 2026-12-19 | Product Owner (signed on the owner's behalf under explicit instruction) |
| `EN-07` | `SIG-EP-PF` signature on the PF plan | PF plan v1.5 approved and signed 2026-12-19 (Approval table in the plan). | `RESOLVED` | 2026-12-19 | Product Owner (signed on the owner's behalf under explicit instruction) |

**No PF entry condition or owner decision remains open after 2026-12-19.** `EN-01..EN-07` are all
recorded met. `SAD-OI-23` remains open for production/WORM validation and does not block PF
development/test on SeaweedFS; it is a launch-level item, not a PF entry condition.

## Approval

| Role | Name | Signature | Date |
|---|---|---|---|
| Product Owner | Ramez | cyborg1101 | 2026-12-18 |
| Product Owner | Ramez | cyborg1101 | 2026-12-19 |

The 2026-12-19 signature covers the `CR-02`/`DEC-PF-02`/`DEC-PF-09` session and the two
activation acts of that date: `EN-04` (written Phase 1 scope decision,
`phase1-scope-decision-2026-12-19.md`) and `EN-07` (`SIG-EP-PF`, PF plan v1.5). Both were signed
on the Product Owner's behalf under the owner's explicit instruction of 2026-12-19.

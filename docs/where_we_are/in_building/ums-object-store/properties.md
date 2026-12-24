# ums-object-store — S3 interface, presigned URLs, DEK/KEK encryption and crypto-shredding

| Field | Value |
|---|---|
| Component ID | `ums-object-store` |
| Name | `ums-object-store` — S3 object storage adapter, OpenBao Transit key wrapping, presigned URLs and crypto-shredding |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.8, §9.4 `PF-T15` |
| Status lane | `in_building` |
| Status | `active` |
| Owner | WS-4 / Security lead |

## Purpose

Provide the `ums-object-store` capability of SAD v3.2 §15.4 and §25.2: an S3 interface only in code
(ADR-32), presigned URLs, DEK/KEK encryption with a per-tenant KEK in OpenBao Transit, and
crypto-shredding at tenant termination.

## Scope and boundaries

- **In scope:** `PF-T15` (`ObjectStore` trait, S3-compatible adapter using `aws-sdk-s3` per
  `DEC-PF-07`, `KeyWrapper` via OpenBao Transit, presigned get/put URLs, DEK/KEK encryption with
  per-tenant KEK, crypto-shredding semantics, P-05 `assert_outside_tx` on every operation, error
  classification for OpenBao outage per `DEC-PF-15`, `OBJ-01..OBJ-05` and `OBJ-07`; `OBJ-06` is
  optional and not required for acceptance).
- **Out of scope:** metadata tables/schema ownership outside this task; `PF-T11` audit `Anchorer`
  wiring (connected after `PF-T15`); HTTP upload/download routes (`PF-T19`/later modules); S3 product
  selection `SAD-OI-23` and WORM (`OUT-09`); bucket provisioning; per-tenant key administration UI.

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T03` | plan dependency (`T15 -> T03`) | `pf-t03-completion-2026-12-22.md`; `ums-config` OpenBao Transit/SecretSource |
| `PF-T04` | plan dependency (`T15 -> T04`) | `pf-m2-completion-2026-12-24.md`; `ums-crypto` `Dek`/`Sealed`/`aead_*` |
| `PF-T07` | plan dependency (`T15 -> T07`) | `ums-db::assert_outside_tx` P-05 guard; must land before T15 finish |
| `DEC-PF-07` | approved S3 client crate (`aws-sdk-s3`) | `pf-decisions-log.md`; `server/Cargo.toml` |
| `DEC-PF-09` | approved test container (SeaweedFS) | `pf-decisions-log.md`; `deploy/compose/compose.dev.yaml`; test-kit |
| `DEC-PF-15` | approved OpenBao outage behaviour (fail fast 503 + `Retry-After`, no partial write) | `pf-decisions-log.md` |
| SAD v3.2 §15.4, §25.2, §10.3 | requirement / architecture | `docs/what_to_build/SAD/SAD_v3.2.md` |

## Expected behaviour

- `put` then `get` with decryption returns the same content; the stored object does not contain the
  plaintext (`OBJ-01`); presigned URLs expire after their TTL (`OBJ-04`).
- A DEK is wrapped with the tenant's KEK in OpenBao Transit and unwrapped only for the same tenant;
  another tenant's KEK cannot unwrap this tenant's DEK (`OBJ-02`).
- Destroying the tenant KEK in OpenBao makes all its objects unreadable (crypto-shredding, `OBJ-03`).
- Every store operation calls `ums_db::assert_outside_tx` (P-05); `put` inside `tenant_tx` panics in
  test mode (`OBJ-05`).
- OpenBao down: wrap/unwrap fails fast with a classified error mapped to 503 + `Retry-After` per
  `DEC-PF-15`, and no partial object is written (`OBJ-07`).
- No product name appears in production code (S3-compatible interface only; grep check).

## Acceptance criteria

From the plan §5.8 and task card `PF-T15` (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `OBJ-01` `put` then `get` with decryption returns the same content; the stored object does not contain the plaintext | pending |
| AC-2 | `OBJ-02` Another tenant's KEK cannot unwrap this tenant's DEK | pending |
| AC-3 | `OBJ-03` Destroying the tenant KEK in OpenBao makes all its objects unreadable (crypto-shredding) | pending |
| AC-4 | `OBJ-04` A presigned URL expires after its TTL | pending |
| AC-5 | `OBJ-05` `put` inside `tenant_tx` panics in test mode (P-05) | pending |
| AC-6 | `OBJ-06` Optional: the same suite runs on two `SAD-OI-23` candidates (no product-specific API) | optional / not required |
| AC-7 | `OBJ-07` OpenBao down: wrap/unwrap fails fast with a classified error (503 + `Retry-After` per `DEC-PF-15` working value), no partial object written | pending |
| AC-8 | `PF-T15` done-when: "tests green; no product name in production code (grep check)." | pending |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.8, §9.4 `PF-T15`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`

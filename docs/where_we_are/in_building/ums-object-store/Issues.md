# ums-object-store — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-OBJ-01 | Owner decision needed: presigned PUT/GET vs mandatory encryption | SAD §18.7 (line 2001) allows uploads with a presigned POST valid for 5 minutes, while SAD §15.4 (line 1711) requires every object to be AES-256-GCM with a DEK wrapped by a per-tenant KEK in OpenBao Transit; `plan §5.8` sketches both `presign_get` and `presign_put` and `OBJ-04` tests only TTL expiry (plan line 706). A client using a presigned URL bypasses the DEK envelope unless an envelope-only design is agreed. | open (needs Product Owner decision before implementing `presign_put`; read-only architecture analysis 2026-12-24) | ask owner whether presigned URLs are allowed only for buckets/objects that are not DEK-encrypted, or whether `presign_put` is dropped for encrypted buckets |
| ISSUE-OBJ-02 | Proposed design details not yet accepted | Per-object DEK granularity, `Sealed` envelope wire format (proposed deterministic CBOR with `schema_version`), Transit key name `tenant-{uuid}` in default `transit/` mount, AAD `tenant_id || bucket || key || schema_version`, and `WrapError::Unavailable` `Retry-After` = 1 s are **proposed** in the 2026-12-24 architecture analysis; none is owner-accepted yet. | open (proposed) | record in PF-T15 scope/decision note before implementing |
| ISSUE-OBJ-03 | Engineering gaps found by the analysis | (a) `ums_config::OpenBaoSource::post_json` collapses every non-2xx into `ConfigError::Unavailable` (openbao.rs:134–147), so outage vs Transit rejection (wrong tenant, deleted key) cannot be classified — needs a classified variant; (b) `Dek` has no byte accessor (crypto/src/aead.rs:15–40) — proposed additive `Dek::expose_bytes` / `from_secret_bytes` inside the already-allowlisted `crypto/src/aead.rs`; (c) `check-arch` does not enforce intra-platform layer order despite plan `PFP-07`; (d) `ums-object-store → ums-db` is a same-layer edge authored by plan §5.8 line 698 — accepted via plan, flag to Architecture; (e) S3 settings/endpoint absent from `ums_config::Settings` (composition root T19). | open (engineering, not owner scope) | address inside PF-T15 or record as follow-ups |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| — | — | — | — | — | — |

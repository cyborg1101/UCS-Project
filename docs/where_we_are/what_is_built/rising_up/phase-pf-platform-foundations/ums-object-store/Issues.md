# ums-object-store — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-OBJ-03 | Engineering follow-ups outside the accepted criteria | (a) `ConfigError::Rejected` classification added in `dd22b13e` (closed); (b) `Dek::expose_bytes`/`from_secret_bytes` added in `dd22b13e` and recorded in `secret-handling.md` (closed); (c) `check-arch` still does not enforce intra-platform layer order despite plan `PFP-07` (open); (d) `ums-object-store → ums-db` is a same-layer edge authored by plan §5.8 line 698 — accepted via plan, flag to Architecture for confirmation (open); (e) S3 endpoint/credential settings are not in `ums_config::Settings`; wiring belongs to the composition root `PF-T19` (open); (f) `Anchorer` connection to `PF-T11` (open); (g) `WrapError`/`StoreError` error-registry codes and HTTP `Retry-After` header mapping belong to later tasks (open). | partially closed; remaining items open follow-ups (outside accepted criteria) | address (c) layer-order check, (d) architecture note, (e) PF-T19, (f) PF-T11, (g) error-registry task |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| ISSUE-OBJ-01 | Presigned PUT/GET vs mandatory encryption | Owner decision `DEC-PF-17` | `pf-decisions-log.md`: presign only for buckets marked unencrypted; encrypted buckets reject presign; OBJ-04 tests TTL on an unencrypted bucket | docs `ba30e569` | 2026-12-24 |
| ISSUE-OBJ-02 | Proposed design details not owner-accepted | implemented and accepted | Per-object DEK granularity, binary `Sealed` envelope (`UCSENV` magic + schema version 1 + alg `AES-256-GCM-DEK`), Transit key `tenant-{uuid}` in default `transit/` mount, caller AAD `tenant:bucket:key`, `WrapError::Unavailable` `Retry-After: 1` s implemented in `dd22b13e`; recorded in `execution_log.md` and the acceptance record; owner may adjust later without breaking the contract | `dd22b13e`, `15ce9f5e` | 2026-12-25 |

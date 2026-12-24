# ums-object-store — Issues

## Open

| ID | Title | Detail | Status | Next |
|---|---|---|---|---|
| ISSUE-OBJ-02 | Proposed design details not yet owner-accepted | Per-object DEK granularity, `Sealed` envelope wire format, Transit key name `tenant-{uuid}` in default `transit/` mount, test-supplied AAD `tenant:bucket:key`, and `WrapError::Unavailable` `Retry-After` = 1 s are **proposed** in the 2026-12-24 architecture analysis; the PF-T15 red contract implements them as engineering choices inside the accepted SAD scope (`execution_log.md`). | open (proposed; implementation started) | record in PF-T15 completion record; owner may confirm or adjust before acceptance |
| ISSUE-OBJ-03 | Engineering gaps found by the analysis | (a) `ums_config::OpenBaoSource::post_json` collapses every non-2xx into `ConfigError::Unavailable` (openbao.rs:134–147), so outage vs Transit rejection (wrong tenant, deleted key) cannot be classified — needs a classified variant; (b) `Dek` has no byte accessor (crypto/src/aead.rs:15–40) — proposed additive `Dek::expose_bytes` / `from_secret_bytes` inside the already-allowlisted `crypto/src/aead.rs`; (c) `check-arch` does not enforce intra-platform layer order despite plan `PFP-07`; (d) `ums-object-store → ums-db` is a same-layer edge authored by plan §5.8 line 698 — accepted via plan, flag to Architecture; (e) S3 settings/endpoint absent from `ums_config::Settings` (composition root T19). | open (engineering, not owner scope) | address inside PF-T15 or record as follow-ups |

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| ISSUE-OBJ-01 | Presigned PUT/GET vs mandatory encryption | Owner decision `DEC-PF-17` | `pf-decisions-log.md`: presign only for buckets marked unencrypted; encrypted buckets reject presign; OBJ-04 tests TTL on an unencrypted bucket | docs `ba30e569` | 2026-12-24 |

# ums-public-id — Issues

## Open

None yet.

## Follow-ups outside acceptance

- HTTP/route layer mapping of decode failures (`CrossTenant` -> 403 and `SECURITY.CROSS_TENANT_ACCESS`)
  belongs to the consuming module/composition layer, not to this crate.
- Dart side of K-06 (`SP-03`) is separate (`XC-PF-05`).
- The public-identifier key is non-rotatable (`TD-07`, SAD §15.10); loading it from OpenBao at startup
  belongs to the composition root.

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| — | — | — | — | — | — |

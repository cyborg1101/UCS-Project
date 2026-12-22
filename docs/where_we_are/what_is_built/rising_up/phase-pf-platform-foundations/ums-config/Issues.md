# ums-config — Issues

## Open

None.

## Follow-ups outside acceptance

- `CFG-06` cross-crate key types: `ums-crypto` (`PF-T04`), `ums-authn` (`PF-T14`) and
  `ums-realtime` (`PF-T18`) do not exist yet. Each key type must call
  `ums_config::assert_zeroize_on_drop` and add its expose call sites to `secret-handling.md`.
- `/health/ready` readiness (plan `CFG-04`) belongs to the composition root (`PF-T19`).
- Independent security review was not performed; the zeroization checklist in `secret-handling.md`
  is signed by the single implementing agent with that disclosure.

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| — | — | — | — | — | — |

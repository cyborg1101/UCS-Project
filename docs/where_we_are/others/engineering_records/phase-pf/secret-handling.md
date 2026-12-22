# Secret handling inventory (`PF-T03` `ums-config`)

**Scope:** `ums-config` (`PF-T03`, plan §5.2; SAD §12.2, §15.9). This file is the
`secret-handling.md` inventory required by plan §5.2 rule 4 and the `CFG-10` allowlist.

## Secret types

| Type | Location | Zeroization | Surface |
|---|---|---|---|
| `Secret<T: zeroize::Zeroize>` | `server/crates/platform/config/src/secret.rs` | `Zeroize` + `ZeroizeOnDrop` + `Drop` calls `zeroize()` once | `new`, `expose` only; no `Debug`, `Display`, `Serialize` or `Clone` (`CFG-07`) |
| `OpenBaoSource.token` | `server/crates/platform/config/src/openbao.rs` | `Secret<Vec<u8>>` | exposed only to build the `X-Vault-Token` header |
| `DbSettings.password` | `server/crates/platform/config/src/settings.rs` | `Secret<Vec<u8>>` | no production `expose` call yet; database connect options arrive with `PF-T06`/`PF-T07` |

Design rules (plan §5.2): secrets are shared by `Arc<Secret<T>>` and never cloned; no conversion to
`String`, `format!`, or error messages; error `Display`/`Debug` output names keys or paths only;
memory is not inspected after drop.

## CFG-10 expose allowlist

Only the call sites below may call `Secret::expose`. `cargo xtask check-secrets` (exit 49) fails with
`SECRET-EXPOSE-ALLOWLIST` for any other production `.expose()` call site.

```text
server/crates/platform/config/src/openbao.rs   # X-Vault-Token header and Transit plaintext base64 body
```

## Third-party copies (accepted residual risks)

| Site | Third-party / library | Copy | Reason / accepted risk |
|---|---|---|---|
| `OpenBaoSource` request header (`openbao.rs`) | `reqwest` 0.12 (`hyper`/`native-tls`) | `X-Vault-Token` header value is copied into the HTTP request; the client cannot zeroize it | `R-PF-15`: the HTTP client API requires a header copy. The token is an OpenBao client token loaded at startup, not a user password; rotation is an operational control. Recorded as accepted residual risk. |
| `OpenBaoSource::transit_encrypt` (`openbao.rs`) | `reqwest` 0.12 (`serde_json` body) | base64-encoded plaintext is placed in the JSON request body; the body buffer cannot be zeroized by the HTTP client | `R-PF-15`: Transit API requires the plaintext to leave the process. Callers are limited to startup/object operations; the copy is transient. Recorded as accepted residual risk. |

Future key types in `ums-crypto` (`PF-T04`), `ums-authn` (`PF-T14`) and `ums-realtime` (`PF-T18`)
must implement `ZeroizeOnDrop`, call `ums_config::assert_zeroize_on_drop`, and add their expose call
sites to the allowlist above before they are accepted (`CFG-06`).

## Zeroization review checklist (Appendix B item 9)

- [x] Secret types implement `ZeroizeOnDrop`: `Secret<T>` (`CFG-06`); future key types are owned by
      `PF-T04`/`PF-T14`/`PF-T18` and use the same compile-time assertion.
- [x] No `Clone` on `Secret<T>` (`CFG-07`).
- [x] No `String`/`format!` conversion of secret values (`CFG-07`, `CFG-09`); the only conversions
      are the allowlisted third-party copies above.
- [x] Every `Secret::expose` call site is on the `CFG-10` allowlist (`cargo xtask check-secrets`,
      `ENF-01` negative proof).
- [x] Third-party copies are listed with their library and reason above (`R-PF-15`).
- [x] Deterministic zeroization is tested (`CFG-08`): `Vec<u8>` wiped and cleared, fixed buffers all
      zero, instrumented type zeroized exactly once on drop.

**Reviewed by:** `ucs-agent` (single-agent implementation) on 2026-12-22; independent security review
is recorded as not performed in the completion record.

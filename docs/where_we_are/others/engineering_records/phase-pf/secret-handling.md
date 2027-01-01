# Secret handling inventory (`PF-T03` `ums-config`, `PF-T04` `ums-crypto`, `PF-T05` `ums-public-id`)

**Scope:** `ums-config` (`PF-T03`, plan §5.2; SAD §12.2, §15.9), `ums-crypto` (`PF-T04`, plan §5.4;
SAD §6.5, §15.4) and `ums-public-id` (`PF-T05`, plan §5.5; SAD §12.3 rule 3, §15.10). This file is
the `secret-handling.md` inventory required by plan §5.2 rule 4 and the `CFG-10` allowlist.

## Secret types

| Type | Location | Zeroization | Surface |
|---|---|---|---|
| `Secret<T: zeroize::Zeroize>` | `server/crates/platform/config/src/secret.rs` | `Zeroize` + `ZeroizeOnDrop` + `Drop` calls `zeroize()` once | `new`, `expose` only; no `Debug`, `Display`, `Serialize` or `Clone` (`CFG-07`) |
| `OpenBaoSource.token` | `server/crates/platform/config/src/openbao.rs` | `Secret<Vec<u8>>` | exposed only to build the `X-Vault-Token` header |
| `DbSettings.password` | `server/crates/platform/config/src/settings.rs` | `Secret<Vec<u8>>` | exposed only in `ModulePool::connect` (`server/crates/platform/db/src/pool.rs`) to build `sqlx` connect options (`PF-T06`) |
| `Dek` (256-bit data encryption key) | `server/crates/platform/crypto/src/aead.rs` | wraps `Secret<[u8; 32]>`; `Zeroize` + `ZeroizeOnDrop`; no `Debug`, `Display`, `Serialize` or `Clone` | `Dek::from_bytes`, `Dek::generate`; passed to `aead_seal`/`aead_open`; `PF-T15`: `Dek::expose_bytes` borrows the 32 bytes for OpenBao Transit wrapping in `ums-object-store` and `Dek::from_secret_bytes` rebuilds a `Dek` from unwrapped `Secret<Vec<u8>>` bytes (rejecting any length other than 32) — both live in the already-allowlisted `aead.rs` and add no new `.expose()` allowlist entry (`CRY-07` compile-time assertions: `tests/ui/pass/zeroize_bound.rs`, `tests/compile_fail.rs`) |
| `PublicIdCodec.key` (non-rotatable platform HMAC key) | `server/crates/platform/public-id/src/lib.rs` | `Secret<Vec<u8>>` (`Zeroize` + `ZeroizeOnDrop` inherited from `Secret<T>`) | no `Debug`, `Clone`, `Display` or `Serialize`; never exposes the key itself — passed to `ums_crypto::hmac_sha256` / `hmac_sha256_verify`, whose call sites are on the allowlist below |
| `TicketKey` (ES256 WebSocket ticket key, `PF-T18`) | `server/crates/platform/realtime/src/ticket.rs` | `Secret<Vec<u8>>` scalar; `TicketKey` implements `ZeroizeOnDrop` and is asserted by `assert_zeroize_on_drop::<TicketKey>()` (`CFG-06`) | no `Debug` of the scalar, no `Clone`, `Display` or `Serialize`; `scalar()` is crate-private and only used by `TicketSigner`; `.expose()` call site is on the allowlist below |

Design rules (plan §5.2): secrets are shared by `Arc<Secret<T>>` and never cloned; no conversion to
`String`, `format!`, or error messages; error `Display`/`Debug` output names keys or paths only;
memory is not inspected after drop.

## CFG-10 expose allowlist

Only the call sites below may call `Secret::expose`. `cargo xtask check-secrets` (exit 49) fails with
`SECRET-EXPOSE-ALLOWLIST` for any other production `.expose()` call site.

```text
server/crates/platform/config/src/openbao.rs   # X-Vault-Token header and Transit plaintext base64 body
server/crates/platform/crypto/src/kdf.rs       # HMAC/HKDF key input passed to hmac/hkdf crates
server/crates/platform/crypto/src/aead.rs      # AES-256-GCM cipher key from Dek (Secret<[u8; 32]>)
server/crates/platform/db/src/pool.rs          # DbSettings.password passed to sqlx PgConnectOptions
server/crates/platform/authn/src/keys.rs       # KeySet P-256 scalar → SigningKey; transit-unwrapped key material
server/crates/platform/authn/src/nonce.rs      # HKDF daily Nonce key passed to ums_crypto::hmac_sha256
server/crates/platform/realtime/src/ticket.rs  # TicketKey P-256 scalar → SigningKey (PF-T18)
```

## Third-party copies (accepted residual risks)

| Site | Third-party / library | Copy | Reason / accepted risk |
|---|---|---|---|
| `OpenBaoSource` request header (`openbao.rs`) | `reqwest` 0.12 (`hyper`/`native-tls`) | `X-Vault-Token` header value is copied into the HTTP request; the client cannot zeroize it | `R-PF-15`: the HTTP client API requires a header copy. The token is an OpenBao client token loaded at startup, not a user password; rotation is an operational control. Recorded as accepted residual risk. |
| `OpenBaoSource::transit_encrypt` (`openbao.rs`) | `reqwest` 0.12 (`serde_json` body) | base64-encoded plaintext is placed in the JSON request body; the body buffer cannot be zeroized by the HTTP client | `R-PF-15`: Transit API requires the plaintext to leave the process. Callers are limited to startup/object operations; the copy is transient. Recorded as accepted residual risk. |
| `hmac_sha256` / `hkdf_sha256_*` (`crypto/src/kdf.rs`) | `hmac` 0.12, `hkdf` 0.12 | `Secret::expose` bytes are copied into the HMAC block pad and keyed HMAC/HKDF state; those crates do not zeroize the internal copies | `R-PF-15`: the HMAC/HKDF APIs take `&[u8]` and keep keyed state internally. The PRK output is moved into `Secret<[u8; 32]>` and the temporary PRK array is zeroized; remaining library-internal copies are transient and depend on library zeroization support. Recorded as accepted residual risk (security review required, `PF-T04`). |
| `aead_seal` / `aead_open` (`crypto/src/aead.rs`) | `aes-gcm` 0.10.3 (`aes` 0.8.4) | the DEK is copied into the AES-256-GCM key schedule for the duration of the call; the cipher is then dropped | `R-PF-15`: the AEAD API takes a key slice and expands a cipher key schedule. `aes-gcm/zeroize` wipes the GHASH subkey and `aes/zeroize` (enabled through the direct `aes` workspace dependency in `ums-crypto`, `server/Cargo.toml`) wipes the AES round keys on drop; the temporary cipher is dropped at the end of every `aead_seal`/`aead_open` call. `Dek` itself is `ZeroizeOnDrop` and `Dek::generate` wipes its stack copy. Verify the feature flags in the manifests on review; no runtime memory inspection (`CFG-08` does not inspect dropped memory). |
| `ModulePool::connect` (`db/src/pool.rs`) | `sqlx` 0.8 (`PgConnectOptions`/`PgPoolOptions`) | the database password is copied from `DbSettings.password` into the `sqlx` connect options and pool state; `sqlx` does not zeroize its owned config copy | `R-PF-15`: the PostgreSQL driver API requires an owned password string; the password is a startup-loaded database credential (not a per-user value), and the copy lives for the lifetime of the pool. Recorded as accepted residual risk (`PF-T06`). |
| `TicketSigner::sign` (`realtime/src/ticket.rs`) | `p256` 0.13 (`SigningKey`) | the `TicketKey` scalar is copied into a transient `SigningKey` per signature (same pattern as `ums-authn::TokenSigner`); `p256` 0.13 exposes no `zeroize` feature, so that transient copy is not wiped by the library | `R-PF-15`: the signing API requires an owned key object; the copy is transient per signature, the long-lived copy stays in `Secret<Vec<u8>>` and wipes on drop. Recorded as accepted residual risk (`PF-T18`, security review finding Low-4). |

Future key types in `ums-authn` (`PF-T14`) and `ums-realtime` (`PF-T18`) must implement
`ZeroizeOnDrop`, call `ums_config::assert_zeroize_on_drop`, and add their expose call sites to the
allowlist above before they are accepted (`CFG-06`). `ums-crypto` `Dek` implements both and is
covered by the `CRY-07` compile-time assertions; `ums-public-id` `PublicIdCodec` wraps
`Secret<Vec<u8>>` and exposes the key only through the allowlisted `ums_crypto` HMAC functions
(`PF-T05`).

## Zeroization review checklist (Appendix B item 9)

- [x] Secret types implement `ZeroizeOnDrop`: `Secret<T>` (`CFG-06`), `Dek` (`PF-T04`, `CRY-07`);
      future key types are owned by `PF-T14`/`PF-T18` and use the same compile-time assertion.
- [x] No `Clone` on `Secret<T>`, `Dek` or `PublicIdCodec` (`CFG-07`); no `Debug`, `Display` or
      `Serialize` on `Dek` (`CRY-07` `trybuild` compile-fail tests) or `PublicIdCodec`.
- [x] No `String`/`format!` conversion of secret values (`CFG-07`, `CFG-09`); the only conversions
      are the allowlisted third-party copies above.
- [x] Every `Secret::expose` call site is on the `CFG-10` allowlist (`cargo xtask check-secrets`,
      `ENF-01` negative proof).
- [x] Third-party copies are listed with their library and reason above (`R-PF-15`, including the
      `hmac`/`hkdf`/`aes-gcm` library-internal copies added by `PF-T04`).
- [x] Deterministic zeroization is tested (`CFG-08`): `Vec<u8>` wiped and cleared, fixed buffers all
      zero, instrumented type zeroized exactly once on drop.

**Reviewed by:** `ucs-agent` (Orchestrator) on 2026-12-22 for `PF-T03`; `PF-T04` had a read-only
security review before hardening (no BLOCKER/HIGH; LOW-1/LOW-3/LOW-4 fixed in `458de62a`, LOW-2
recorded as a follow-up), and independent code-review/final-security subagent calls on 2026-12-24
failed with a provider error (`The last message must have role=user`). That limitation is disclosed
in `pf-m2-completion-2026-12-24.md` and the component `Issues.md` files.

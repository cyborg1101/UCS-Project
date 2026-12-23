# ums-crypto — deterministic CBOR, COSE, HKDF/HMAC, AEAD, zeroize

| Field | Value |
|---|---|
| Component ID | `ums-crypto` |
| Name | `ums-crypto` — deterministic CBOR, COSE_Sign1, HKDF/HMAC, AEAD and zeroization |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.4, §9.4 `PF-T04` |
| Status lane | `what_is_built` |
| Status | `accepted` |
| Owner | WS-1 / Security lead (review) |

## Purpose

Provide the platform cryptographic primitives of SAD v3.2 §6.5 and §15.4: deterministic CBOR
(RFC 8949 §4.2), `COSE_Sign1` verification with ES256, HKDF-SHA256, HMAC-SHA256 with constant-time
verification, and AES-256-GCM in DEK/KEK form, with zeroizing key types.

## Scope and boundaries

- **In scope:** `CRY-01..CRY-05` and `CRY-07` (`PF-T04`): deterministic CBOR encoding, `COSE_Sign1`
  ES256 verification, AES-256-GCM seal/open, HKDF-SHA256, HMAC-SHA256 and constant-time verify,
  `Dek` and key-type zeroization; generation of the `cbor-deterministic/` and `cose-sign1/` vectors
  from an independent reference (`DEC-PF-01`, ADR-39) and reconciliation of `blocked_by: SP-03`
  (`CF-PF-13`); `secret-handling.md` inventory and `CFG-10` allowlist entries for new secret types.
- **Out of scope:** `CRY-06` Dart matching for CBOR/COSE (coordinated with `SP-03` / `M-15`);
  JOSE/JWT verification (`PF-T14`, `PF-T18`); device key provisioning (`SP-04`); the public identifier
  codec (`ums-public-id`, `PF-T05`); OpenBao/KEK transport (`PF-T03`, `PF-T16`).

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T03` | plan dependency (`T04 -> T03`) | `pf-t03-completion-2026-12-22.md`; `ums-config::Secret`, `assert_zeroize_on_drop` |
| SAD v3.2 §6.5, §12.3, §15.4, §15.10 | requirement | `docs/what_to_build/SAD/SAD_v3.2.md` |
| `DEC-PF-01` / ADR-39 | decision (libraries: `ciborium` + `coset`; independent reference) | `pf-decisions-log.md`; `ADR-39-jose-cose-cbor-libraries.md` |
| `CON-03` | contract (vectors) | `contracts/test-vectors/README.md` |

## Expected behaviour

- `cbor_deterministic_encode` emits RFC 8949 §4.2.1 core deterministic CBOR: shortest-form
  integers/lengths, definite lengths, map keys sorted bytewise by canonical encoded bytes, shortest
  exact float width, canonical NaN; identical bytes for any key insertion order. The `undefined`
  simple value is rejected rather than conflated with `null`; untrusted input depth is bounded at
  256 (matching `ciborium`).
- `cose_sign1_verify` accepts a valid ES256 `COSE_Sign1` tagged with CBOR tag 18
  (`contracts/sync/sync-item.cddl`; untagged/wrong-tag/truncated/trailing bytes are `malformed`),
  whose protected header contains exactly `alg = ES256` and `kid` (CBOR bstr matching
  `expected_kid`, RFC 9052/RFC 7638) and whose unprotected header is empty; it rejects one modified
  byte, a wrong `kid`, or a non-ES256/missing `alg` with the contract error codes.
- `aead_seal`/`aead_open` implement AES-256-GCM with a fresh random 96-bit nonce per seal; opening
  with a different AAD fails.
- `hkdf_sha256` and `hmac_sha256` match RFC 5869 and RFC 4231; `hmac_sha256_verify` compares the
  full or truncated-left tag in constant time with `subtle`.
- `Dek` and every key type satisfy `ZeroizeOnDrop` (`CFG-06`) and expose no `Debug`/`Display`/
  `Serialize`/`Clone` (`CFG-07`); every `Secret::expose` call site is on the `CFG-10` allowlist;
  AES round keys and GHASH subkey are zeroized on drop through the `aes`/`aes-gcm` `zeroize`
  features.

## Acceptance criteria

From the plan §5.4 and the `PF-T04` card (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `CRY-01` `cbor-deterministic/` vectors match byte for byte | `cargo test -p ums-crypto --test cry_01_cbor_vectors` PASS (2 tests: 11 vectors + undefined/null canonicalization; local + CI `51466146984` at `458de62a`) |
| AC-2 | `CRY-02` Encoding the same map with different key insertion order gives identical bytes | `cargo test -p ums-crypto --test cry_02_key_order` PASS (proptest default settings; local + CI `51466146984`) |
| AC-3 | `CRY-03` `cose-sign1/` vectors: valid signature accepted; one modified byte, a wrong `kid`, or a non-ES256 `alg` rejected | `cargo test -p ums-crypto --test cry_03_cose_vectors` PASS (2 tests: 11 vectors + unprotected-header/trailing-byte rejection; local + CI `51466146984`) |
| AC-4 | `CRY-04` AEAD: a different AAD fails to open | `cargo test -p ums-crypto --test cry_04_aead` PASS (4 tests: round-trip, different AAD, tamper/wrong key/nonce freshness, empty plaintext; local + CI `51466146984`) |
| AC-5 | `CRY-05` HKDF and HMAC match the RFC 5869 and RFC 4231 vectors | `cargo test -p ums-crypto --test cry_05_rfc_vectors` PASS (4 tests: RFC 4231 cases 1-7, verify rejects wrong/invalid tags, RFC 5869 A.1-A.3, oversized output; local + CI `51466146984`) |
| AC-6 | `CRY-07` `CFG-06`/`CFG-07` apply to `Dek` and all key types | `cargo test -p ums-crypto --test cry_07_zeroize_bound` (trybuild pass `assert_zeroize_on_drop::<Dek>()`) and `--test compile_fail` (4 compile-fail Debug/Display/Serialize/Clone cases) PASS (local + CI `51466146984`) |
| AC-7 | `PF-T04` done-when: "exact vector match in stage 4; `proptest` passes with default settings." | `cargo xtask vectors --root ..` PASS: 6 implemented families / 68 cases (`cbor-deterministic` 11, `cose-sign1` 11, plus `public-id` 13, `money` 16, `time` 8, `bigint` 9); CI `51466146984` Stage 2/4/6 PASS |
| AC-8 | `PF-T04` step 1: vectors generated from the independent reference; `contracts/test-vectors/README.md` updated; `blocked_by: SP-03` reconciled (`CF-PF-13`) | `cbor_cose_public_id.py --contracts contracts/test-vectors --check` exit 0 (3 families); `cbor-deterministic`/`cose-sign1` `cases.json` `implemented: true`, `decisions_pending: []`, no `blocked_by`; `contracts/test-vectors/README.md` lists 6 implemented / 3 declared; `contracts/sync/sync-item.cddl` corrected `kid` to bstr; `cargo xtask check-contracts --root ..` PASS (0 violations) |

`CRY-06` (Dart matches Rust for CBOR and COSE with `SP-03`, `M-15`) is not accepted by `PF-T04`
(`PF-T04` card: "`CRY-06` with T24/`SP-03`") and stays open.

## Acceptance record

| Field | Value |
|---|---|
| Component | `ums-crypto` |
| Accepted by | `ucs-agent` (Orchestrator), evidence-based checklist |
| Date | 2026-12-24 |
| Commit | `458de62a4f6a1d6b785ea2199d8a6b1946092116` (CI run `51466146984`); records moved in the following docs commit |
| Criteria accepted | AC-1..AC-8 |
| Criteria **not** accepted | — |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.4, §9.4 `PF-T04`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`

# contracts/test-vectors/

Cross-language behaviour vectors (SAD v3.2 §6.5, §11.6 row "Cross-language
behavior"; plan CON-03). The Rust runner is `cargo xtask vectors`.

## Why this directory exists

§6.5 gives one rule per data type (money, bigint, UUID, timestamps, …) and §11.6
says the vectors are what proves the three language implementations agree. A
vector is therefore not documentation: it is an executable assertion that Rust,
TypeScript and Dart produce the same answer for the same input.

## Format

One directory per family. Each directory holds a single `cases.json`:

```json
{
  "family": "money",
  "implemented": true,
  "decisions_pending": [],
  "source": "the SAD section the rule comes from",
  "rule": "the rule in one paragraph",
  "cases": [
    { "id": "money-add-0.1-0.2", "op": "add", "a": "0.1", "b": "0.2",
      "expect": { "raw": "0.3", "display": "0.30" }, "why": "optional" }
  ]
}
```

Rules that the runner enforces on the file itself:

* `family` equals the directory name.
* `implemented: true` requires at least one case; `implemented: false` requires
  **zero** cases and a non-empty `blocked_by`. That second rule is what makes
  "not implemented" a declaration rather than an excuse: a family cannot quietly
  carry fabricated values.
* A case has an `id` unique within its family, and an `expect` object with either
  a result field or an `error` field — never both.
* `why` is optional but is where the interesting cases explain what they catch.

## Running

```bash
cd server
cargo xtask vectors --root /home/user/webapp    # exit 0 = exact match
```

The runner prints one line per case and a summary that separates the six
implemented families from the three declared-not-implemented ones. Exit code 50
means a case failed or a file was malformed; it never means "not implemented".

## Implemented families (M5)

| Family | Rule source | What it pins |
|---|---|---|
| `money/` | §6.5 money, §12.4 numeric(14,2) | Decimal **string** transport, exact arithmetic, half-up rounding. `0.1+0.2` and `2.675` are here because they fail under `f64`. |
| `time/` | §6.5 timestamps, §12.4 | UTC, `Z` mandatory, at most microsecond precision, epoch-micros value. |
| `bigint/` | §6.5 bigint | Decimal string in `i64`, and `js_safe` for the 2^53 boundary that forces the string transport. |
| `public-id/` | §12.3 rule 3 (AC-039), §15.10 (TD-07); `DEC-08` + owner wire format 2026-12-23 | Full 41-character `{tenantCode}{base32(UUID)}{base32(hmac8)}` identifier: 26-char base32 of the 16 UUID bytes + 13-char base32 of `hmac8 = HMAC-SHA256(key, tenant_id ‖ id)[..8]` over raw 16+16 bytes, canonical tail bits, and the four decode rejection classes plus `cross_tenant`. 13 cases from the independent Python reference `server/crates/platform/test-kit/tests/reference/cbor_cose_public_id.py` (`DEC-PF-01` / ADR-39); see `public-id/NOTES.md`. |
| `cbor-deterministic/` | §6.5 sync payload; RFC 8949 §4.2.1 core deterministic encoding; `DEC-PF-01` / ADR-39 | Shortest-form heads, definite lengths only, map keys sorted bytewise by encoded key, shortest exact float width, canonical NaN, `-0.0` preserved. 11 cases from the independent Python reference `server/crates/platform/test-kit/tests/reference/cbor_cose_public_id.py` (Python stdlib; optional `cbor2 6.3.0` cross-check for non-map values). |
| `cose-sign1/` | §6.5 signed sync item; RFC 9052 COSE_Sign1 (tag 18) ES256 (-7), RFC 7638 `kid = jkt`; `DEC-PF-01` / ADR-39 | Tagged COSE_Sign1 over deterministic CBOR payload: `alg` ES256, `kid` check, `Sig_structure` verification, and error mapping (`bad_signature`, `wrong_kid`, `unsupported_alg`, `malformed`). 11 cases from the independent Python reference (`cryptography 51.0.1`). |

## Declared NOT IMPLEMENTED (M5)

Each of these is an empty `cases` array plus the reason it cannot exist yet. The
plan forbids inventing their values.

| Family | Blocked by | Why no vector can be written |
|---|---|---|
| `ble-rotating-token/` | SP-04 | `K_ble` provisioning is SP-04 and the slot epoch is not stated in the sources. |
| `kek-off/` | SP-04 | `K_dev` comes from keystore provisioning and the digest truncation is not stated. |
| `close-code/` | — | §16.2 names a closing code in QR format but not its payload; §15.3 names only the WebSocket codes 4001/4003. There is no structure to encode. |

## Language status (EC-19)

EC-19 requires the vectors to run in Rust with an exact match **and** the status
of the other two languages to be recorded. At M5:

* **Rust** — implemented and run by `cargo xtask vectors`; see the M5 execution
  log for the exit code and the case count.
* **TypeScript** — not run. §6.5 scopes TS to the money and timestamp rules, and
  the TS implementation of those rules is still `legacy/ts-kernel/libs/shared/`
  (`money.ts`, `time.ts`), which is frozen by DEC-04/MP-08. Running the vectors
  against it would test the frozen kernel, not the new code, so it is recorded as
  NOT RUN rather than claimed.
* **Dart** — not run. `dart` is not installed in the verification environment
  (DEC-17 records the environment as Linux; the Dart/Flutter toolchain is part of
  MOB-01 in M6), and `SP-03` (`CRY-06`: deterministic CBOR/COSE in Dart matching
  the Rust vectors) is not implemented. Recorded as NOT RUN, not as passing.

## Adding a vector

1. Compute the expected value with an independent implementation, never by
   pasting the output of the implementation you are testing.
2. Add the case with a `why` that names the bug it would catch.
3. Run `cargo xtask vectors`; it must pass before you commit.
4. If a case is regression evidence for a defect, name the defect in `why`.

## Deliberately not here

Structural schemas (the envelope, the event payloads, the WebSocket frames) live
in `contracts/events/` and `contracts/realtime/` as JSON Schema, and are checked
by `cargo xtask check-contracts`. Vectors are for **values**, schemas are for
**shapes**; mixing them is what made the legacy tree ambiguous.

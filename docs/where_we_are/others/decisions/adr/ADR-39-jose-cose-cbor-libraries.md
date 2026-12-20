# ADR-39 — JOSE, COSE and CBOR libraries and the independent reference implementation

| Field | Value |
|---|---|
| ADR number | ADR-39 |
| Title | JOSE / COSE / CBOR libraries and independent reference |
| Status | Approved (owner decision `DEC-PF-01`, 2026-12-18; logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`) |
| Gate | none |
| Date recorded | 2026-12-21 (ADR file written at `PF-T00`; the decision was taken 2026-12-18) |
| Owner | Product Owner |
| Supersedes / superseded by | none |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1–§26.2 (ADR process and numbers); motivating sections §3.4, §15.1, §15.10 |

## Context

SAD v3.2 §3.4 names `ciborium` (CBOR) and `coset` (COSE) with the `[P]` (Proposed library) tag, and requires a
JOSE (JWT/JWS) verifier for access tokens and tickets. The SAD does not fix a JOSE library, does not fix the
reference implementation that produces the language-independent test vectors, and does not say how the Rust
verification result is cross-checked. SAD §15.1 fixes the token parameters that any library must satisfy:
`ES256`, 15-minute access tokens bound to `cnf.jkt`, and DPoP proofs. The PF plan (`PF-T04`, `PF-T14`,
`PF-T18`, `TK-04`) cannot start until the library set and the independent reference are fixed, because the
vectors in `contracts/test-vectors/` must be produced by a reference independent of the Rust code under test.

## Decision

From `DEC-PF-01` (owner decision, 2026-12-18; `pf-decisions-log.md`):

- **COSE / CBOR:** `ciborium` + `coset`.
- **JOSE:** a Rust **verify-only** library with `alg=ES256` pinned, **no** `jku` / `x5u` header support, and
  manual claims validation (`jsonwebtoken` / `josekit` pinned, or RustCrypto `p256`).
- **Independent reference:** RFC test vectors plus Node `jose`, Python `cryptography`, and `pycose`, recorded
  in `ums-test-kit`.

## Alternatives considered

The plan §2.3 and `pf-decisions-log.md` record the accepted set and the candidate libraries above; they do
not record which rejected alternatives were weighed. No rejected option is invented here. The
independent-reference choices (`Node jose`, `Python cryptography`, `pycose`) were approved as a set; the
individual RFC vector families are the source in `contracts/test-vectors/`.

## Consequences

- **Accepted:** `PF-T04` generates `cbor-deterministic/` and `cose-sign1/` vectors from the independent
  reference; `PF-T14` / `PF-T18` use the chosen JOSE verifier; `PF-T02` (`TK-04`) hosts the independent
  reference in `ums-test-kit`.
- **Accepted:** the JOSE verifier must reject any token carrying `jku` / `x5u`, pin `ES256`, and validate
  claims manually (no library-default claim validation).
- **To watch:** exact crate versions are pinned when first added in `PF-T04` / `PF-T14` / `PF-T02`; the
  no-product-dependency rule (P-15) and license review apply to every added crate.
- **To watch:** SAD §3.4 keeps the `[P]` tag on these libraries; this ADR records the owner decision, it does
  not amend the SAD.

## Open items

- Exact versions of `ciborium`, `coset` and the JOSE verifier: pinned in the consuming task (`PF-T04`,
  `PF-T14`); owner of the version pins is the task executor.
- SAD §0.6 item 13 (`[P]` library tags): item-level status remains owned by the SAD.

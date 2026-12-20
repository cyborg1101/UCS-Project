# ADR-45 — S3 client crate

| Field | Value |
|---|---|
| ADR number | ADR-45 |
| Title | S3 client crate (`aws-sdk-s3` or `object_store`) |
| Status | Approved (owner decision `DEC-PF-07`, 2026-12-18; logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`) |
| Gate | none |
| Date recorded | 2026-12-21 (ADR file written at `PF-T00`; the decision was taken 2026-12-18) |
| Owner | Product Owner |
| Supersedes / superseded by | none |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1–§26.2; motivating sections §3.4 (ADR-32), §15.4, P-15 |

## Context

SAD §3.4 lists `aws-sdk-s3 or object_store` for the S3 interface (ADR-32 keeps the S3 API as the storage
contract). `PF-T15` (`ums-object-store`, `OBJ-01..05`, `OBJ-07`) must implement the adapter against the
S3-compatible SeaweedFS container chosen by `DEC-PF-09` (`CR-02`, 2026-12-19) and encrypted end-to-end via
OpenBao Transit (SAD §15.4). P-15 requires no product dependency to leak into the domain model.

## Decision

From `DEC-PF-07` (owner decision, 2026-12-18; `pf-decisions-log.md`):

- Use **`aws-sdk-s3`** as the S3 client crate.

## Alternatives considered

`object_store` was the other crate named in SAD §3.4 and was not chosen. No further alternatives or
evaluation details are recorded in the sources; they are not invented here.

## Consequences

- **Accepted:** `PF-T15` implements the S3 adapter with `aws-sdk-s3`; production code must contain no product
  name (the `PF-T15` done-when grep applies).
- **Accepted:** the object store adapter remains behind the `ums-object-store` interface; modules do not see
  the client crate.
- **To watch:** `aws-sdk-s3` is a large dependency tree; license and `cargo-deny` checks apply in `PF-T22`
  and stage 7. Object Lock/WORM behaviour is a container/SAD-OI-23 question, not a crate decision.
- **To watch:** the test container is SeaweedFS (`DEC-PF-09`); Ceph RGW is the production WORM fallback.

## Open items

- `SAD-OI-23`: production/WORM validation remains open (owner: Product Owner) and is not settled by this ADR.

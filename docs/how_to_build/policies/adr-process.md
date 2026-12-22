# Architecture Decision Records — process and index

> **Class:** Policy (explanation + gate) · **Obligation:** Mixed — **MUST** = mandatory, **SHOULD** = recommended.
> **Canonical owner:** `docs/how_to_build/policies/adr-process.md` — the ADR process, numbering rules and index.
> **Authority:** SAD v3.2 §26 (Architecture Decision Record), §10.2 (repository layout). **Owner task:** DOC-01 (M7).

> **Relocated 2026-12-10 (documentation restructuring).** The ADR files themselves live in
> `docs/where_we_are/others/decisions/adr/`, the index of SAD decisions and ADR numbers is this file, and the blank
> structure is `docs/how_to_build/templates/adr-template.md`. The statements below about the record set were accurate
> when recorded and are unchanged.

Related: `docs/how_to_build/standards/naming-conventions.md` (ADR filename rule),
`docs/how_to_build/standards/terminology.md` (decision states), `docs/how_to_build/templates/adr-template.md`.

An ADR folder holds one Architecture Decision Record (ADR) per decision. The **content of each
decision is owned by the SAD**; this index records only what the SAD states and whether the ADR
file exists yet. Nothing here creates, changes or interprets a decision.

> **Status of the record set (updated 2026-12-21, `PF-T00`):** none of the SAD ADR-01..ADR-38 per-decision files
> has been written; the SAD carries those decisions in §26.1. One engineering ADR exists and is
> approved by the owner: `adr-0001-timer-recurrence-semantics.md` (Option A, 2026-12-18). PF ADR
> numbers `ADR-39..ADR-52` are allocated by the owner decision of 2026-12-18 (`CF-PF-12`) and their
> **14 files were written at `PF-T00` on 2026-12-21**, each with status `Approved` because the
> underlying `DEC-PF` decisions were already approved by the owner in
> `docs/where_we_are/others/decisions/pf-decisions-log.md`. The file names follow SAD §10.2 and the
> template (`ADR-<NN>-<topic>.md`); the earlier name-format discrepancy with `docs/README.md` was
> resolved on 2026-12-21 in favour of SAD §10.2 (`adr-0001-timer-recurrence-semantics.md` stays as
> a grandfathered exception). An ADR number appearing in a table does **not** by itself mean its
> file exists. Check the "File present" column, not the row.

## Numbering rules (SAD v3.2 §26.2, quoted)

- A number is not reused.
- ADR-13, ADR-14, ADR-18, ADR-19, ADR-26, and ADR-27 are consumed numbers [To be completed: their content].
- The format: the context, then the decision, then the alternatives, then the consequences.

## Decisions recorded in SAD v3.2 §26.1

Status values are copied **verbatim** from §26.1. `—` means the SAD assigns no status. A `[Gate]`
G-x is an operating condition, not a change of decision status (SAD §0.5).

| ADR | Decision (SAD §26.1) | Status (SAD §26.1) | File present |
|---|---|---|---|
| ADR-01 to ADR-04, ADR-06 to ADR-09, ADR-11, ADR-12 | The historical content is not present in the available text of 3.1; it cannot be restored without the archive of versions 1.1 and 2.0 or the original ADR files | — | No — content unavailable, must not be invented |
| ADR-05 | The single writer | [Approved], G-EVT | No |
| ADR-10 | The exam with disconnection | [Proposed], G-OFF | No |
| ADR-15 | API guidelines | [Proposed] | No |
| ADR-16 | Recovery | [Proposed], G-DR | No |
| ADR-17 | Authentication | [Proposed], G-SEC | No |
| ADR-20 | A single binary | [Proposed] | No |
| ADR-21 | Cross-language data correctness | [Proposed] | No |
| ADR-22 | Eligibility | [Proposed] | No |
| ADR-23 | Read routing | [Proposed] | No |
| ADR-24 | Templates | [Proposed] | No |
| ADR-25 | The pilot profile | [Proposed] | No |
| ADR-28 | In-process communication | [Proposed] | No |
| ADR-29 | Flutter | [Proposed], G-MOB | No |
| ADR-30 | Web | [Proposed] | No |
| ADR-31 | Keys | [Proposed] | No |
| ADR-32 | The S3 interface | [Proposed] | No |
| ADR-33 | Tickets | [Proposed] | No |
| ADR-34 | Institutional devices | [Proposed] | No |
| ADR-36 | Repository organization | [Proposed] | No |
| ADR-37 | Contracts | [Proposed] | No |
| ADR-38 | Migrations | [Proposed] | No |

## Consumed and reserved numbers (SAD v3.2 §26.1, §26.2)

These numbers are **not available** for a new decision. They are recorded here so the next author
does not reuse them.

| Number | State per SAD | Note |
|---|---|---|
| ADR-13, ADR-14, ADR-18, ADR-19, ADR-26, ADR-27 | Consumed | §26.2: "consumed numbers [To be completed: their content]". Content is an open item owned by the SAD, not by this index. |
| ADR-35 | Reserved | §26.1 status `—`. SAD §0.7 change-log row Y-18 records it was reserved in v3.1 in case ADR-31 was renumbered. Do not reuse. |

The highest number in use is **ADR-38**. The next free number is therefore **ADR-39**. The earlier
rule that allocating it required a separate owner decision and a SAD update was resolved by the
owner decision of 2026-12-18 (`CF-PF-12`), below.

## Allocation process for new ADR numbers (owner decision 2026-12-18, `CF-PF-12`)

1. New numbers are allocated **sequentially after ADR-38** (`ADR-39`, `ADR-40`, …) in the order the
   decisions are opened; numbers already used in this index are never reallocated.
2. Consumed numbers (`ADR-13`, `ADR-14`, `ADR-18`, `ADR-19`, `ADR-26`, `ADR-27`) and the reserved
   number `ADR-35` are never reused.
3. Each allocation is recorded in the table below in the same change that opens the ADR file.
4. A new ADR file is `Proposed` until the Product Owner approves the decision in writing; after
   written owner approval the ADR status becomes `Approved`.
5. The decision content and status remain owned by the relevant authority; for PF platform
   decisions, the owner-approved decision is logged in
   `docs/where_we_are/others/decisions/pf-decisions-log.md`. An ADR file restates the decision with
   context, alternatives and consequences; it does not create or change a decision.

### PF ADR numbers allocated (files written at `PF-T00`, 2026-12-21)

| ADR | PF decision | Topic | Decision status | File present |
|---|---|---|---|---|
| ADR-39 | `DEC-PF-01` | JOSE / COSE / CBOR libraries and independent reference | `APPROVED` (2026-12-18) | Yes — `ADR-39-jose-cose-cbor-libraries.md` |
| ADR-40 | `DEC-PF-02` | Rust Valkey client (`redis` 1.8.x) | `APPROVED` (2026-12-19) | Yes — `ADR-40-rust-valkey-client.md` |
| ADR-41 | `DEC-PF-03` | Identity security-table location (fixtures now, tables in P1) | `APPROVED` (2026-12-18) | Yes — `ADR-41-identity-security-table-location.md` |
| ADR-42 | `DEC-PF-04` | Consumer backoff schedule | `APPROVED` (2026-12-18) | Yes — `ADR-42-consumer-backoff-schedule.md` |
| ADR-43 | `DEC-PF-05` | Idempotency table placement | `APPROVED` (2026-12-18) | Yes — `ADR-43-idempotency-table-placement.md` |
| ADR-44 | `DEC-PF-06` | Previous Nonce window | `APPROVED` (2026-12-18) | Yes — `ADR-44-dpop-previous-nonce-window.md` |
| ADR-45 | `DEC-PF-07` | S3 client crate (`aws-sdk-s3`) | `APPROVED` (2026-12-18) | Yes — `ADR-45-s3-client-crate.md` |
| ADR-46 | `DEC-PF-08` | SBOM tool and temporary CI registry | `APPROVED` (2026-12-18) | Yes — `ADR-46-sbom-tool-and-ci-registry.md` |
| ADR-47 | `DEC-PF-10` | Metric names | `APPROVED` (2026-12-18) | Yes — `ADR-47-metric-names.md` |
| ADR-48 | `DEC-PF-11` | Signing/ticket key rotation propagation | `APPROVED` (2026-12-18) | Yes — `ADR-48-key-rotation-propagation.md` |
| ADR-49 | `DEC-PF-12` | Audit chainer lease | `APPROVED` (2026-12-18) | Yes — `ADR-49-audit-chainer-lease.md` |
| ADR-50 | `DEC-PF-13` | Failpoint mechanism | `APPROVED` (2026-12-18) | Yes — `ADR-50-failpoint-mechanism.md` |
| ADR-51 | `DEC-PF-15` | OpenBao outage behaviour for object operations | `APPROVED` (2026-12-18) | Yes — `ADR-51-openbao-outage-object-operations.md` |
| ADR-52 | `DEC-PF-16` | Concurrency quota vs authentication order | `APPROVED` (2026-12-18) | Yes — `ADR-52-middleware-quota-before-authentication.md` |

`DEC-PF-09` and `DEC-PF-14` have no ADR number assigned in the PF register.

## How to add an ADR (once authorised)

1. Copy `docs/how_to_build/templates/adr-template.md` to `ADR-<NN>-<topic>.md` in
   `docs/where_we_are/others/decisions/adr/`, using the next free number from the table above and the filename
   rule in `docs/how_to_build/standards/naming-conventions.md`.
2. The SAD (§26.1) is the authority for the decision text and status; an ADR file restates it and
   adds the context, alternatives and consequences §26.2 requires. An ADR file MUST NOT introduce a
   decision the SAD does not carry, and MUST NOT change a status.
3. Update this index in the same change: fill "File present" and add the number to the consumed
   table only if the SAD records it as consumed.

## Related

- `docs/what_to_build/SAD/SAD_v3.2.md` §26 — the decisions (authoritative).
- `docs/how_to_build/standards/naming-conventions.md` — ADR filename convention and the grandfathered exception.
- `docs/how_to_build/standards/terminology.md` — decision states.
- `docs/where_we_are/others/decisions/phase0-decisions-log.md` — Phase 0 **governance** decisions
  (DEC-01..DEC-17). This is a different record from the architecture ADRs above; do not conflate the
  two numbering schemes.
- `docs/how_to_build/templates/adr-template.md` — the file structure per §26.2.
- `docs/where_we_are/others/decisions/adr/` — the folder where written ADR files live. It currently contains
  `adr-0001-timer-recurrence-semantics.md` (a pre-existing engineering ADR whose own
  status is *approved by the owner on 2026-12-18 (Option A, replay-all)*; it is **not** one of the
  SAD §26.1 numbers) and the 14 PF ADR files `ADR-39..ADR-52` written at `PF-T00` (2026-12-21).
- `docs/where_we_are/others/decisions/pf-decisions-log.md` — owner decisions for PF, including the
  resolutions behind the allocated ADR-39..ADR-52 numbers.

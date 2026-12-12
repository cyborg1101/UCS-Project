# Architecture Decision Records — process and index

**Owner task:** DOC-01 (M7). **Authority:** SAD v3.2 §26 (Architecture Decision Record), §10.2 (repository layout).

> **Relocated 2026-12-10 (documentation restructuring).** This index used to live at `docs/how_to_build/policies/adr-process.md`;
> it is now the ADR process guideline. The ADR files themselves live in `docs/where_we_are/others/decisions/adr/`
> and the blank structure is `docs/how_to_build/templates/adr-template.md`. The statements below about
> the record set (none written) were accurate when recorded and are unchanged.

An ADR folder holds one Architecture Decision Record (ADR) per decision. The **content of each
decision is owned by the SAD**; this index records only what the SAD states and whether the ADR
file exists yet. Nothing here creates, changes or interprets a decision.

> **Status of the record set: none of the ADR files below has been written.** The SAD carries the
> decisions in §26.1; the per-file records (context → decision → alternatives → consequences per
> §26.2) are a later deliverable. An ADR file appearing in this table does **not** mean it exists.
> Check the "File present" column, not the row.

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

The highest number in use is **ADR-38**. The next free number is therefore **ADR-39**; allocating it
requires an owner decision and a SAD update, neither of which this index may perform.

## How to add an ADR (once authorised)

1. Copy `TEMPLATE.md` to `ADR-<NN>-<topic>.md`, using the next free number from the table above.
2. The SAD (§26.1) is the authority for the decision text and status; an ADR file restates it and
   adds the context, alternatives and consequences §26.2 requires. An ADR file must not introduce a
   decision the SAD does not carry, and must not change a status.
3. Update this index in the same change: fill "File present" and add the number to the consumed
   table only if the SAD records it as consumed.

## Related

- `docs/what_to_build/SAD/SAD_v3.2.md` §26 — the decisions (authoritative).
- `docs/where_we_are/others/decisions/phase0-decisions-log.md` — Phase 0 **governance** decisions
  (DEC-01..DEC-17). This is a different record from the architecture ADRs above; do not conflate the
  two numbering schemes.
- `docs/how_to_build/templates/adr-template.md` — the file structure per §26.2.
- `docs/where_we_are/others/decisions/adr/` — the folder where written ADR files live. It currently contains
  exactly one: `adr-0001-timer-recurrence-semantics.md`, a pre-existing engineering ADR whose own
  status is *proposed, awaiting the owner*. It is **not** one of the SAD §26.1 numbers.

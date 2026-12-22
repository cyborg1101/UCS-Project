# ADR-<NN> — <Decision title>

> **Class:** Template (reference) · **Obligation:** Required fields are mandatory; guidance in *italics* is
> non-normative and deleted when copied. **Canonical rules:** `docs/how_to_build/policies/adr-process.md` and `docs/how_to_build/standards/naming-conventions.md`.

> **Template.** Copy this file to `ADR-<NN>-<topic>.md`. Fill every section; delete the guidance
> text in *italics*. The decision text and its status come from SAD v3.2 §26.1 — an ADR file
> restates a decision the SAD already carries. It does **not** create a new decision and does not
> change a status. Register the number in `docs/how_to_build/policies/adr-process.md` before writing.

| Field | Value |
|---|---|
| ADR number | ADR-<NN> |
| Title | <short decision title> |
| Status | <verbatim from SAD §26.1, e.g. `[Proposed], G-DR`> |
| Gate | <G-x if SAD §26.1 carries one, otherwise "none"> |
| Date recorded | <YYYY-MM-DD — date this file was written, not the decision date> |
| Owner | <Product Owner \| architecture team — per SAD §0.3/§26> |
| Supersedes / superseded by | <ADR-nn \| none> |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1 (and the sections that motivate it) |

## Context

*What situation forces a decision? Facts only: constraints, the section of the SAD that applies, and
the requirement or risk that makes the choice necessary. Do not restate the whole architecture.*

## Decision

*The decision, in the SAD's own terms. Quote §26.1 for the one-line statement, then state what it
means concretely. If the SAD says something different from this document, the SAD wins and the
conflict is recorded under "Open items" — not resolved here.*

## Alternatives considered

*The options that were weighed, and why each was rejected. An ADR with one option is not an ADR
(SAD §26.2 requires the alternatives). If the historical alternatives are not recorded anywhere,
say so — do not invent them.*

## Consequences

*What becomes easier, what becomes harder, what new obligations follow (gates, runbooks, tests,
migrations), and what remains open. Separate "consequences accepted" from "consequences to watch".*

## Open items

*Anything this ADR cannot settle, with its owner and the SAD identifier that tracks it
(e.g. an `SAD-OI-xx`, a `DEC-xx`, or a `SP-xx`). "None" is a valid entry; silence is not.*

---

## Convention note (resolved 2026-12-21)

SAD v3.2 §10.2 shows `docs/where_we_are/others/decisions/adr/ADR-05-single-event-writer.md ... ADR-38-migrations.md`
(uppercase `ADR-`, zero-padded two digits, kebab topic). An older `docs/README.md` note said
`adr-NNNN-<topic>.md`. The discrepancy was resolved on 2026-12-21 in favour of the binding SAD
v3.2 §10.2: new ADR files use `ADR-<NN>-<topic>.md`. The pre-existing engineering ADR
`adr-0001-timer-recurrence-semantics.md` is kept as a grandfathered exception (it is referenced by
tests and reports and has no SAD number); do not rename it.

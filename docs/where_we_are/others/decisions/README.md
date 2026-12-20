# `decisions/` — decision records

Two different records live here. They are **not** interchangeable and their numbering is unrelated.

| Path | Record | Scope | Status convention |
|---|---|---|---|
| `phase0-decisions-log.md` | Phase 0 **governance** decisions `DEC-01..DEC-17` | Execution protocol, authority, quarantine, gates | Each decision carries a **working value** marked `PENDING-CONFIRM` until the owner confirms in writing |
| `pf-decisions-log.md` | PF owner decisions (entry conditions `EN-02`/`EN-03`, `DEC-11`, `ADR-0001`, `CF-PF-11`/`12`, `DEC-PF-01..16`, `CR-02`, and `EN-04`/`EN-07` signed 2026-12-19) | Platform Foundations plan and conflicts | Dated owner decision; `APPROVED`, `[O]`, or `RESOLVED` |
| `phase1-scope-decision-2026-12-19.md` | Written Phase 1 scope decision required by Remediation Plan §11.4 (`EN-04`), including `AD-01` | Platform Foundations start condition | **APPROVED** 2026-12-19; signed on the owner's behalf under explicit owner instruction |
| `component-acceptance-2026-12-20.md` | Acceptance of all `in_building` records and move to `what_is_built/`; removal of the per-component owner signature requirement (resolves Q1) | Component acceptance policy and status lanes | **APPROVED** 2026-12-20 |
| `adr/adr-0001-timer-recurrence-semantics.md` | The only written **architecture** decision record | Timer recurrence semantics | Its own status: **approved by owner 2026-12-18 (Option A, replay-all)** |
| `adr/` (folder) | Where SAD-numbered ADR files will live (`ADR-05-…`, `ADR-38-…`) | Architecture decisions owned by SAD §26.1 | **Zero** SAD-numbered files exist yet; PF numbers `ADR-39..ADR-52` are allocated, files not written |

## The relationship, stated once

- The **SAD** (§26.1) owns the architecture decisions and their statuses. An ADR *file* restates one
  decision plus context, alternatives and consequences (§26.2). It may not create or change a decision.
- The **ADR index** is `../../../how_to_build/policies/adr-process.md`; the blank structure is
  `../../../how_to_build/templates/adr-template.md`.
- `phase0-decisions-log.md` is a **different** record with a different purpose: it logs the governance
  decisions that let Phase 0 execute at all. `DEC-15` (the recorded-allowlist decision that made
  `check-doc` pass) lives here, not in the ADR set.

## Why `adr-0001-…` is not in the SAD numbering

It predates the SAD's ADR register and describes a *behavioural* decision about timer recurrence that
the SAD does not number. Renaming it to `ADR-NN` would either invent a number move the SAD does not
authorise or collide with a consumed number. It is kept under its own name and linked from
`how_to_build/policies/adr-process.md`. The filename-format discrepancy (SAD `ADR-05-…` vs the
existing `adr-0001-…`) is recorded for the owner, not resolved silently.

## Rules

- A decision status change is the **owner's** act, recorded in the decision record itself and dated.
- `PENDING-CONFIRM` means exactly that. Do not treat a working value as a signed decision.
- Do not merge the two numbering schemes.

# Terminology

> **Class:** Standard (reference) · **Obligation:** Mandatory (**MUST**).
> **Canonical owner:** `docs/how_to_build/standards/terminology.md`. This file is the single canonical vocabulary for
> evidence labels, capability states, component lifecycle lanes and states, issue states, decision states and
> severity labels. Other documents MUST use these terms and MUST NOT redefine them.

Identifiers and numbering are a separate standard (`docs/how_to_build/standards/identifier-conventions.md`); file
names are in `docs/how_to_build/standards/naming-conventions.md`; ADR numbering and the ADR status wording owned by
the SAD are in `docs/how_to_build/policies/adr-process.md`.

## Evidence labels

Every claim that a check was performed MUST carry exactly one of these labels, and the label MUST be earned. How the
evidence is recorded (what a usable evidence line contains) is defined in `docs/how_to_build/standards/evidence-standard.md`.

| Label | Means | MUST carry |
|---|---|---|
| `PASS` | The check ran and succeeded | The exact command, the observed output, the date, the commit or tree state |
| `FAIL` | The check ran and failed | The exact command, the observed output — including the failure |
| `BLOCKED` | The check could not run | The specific blocker (missing tool, missing credential, missing environment) |
| `NOT RUN` | Nobody ran it | Nothing else. MUST NOT be dressed up as a weaker form of `PASS` |

## Capability states

A capability (a requirement, behaviour or component) is described by one or more of these states. They are
deliberately separate and MUST NOT be collapsed into "done". A component MAY be Implemented and never Verified; that
MUST be stated as such and MUST NOT be rounded up.

| State | Question | Evidence that establishes it |
|---|---|---|
| **Specified** | Does an authoritative document require it? | BRD / SAD / plan section |
| **Implemented** | Does the code, schema or config exist? | A path you can open |
| **Tested** | Does a meaningful test exercise it? | A test file that fails if the behaviour is broken |
| **Verified** | Was the check run, here, and did it pass? | Command + observed output + date + commit |
| **Released** | Is it deployed? | Deployment or release evidence |

## Component lifecycle lanes and states

A tracked plan component occupies **exactly one** lane at a time and has one state appropriate to that lane. The
four record files and the move rules are defined in `docs/how_to_build/policies/component-records.md`.

| Lane | Path | Meaning |
|---|---|---|
| `in_building` | `docs/where_we_are/in_building/<component>/` | Tracked component not yet accepted |
| `what_is_built` | `docs/where_we_are/what_is_built/<component>/` (nested under its plan, e.g. `.../rising_up/<mini-plan>/<component>/`) | Component accepted on recorded evidence |

There is **no** `blocked` lane and no third lane. Blocked is a state inside `properties.md`. A folder MUST NOT exist
in both lanes.

| State | Belongs to lane | Meaning |
|---|---|---|
| `active` | `in_building` | Work is underway |
| `blocked` | `in_building` | Work cannot progress; the blocker is recorded (metadata, not a folder) |
| `awaiting-acceptance` | `in_building` | Criteria are recorded and acceptance is pending |
| `accepted` | `what_is_built` | The component's acceptance criteria were verified at a recorded commit with recorded evidence |

Acceptance claims only the last row; it does not claim completeness, production readiness, release, or the absence
of issues outside the stated criteria (`docs/how_to_build/workflows/review-and-acceptance.md`).

## Issue states

Issue identifiers are permanent: a new issue MUST receive an ID that has never been used, and an ID MUST NOT be
reused or renumbered (`docs/how_to_build/standards/identifier-conventions.md`). Registration and closure are defined
in `docs/how_to_build/workflows/issue-handling.md` and `docs/how_to_build/policies/issue-closure.md`.

| State | Meaning |
|---|---|
| `OPEN` | Registered; the closure checklist does not yet hold. This is the state of a new issue |
| `DEFERRED` | Not being worked. MUST carry, in the row: approving owner, date, accepted risk and reopen condition |
| closed | The closure checklist holds on recorded evidence; the closed row keeps its evidence, commit, date and verifier |

There is **no** `PARTIAL` state. Record what is done **and** what remains in the row instead.

## Decision states

| State | Meaning |
|---|---|
| `accepted` | Decided by the owner and in effect. Cite the source, date and exact scope |
| `proposed` | Suggested but not in effect. MUST NOT be implemented as if accepted |
| `open` | An unresolved question. Record it as an open question; do not implement it |

These are the states of owner/governance decisions. ADR file status is different: it is copied verbatim from SAD
§26.1 and is owned by the SAD (`docs/how_to_build/policies/adr-process.md`).

## Severity labels

Templates in `docs/how_to_build/templates/` use four severity labels. The order is fixed; a severity is a recorded
judgement and a change to it is a record change, not a silent edit.

| Label | Order | Use when |
|---|---|---|
| `Critical` | highest | Tenant-isolation or security breach, data loss, or a defect that invalidates accepted scope |
| `High` | high | Blocks a required capability or acceptance criterion; no safe workaround |
| `Medium` | medium | Real defect or gap with a workaround, or a required safeguard is missing |
| `Low` | lowest | Minor or cosmetic; no behaviour, safety or evidence impact |

## Related

- `docs/how_to_build/standards/evidence-standard.md` — how evidence is recorded and what "enforcing" means.
- `docs/how_to_build/policies/component-records.md` — the four component records.
- `docs/how_to_build/policies/component-acceptance.md` — the acceptance gate.
- `docs/how_to_build/workflows/issue-handling.md` — issue registration.
- `docs/how_to_build/policies/issue-closure.md` — the closure gate.

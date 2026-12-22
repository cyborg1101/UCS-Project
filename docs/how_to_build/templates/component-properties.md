# <ComponentID> — <Component name>

> **Class:** Template (reference) · **Obligation:** Required fields are mandatory; guidance in *italics* is
> non-normative and deleted when copied. **Canonical rules:** `docs/how_to_build/policies/component-records.md`, `docs/how_to_build/policies/component-acceptance.md` and `docs/how_to_build/standards/terminology.md`.

> **Template.** Copy to `<component-id>/properties.md`. Delete guidance in *italics*. One component,
> one canonical folder, one status lane (`what_is_built/` or `in_building/`). Never both.

| Field | Value |
|---|---|
| Component ID | `<K-xx \| DB-xx \| CON-xx \| CI-xx \| DOC-xx \| ENF-xx \| …>` |
| Name | <short name> |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` §<n> |
| Parent Mini plan | `what_to_build/Mini_plans/<phase>/plan.md` §<n> |
| Status lane | `what_is_built` \| `in_building` |
| Status | `accepted` \| `active` \| `blocked` \| `awaiting-acceptance` |
| Owner | <role or person> |

## Purpose

*One paragraph: the capability this component provides and why the plan needs it.*

## Scope and boundaries

- **In scope:** <what this component owns>
- **Out of scope:** <what it deliberately does not do; name the component that does>

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `<ID>` | plan order / contract / schema / gate | `<path or command>` |

## Expected behaviour

*Observable behaviour a user or a caller can check. Behaviour, not implementation.*

## Acceptance criteria

*Verbatim from the plan where the plan states them. Each criterion must be checkable and each must
name the evidence that settles it.*

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | <criterion> | `<command>` → `<observed result>` |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/<phase>/plan.md` §<section>
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`

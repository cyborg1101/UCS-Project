# Workflow — start work

> **Class:** Workflow (how-to) · **Obligation:** Mandatory unless a step is marked *Recommended*.
> **Canonical owner:** `docs/how_to_build/workflows/start-work.md`. It applies the rules in `AGENTS.md` and the
> plans' execution protocol; it adds no new gate.

**Inputs:** the task or issue to work; a local checkout; access to `AGENTS.md`, the owning plan in `docs/what_to_build/`
and the current state in `docs/where_we_are/`.

**Outputs:** a recorded starting state (starting commit, branch, tree state), the identified owning plan and scope
state, and a claimed component record (or work record).

**Done when:** the starting state is appended to the component's `execution_log.md` (or the task's work record), the
owning plan and scope state are identified, and the record folder exists in exactly one lane.

## 1. Fix the starting state

```bash
git status --porcelain     # must be clean, or the dirty paths must be understood and preserved
git rev-parse HEAD         # record the commit you start from
git branch --show-current  # record the branch
```

You **MUST NOT** start a write task on top of unexplained uncommitted work.

## 2. Find the owning plan and component

| You are about to… | Read first |
|---|---|
| Build/change product behaviour | `docs/what_to_build/BRD/BRD.md` → `docs/what_to_build/SAD/SAD_v3.2.md` → `docs/what_to_build/General_plans/rising_up/rising_up.md` (§2 scope and phases, §5 phase detail, §8 open items) |
| Work a Phase 0 kernel task | `docs/what_to_build/Mini_plans/phase-0-kernel/plan.md` |
| Work a Phase 0 migration/gate task | `docs/what_to_build/Mini_plans/phase-0-remediation/plan.md` §7 |
| Work a Platform Foundations (`PF`) task | `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` |
| Pick up an open issue | `docs/where_we_are/remediation/Issues_tree.md` → its owning record |

## 3. Claim the lane

- If no component record exists for the unit you are about to track, create the folder in
  `docs/where_we_are/in_building/<component>/` with all four records from
  `docs/how_to_build/templates/component-*.md` as defined in
  `docs/how_to_build/policies/component-records.md` (all four **MUST** exist; never merged).
- If a record already exists in `docs/where_we_are/what_is_built/` and you are changing behaviour, see
  `docs/how_to_build/workflows/component-lifecycle.md` (re-open rules) before editing.

## 4. Record the start

Append a dated entry to the component's `execution_log.md` (or the work record) with the starting commit and goal. A
task with no starting state cannot be audited later (`docs/how_to_build/templates/component-execution-log.md`).

## 5. Then work

Follow `docs/how_to_build/workflows/review-and-acceptance.md` for how the work is proven,
`docs/how_to_build/workflows/issue-handling.md` for anything found broken, and
`docs/how_to_build/workflows/handoff.md` when handing to another role.

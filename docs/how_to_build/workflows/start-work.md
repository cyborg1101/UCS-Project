# Workflow — start work

Mirrors the rules already in `AGENTS.md`, `.opencode/context/handoff-protocol.md` and the remediation
plan's execution protocol (§0). It adds no new gate.

## 1. Fix the starting state

```bash
git status --porcelain     # must be clean, or the dirty paths must be understood and preserved
git rev-parse HEAD         # record the commit you start from
git branch --show-current  # record the branch
```

Never start a write task on top of unexplained uncommitted work.

## 2. Find the owning plan and component

| You are about to… | Read first |
|---|---|
| Build/change product behaviour | BRD → SAD → MVP plan (§2 decisions, §3 scope) |
| Work a Phase 0 kernel task | `what_to_build/Mini_plans/phase-0-kernel/plan.md` |
| Work a migration/gate task | `what_to_build/Mini_plans/phase-0-remediation/plan.md` §7 |
| Pick up an open issue | `where_we_are/remediation/Issues_tree.md` → its owning record |

## 3. Claim the lane

- If no component record exists for the unit you are about to track, create one from
  `how_to_build/templates/component-properties.md` in `where_we_are/in_building/<component>/`.
- If a record already exists in `what_is_built/` and you are changing behaviour, see
  `component-lifecycle.md` (re-open rules) before editing.

## 4. Record the start

Append a dated entry to the component's `execution_log.md` (or the work record) with the starting
commit and goal. A task with no starting state cannot be audited later.

## 5. Then work

Follow `review-and-acceptance.md` for how the work is proven, `issue-handling.md` for anything you
find broken, and `handoff.md` when handing to another role.

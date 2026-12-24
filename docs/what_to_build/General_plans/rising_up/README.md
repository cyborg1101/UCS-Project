# `General_plans/rising_up/` — the accepted general plan

| Document | Role |
|---|---|
| `rising_up.md` | **The accepted general plan** (MIP-BL v2.0): scope, phase names (`P0`, `PF`, `P1..P8`), delivery sequence, gates, conflict register `CF-01..CF-15`, change control. Status: **Approved** — `SIG-MIP` signed 2026-12-24; the owner's signature is at the end of the document. |
| `MVP_Implementation_Plan.md` | **Superseded, not approved** (owner decision 2026-12-24). Older plan kept as a historical record: its amendment log and decisions `D-1..D-10` as written. Do not use it for scope, decisions or sequencing. |
| `README.md` (this file) | Index and reading rules for the general plan. |

## Status (read from the documents, not invented here)

- `rising_up.md` is approved: `SIG-MIP` signed 2026-12-24 (`Ramez` / `cyborg1101`), recorded in
  `docs/where_we_are/others/decisions/sig-mip-and-general-plan-2026-12-24.md`.
- Items inside `rising_up.md` tagged `[O]` (open), `[CF]` (conflict), `[P]` (proposed) or `[AS]`
  (assumption) read as written: the signature approves the plan, not those items (§7, §8).
- `MVP_Implementation_Plan.md` is superseded and not approved; its body is kept as a historical record
  only, including its BAS-03 authority notice (the binding architecture is `../../SAD/SAD_v3.2.md`).
- Nothing in either plan is proof of implementation. A plan describes intended work.

## What `rising_up.md` is authoritative for

| Question | Answer source |
|---|---|
| Is this feature in the accepted scope? | §2 (scope and its distribution over phases), with BRD §3.1 and §6 |
| In what order is it delivered, and what is each phase called? | §2.2 (`P0`, `PF`, `P1..P8`), §4 (phase structure and dependencies), §5 (phase specification) |
| What conflicts exist between sources, and who settles them? | §7 (`CF-01..CF-15`) |
| What is open, blocking, or a launch barrier? | §8 (§8.2 start barriers, §8.3 launch barriers, §8.5 requested decisions) |
| How are phase plans derived? | §9 (`EP-Pn` / `TTP-Pn`, rules `DR-01..DR-04`) and §0.4 |

## What it is **not** authoritative for

- Overall remediation/migration execution detail → `../../Mini_plans/phase-0-remediation/plan.md`
- Phase 0 kernel task-level detail → `../../Mini_plans/phase-0-kernel/plan.md`
- `PF` phase task detail → `../../Mini_plans/phase-pf-platform-foundations/plan.md`
- Business behaviour and acceptance criteria → `../../BRD/BRD.md`
- Architecture shape → `../../SAD/SAD_v3.2.md`
- Whether a component is built → `../../../where_we_are/README.md`

## Relationship to the mini plans

```text
General_plans/rising_up/rising_up.md            # accepted general plan: scope, phases, sequence
        │
        ├── Mini_plans/phase-0-kernel/plan.md                 # P0 kernel, TDD, K-01..K-15
        ├── Mini_plans/phase-0-remediation/plan.md            # P0 migration/remediation, M0..M8
        └── Mini_plans/phase-pf-platform-foundations/plan.md  # PF, PF-T00..PF-T27
```

The two Phase 0 plans are companions, not duplicates: the kernel plan defines the kernel's test-first
acceptance detail; the remediation plan defines the migration of the repository onto SAD v3.2 and the
gates that enforce it. Each links to the other; neither is a copy.

## Changing this plan

An accepted-scope change is an owner act. Request it as a `CR-MIP-nnn` change request (plan §0.3),
record the decision and its date in a dated owner record under
`../../../where_we_are/others/decisions/`, and update the plan's own control block. Do not shrink or
expand scope by editing a plan to match what was built.

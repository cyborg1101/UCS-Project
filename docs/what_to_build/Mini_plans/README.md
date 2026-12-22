# `Mini_plans/` — phase-level plans

Mini plans break one General plan into the detail a phase needs: its components, their acceptance
criteria and the order they are built in. A mini plan is still a **plan**; it is never evidence that
its components are built.

| Folder | Plan ID | Document | Role | Status |
|---|---|---|---|---|
| `phase-0-kernel/` | `P0-KERNEL` | `plan.md` | Phase 0 kernel + platform, test-first (TDD), components `K-01..K-15` | Execution plan for Phase 0 (Phase 0 closed 2026-12-16; plan body not edited) |
| `phase-0-remediation/` | `P0-REMED` | `plan.md` | Phase 0 repository migration onto SAD v3.2, gates and exit criteria, tasks `M0..M8` | **Accepted execution plan v1.1** (owner activation 2026-12-04) |
| `phase-pf-platform-foundations/` | `PF` (`EP-PF` / `TTP-PF`) | `plan.md` | The next phase: Platform Foundations (`PF` in `rising_up` §2.2, `Phase 1` in the remediation plan — `K-03..K-12`, `NI-04..NI-06`), execution plan and TDD technical plan in one document, tasks `PF-T00..PF-T27`, exit criteria `XC-PF-01..XC-PF-15`; **v1.5** (`SIG-EP-PF` signed 2026-12-19; owner decisions of 2026-12-18 and 2026-12-19 applied; reconciled with `a681a5e`; read its "Reading guide for agents" first) | **Approved — `SIG-EP-PF` signed 2026-12-19** (on the owner's behalf under explicit owner instruction; entry conditions `EN-01..EN-07` all met; `EN-04` written Phase 1 scope decision in `docs/where_we_are/others/decisions/phase1-scope-decision-2026-12-19.md`; execution starts with `PF-T00`, `rising_up` §0.5) |

## Why the two Phase 0 plans are not one

They answer different questions about the same phase:

| | `phase-0-kernel` | `phase-0-remediation` |
|---|---|---|
| Question | What does the kernel do, and what proves it (tests first)? | How does the repository move onto SAD v3.2, and what enforces it? |
| Unit of work | `K-01..K-15` kernel/platform components | `M0..M8` milestones, `DB/CON/CI/DOC/ENF/GAT/VER` tasks |
| Success signal | Kernel acceptance tests + Phase 0 demo | `EC-01..EC-26` exit criteria with observed evidence |
| Owner | Kernel component owners | Product Owner (execution protocol §0) |

Neither supersedes the other. Both were moved unchanged; each carries its own authority notice and
cross-references the other. **Owner decision Q1 in the restructuring plan was resolved by keeping both
as distinct canonical plans** — the remediation plan is an accepted plan in its own right, not a work
log, and its execution record lives separately in
`../../where_we_are/what_is_built/rising_up/phase-0-remediation/execution_log.md`.

## Identifier ownership

- `K-01..K-15` — kernel plan. Component records: `../../where_we_are/what_is_built/rising_up/phase-0-kernel/`
  (the `where_we_are/in_building/` lane exists in policy, but the directory is currently absent — no
  active tracked component as of 2026-12-22).
- `M0..M8`, `MP-xx`, `DEC-xx`, `EC-xx`, `NI-xx`, `BAS-xx`, `DB-xx`, `CON-xx`, `CI-xx`, `DOC-xx`,
  `ENF-xx`, `GAT-xx`, `VER-xx`, `REP-xx`, `RST-xx`, `SPK-xx` — remediation plan.
- `PF-T00..PF-T27`, `IN-xx`, `OUT-xx`, `EN-xx`, `PFP-xx`, `XC-PF-xx`, `DEC-PF-xx`, `CF-PF-xx`,
  `R-PF-xx` — `phase-pf-platform-foundations/plan.md` (the PF phase plan).

Identifiers are **never renumbered** by documentation work. Where two schemes collide (see
`../README.md`), the collision is recorded, not resolved by rewriting history.

## Adding a mini plan

Only when a General plan gains a phase that needs its own component-level detail. Create
`Mini_plans/<phase-name>/plan.md`, assign a plan ID after mapping against the existing plans, and
register it here. Do not split an existing plan into two to fit the tree.

The phase folder takes the general plan's phase identifier in kebab-case where one exists:
`phase-0-*` for `P0`, and `phase-pf-platform-foundations/` for `PF` (`rising_up` §2.2 — the plan says
`Phase 1` in the remediation plan, but `PF` is the disambiguated name; see `CF-03`).


# Identifier conventions

> **Class:** Standard (reference) · **Obligation:** Mandatory (**MUST**).
> **Canonical owner:** `docs/how_to_build/standards/identifier-conventions.md` — which prefix belongs to which plan and
> the rule that IDs are never reused or renumbered. Issue states are in
> `docs/how_to_build/standards/terminology.md`; issue registration is
> `docs/how_to_build/workflows/issue-handling.md`; ADR numbering is in
> `docs/how_to_build/policies/adr-process.md`.

IDs are **inherited from the plans and the tracker**. Documentation work MUST NOT renumber them.

## Ownership of each prefix

| Prefix | Owned by | Meaning |
|---|---|---|
| `K-01..K-15` | `Mini_plans/phase-0-kernel/plan.md` | Phase 0 kernel/platform components |
| `K##-T##` | kernel plan | Test ids used as evidence, not components |
| `M0..M8` | `Mini_plans/phase-0-remediation/plan.md` | Migration milestones |
| `MP-01..MP-10` | remediation plan | Migration principles |
| `DEC-01..DEC-17` | remediation plan §9.2 | Open/recorded governance decisions |
| `EC-01..EC-26` | remediation plan §4.4 | Phase 0 exit criteria |
| `NI-01..NI-15` | remediation plan §4.5 | Deliberately not implemented |
| `BAS-01..BAS-05` | remediation plan | Baseline/reconciliation tasks |
| `DB-01..DB-08`, `CON-01..CON-04`, `CI-01..CI-03`, `DOC-01..DOC-05`, `ENF-01..ENF-02`, `GAT-xx`, `VER-xx`, `REP-xx`, `RST-xx`, `SPK-xx` | remediation plan §7 | Migration tasks |
| `SEC-xx`, `API-xx`, `MSG-xx`, `AUD-xx`, `KRN-xx`, `MIG-xx`, `REPO-xx`, `TST-xx` | `MASTER_REMEDIATION_TRACKER.md` | Review issues from the 2026-11-18 audit |
| `PF-T00..PF-T27` | `Mini_plans/phase-pf-platform-foundations/plan.md` | Platform Foundations (`PF`) phase tasks |
| `PFP-01..PFP-09`, `IN-01..IN-22`, `OUT-01..OUT-11`, `EN-01..EN-07`, `XC-PF-01..XC-PF-15`, `DEC-PF-01..DEC-PF-16`, `CF-PF-01..CF-PF-13`, `R-PF-01..R-PF-15` | PF phase plan | PF principles, scope items, entry conditions, exit criteria, decisions, conflicts, risks |
| `ISSUE-001..028` | `remediation/phase0/issues.md` | Phase 0 technical issue specifications |
| `ADR-NN` | SAD §26.1 | Architecture decisions |
| `SP-01..SP-08` | SAD §22.4 | Spikes |
| `SAD-OI-xx`, `CR-xx` | SAD §28 | Open items and change requests |

## Known collision — recorded, not resolved

`CI-01..CI-03` names **remediation tasks** (the pipelines `.github/workflows/ci.yml`, `nightly.yml`,
and the declared-not-implemented pipelines). `CI-01..CI-06` also names **review issues** in the Master
Tracker (e.g. "CI-01 — RLS gate does not cover every table"). These are different units that share a
prefix. Both schemes predate this reorganization and both are referenced by existing evidence, so
neither was renumbered.

**Rule while the collision stands:** in a component record, qualify the prefix when ambiguity is
possible — `plan:CI-01` (pipeline task) versus `tracker:CI-01` (review issue). Resolving the collision
is an owner decision; it is not a documentation edit.

## Rules

1. **Never reuse** an id, even if the item it named is closed, deferred or found not applicable.
2. **Never renumber** an existing id to make a new scheme tidier.
3. A new unit of work gets a new id from the plan that owns its prefix. If no prefix fits, raise the
   question rather than inventing one.
4. A record's folder name is its id where the id is stable (`phase-0-kernel`, `phase-0-remediation`).

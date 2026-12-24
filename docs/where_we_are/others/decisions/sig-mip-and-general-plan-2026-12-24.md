# SIG-MIP signature and general-plan replacement — owner decision of 2026-12-24

| Field | Value |
|---|---|
| Decision | Sign `SIG-MIP` on the general plan `rising_up.md` (MIP-BL v2.0); declare the older `MVP_Implementation_Plan.md` an old, non-approved plan; point the repository's general-plan references at `rising_up.md` |
| Resolves | `SIG-MIP` (rising_up §0.5); the unindexed general plan found during the 2026-12-24 reference check (no tracked issue ID) |
| Date | 2026-12-24 |
| Approving authority | Product Owner — Ramez (`cyborg1101`) |
| Signature | Recorded at the owner's direct instruction in the session of 2026-12-24; the signature is in the general plan itself (`rising_up.md`, final section `توقيع الاعتماد (SIG-MIP)`) |
| Status | `APPROVED` in writing |
| Sources | `docs/what_to_build/General_plans/rising_up/rising_up.md` §0 (control block, §0.5 sign-off points), §7 (CF register), §8 (decisions and open items); `docs/what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md`; `AGENTS.md` §2; `.opencode/context/source-map.md` |

## 1. Owner instruction (2026-12-24)

The Product Owner instructed, in session, that:

1. the status of the accepted general plan be `معتمدة` (approved) with the owner's signature at the
   bottom of the document — «غير حالتها فورا الى معتمدة مع اضافة توقيعي بالاسفل»;
2. the references to the accepted general plan in the repository's agent configuration, context,
   skills, workflows, templates, indexes and component records be updated to `rising_up.md`;
3. `MVP_Implementation_Plan.md` is «خطة قديمة و غير معتمدة» (an old, non-approved plan).

## 2. Decision

1. **`SIG-MIP` signed 2026-12-24.** `docs/what_to_build/General_plans/rising_up/rising_up.md`
   (MIP-BL v2.0) is the **approved general plan** — the official baseline for accepted scope, phase
   naming (`P0`, `PF`, `P1..P8`), delivery sequence, gates and the conflict register `CF-01..CF-15`.
   The signature block is at the end of that document.
2. **`MVP_Implementation_Plan.md` is superseded and not approved.** It is no longer authoritative for
   scope, decisions or sequencing. Its body is kept unchanged as a historical record (amendment log,
   `D-1..D-10` as written). No new work may be based on it.
3. **The signature does not resolve open items.** Items recorded in `rising_up.md` §7 and §8 remain as
   recorded (for example `CF-04`, `OI-01`, `OI-02`, `P-1`, and the launch barriers in §8.3). The items
   already closed by earlier owner decisions stay closed (`SAD-OI-13`, `SAD-OI-19` on 2026-12-18;
   `AD-01` on 2026-12-19 — `phase1-scope-decision-2026-12-19.md`).
4. **References updated** (documentation only; no source, migration, contract or test changed):
   - agent configuration: `AGENTS.md`, `.opencode/agents/ucs-orchestrator.md`,
     `ucs-requirements-analyst.md`, `ucs-architect.md`, `ucs-devops-documentation.md`;
   - context/skill/workflow/commands: `.opencode/context/source-map.md`,
     `.opencode/context/handoff-protocol.md`, `.opencode/context/repository-map.md`,
     `.opencode/skills/ucs-project-context/SKILL.md`,
     `.opencode/workflows/feature-development.md`, `.opencode/workflows/architecture-review.md`,
     `.opencode/commands/ucs-feature.md`, `.opencode/commands/ucs-architecture-review.md`,
     `.opencode/commands/ucs-module-task.md`, `.opencode/README.md`;
   - method: `docs/how_to_build/workflows/start-work.md`, `docs/how_to_build/templates/plan.md`,
     `docs/how_to_build/templates/component-properties.md`,
     `docs/how_to_build/standards/naming-conventions.md`;
   - indexes: `docs/README.md`, `docs/what_to_build/README.md`,
     `docs/what_to_build/General_plans/rising_up/README.md`, `README.md` (root),
     `docs/where_we_are/README.md` (A5 row), `docs/where_we_are/others/decisions/README.md`;
   - component records: the `Parent General plan` field in the 18 `properties.md` records under
     `docs/where_we_are/what_is_built/rising_up/**` and
     `docs/where_we_are/in_building/ums-object-store/properties.md`, plus the plan-parent row of
     `what_is_built/rising_up/phase-0-kernel/properties.md`.

## 3. Approval / signature

| Role | Name | Signature | Date |
| --- | --- | --- | --- |
| Product Owner | Ramez | cyborg1101 | 2026-12-24 |

## 4. Not changed by this decision

- No BRD requirement, SAD §0.6 item, ADR, migration, contract, source file, test or gate was changed.
- Document precedence in `AGENTS.md` §2 ("Decision precedence") is unchanged; only the document that
  holds the accepted general plan changed.
- The Phase 0 plans (`phase-0-kernel`, `phase-0-remediation`) and the Phase 0 issue specification are
  unchanged.
- `PF` execution status is unchanged: this decision records governance of the general plan only.

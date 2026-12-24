---
name: ucs-project-context
description: UCS source-of-truth, repository navigation, implementation evidence and terminology. Load before any non-trivial task.
compatibility: opencode
metadata:
  project: UCS
  version: "2.0"
---

# UCS Project Context

1. Read `AGENTS.md` first.
2. Use `.opencode/context/source-map.md` to locate the authoritative document for the task and `.opencode/context/repository-map.md` as a snapshot navigation aid. Re-check live files before relying on either map.
3. Accepted scope/phases/sequencing (general plan): `docs/what_to_build/General_plans/rising_up/rising_up.md` (MIP-BL v2.0, `SIG-MIP` signed 2026-12-24). The older `MVP_Implementation_Plan.md` is superseded and not approved — historical record only.
4. Business behavior and acceptance criteria: `docs/what_to_build/BRD/BRD.md`.
5. Binding target architecture (SAD v3.2): `docs/what_to_build/SAD/SAD_v3.2.md`.
6. Phase 0 execution detail: `docs/what_to_build/Mini_plans/phase-0-kernel/plan.md`.
7. Technical remediation specification: `docs/where_we_are/remediation/phase0/issues.md`; verify each issue against current code before calling it open or fixed.
8. Recorded remediation status (all phases): `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md`; it is the central status record, not proof of a fix. Historical audits are under `docs/where_we_are/others/audits/`, and execution evidence is under `docs/where_we_are/others/engineering_records/`.
9. `README.md` is a dated status snapshot, not proof of current implementation. Source, migrations, tests, package scripts and executed outputs establish implementation evidence.
10. Former SAD v3 and SSD files are absent from this snapshot. Do not cite or reconstruct them. If needed, report the missing source.
11. Distinguish specified, implemented, tested, verified and released. Do not infer implementation from documentation or file presence.
12. Do not copy product scope into Skills or generic agent prompts. Read the accepted scope source for each task and preserve the owner's approved MVP scope.

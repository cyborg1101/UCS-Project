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
3. Accepted MVP scope/sequencing: `docs/Implementation Plan/MVP_Implementation_Plan.md`.
4. Business behavior and acceptance criteria: `docs/BRD Document/BRD.md`.
5. Binding target architecture (SAD v3.2): `docs/architecture/SAD_v3.2.md`.
6. Phase 0 execution detail: `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md`.
7. Technical remediation specification: `docs/remediation/phase0/issues.md`; verify each issue against current code before calling it open or fixed.
8. Recorded remediation status (all phases): `docs/remediation/MASTER_REMEDIATION_TRACKER.md`; it is the central status record, not proof of a fix. Historical audits are under `docs/remediation/audits/`, and execution evidence is under `docs/engineering/`.
9. `README.md` is a dated status snapshot, not proof of current implementation. Source, migrations, tests, package scripts and executed outputs establish implementation evidence.
10. Former SAD v3 and SSD files are absent from this snapshot. Do not cite or reconstruct them. If needed, report the missing source.
11. Distinguish specified, implemented, tested, verified and released. Do not infer implementation from documentation or file presence.
12. Do not copy product scope into Skills or generic agent prompts. Read the accepted scope source for each task and preserve the owner's approved MVP scope.

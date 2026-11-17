# UCS Source Map — Authority and Navigation

This file is a navigation aid. It does not replace the referenced documents and does not define product scope.

## Read by task type

| Task | Read first | Then inspect |
|---|---|---|
| New product feature | `docs/Implementation Plan/MVP_Implementation_Plan.md` | Exact BRD sections/FR/BR/AC in `docs/BRD Document/BRD.md`; relevant SAD sections in `docs/SAD Document/HLD/SAD_v2-1.md` |
| Requirement clarification | `docs/BRD Document/BRD.md` | MVP plan scope/decision table; identify open issues and contradictions |
| Architecture/module boundary | `docs/SAD Document/HLD/SAD_v2-1.md` | `.dependency-cruiser.cjs`, current module tree, public entry points, tests |
| Phase 0 task | `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md` | `docs/issues/phase0/issues.md`, implementation, tests, package scripts |
| Security/database issue | `docs/issues/phase0/issues.md` | Current migrations, DB tools, affected implementation and real-PostgreSQL tests |
| API/event contract | Accepted SAD and relevant BRD requirements | `db/schemas-contract/`, `tools/contracts/`, producer/consumer code and tests |
| Test/CI/release task | `package.json`, `vitest.config.ts`, `.dependency-cruiser.cjs` | Existing `tools/ci/` scripts and actual CI files (if present) |
| OpenCode configuration | `opencode.json`, `.opencode/agents/`, `.opencode/commands/`, `.opencode/skills/`, `.opencode/workflows/` | Official OpenCode documentation for the installed version |

## Authority rules

1. The accepted MVP plan controls accepted MVP scope and sequencing. Never shrink the owner's accepted scope based on an agent's preference.
2. The BRD controls business behavior and acceptance criteria, subject to explicit later owner decisions recorded in the accepted plan or an approved change.
3. SAD v2.1 is the accepted architecture source.
4. The Phase 0 plan controls Phase 0 execution detail, not product scope outside its remit.
5. The remediation issue file is a diagnostic specification. Verify each issue against the current code before calling it open, fixed, or not applicable.
6. README is a dated status/handoff snapshot. It is not a substitute for code/test evidence.

## Missing/obsolete source warning

The repository README says the old SAD v3 and the separate SSD file were removed. The MVP plan still contains historical references to SSD. Do not cite either deleted file as if it were present. Do not reconstruct missing SSD details from a similarly named resource or from memory. If a task depends on those details, report the missing source and request the original or an owner decision.

## Evidence rule

For any implementation-status statement, identify the exact source/migration/test/script and, where possible, run the relevant check. Keep these states separate:

- **Specified:** appears in an authoritative requirement/design.
- **Implemented:** corresponding code/schema exists.
- **Tested:** a meaningful test exercises it.
- **Verified:** the relevant test/check was run successfully in the current environment.
- **Released:** deployment/release evidence exists.

Do not collapse these into a single “done” label.

# UCS Engineering Records

This directory contains engineering execution material: environment guides, architecture decision records, verification reports and dated evidence about work actually performed.

It is not the source of product requirements, MVP scope, target architecture or issue status. Use `docs/BRD Document/`, `docs/SAD Document/`, `docs/Implementation Plan/` and `docs/remediation/` for those concerns.

## Contents

| Kind | Examples | Purpose |
|---|---|---|
| Environment guides | `agent-environment.md` | How the repository-local OpenCode environment is configured and operated. |
| Historical environment changes | `agent-environment-v2-changelog.md` | What changed in a previous environment revision. |
| Evaluation suite | `agent-evaluation.md` | Manual, repeatable agent-quality scenarios and limitations. |
| Architecture decision records | `adr-0001-*.md` | Proposed/accepted technical decisions with alternatives and consequences. Status inside the ADR governs. |
| Verification/hardening reports | `rls-threat-model.md`, `phase0-hardening-and-repository-hygiene-report.md` | Dated technical analysis and observed verification evidence. |
| Reorganization reports | `documentation-reorganization-report.md` | What documentation moved, which references changed and what was verified. |

## Rules

1. Evidence reports state what was actually run and observed. Mark unexecuted checks `NOT RUN` or `BLOCKED`; never infer `PASS`.
2. Reports are dated. Re-run relevant checks before relying on an old result.
3. ADRs record decisions; a `proposed` ADR is not an accepted decision. Do not implement an owner decision that is still open.
4. Do not put product requirements, accepted MVP scope or architecture specifications here; link to the authoritative document instead.
5. Issue status belongs in `docs/remediation/MASTER_REMEDIATION_TRACKER.md`, not in an engineering report.
6. Do not edit historical reports to change their conclusions. Add a dated follow-up report instead.

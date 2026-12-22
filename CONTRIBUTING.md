# Contributing

This repository is governed by `AGENTS.md`, the current execution plan
`docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` (v1.5), and the binding
architecture in `docs/what_to_build/SAD/SAD_v3.2.md`. The Phase 0 remediation and kernel plans are
closed historical plans (Phase 0 closed 2026-12-16).

## Ground rules

- Read `AGENTS.md` first. It defines the document precedence and the repository rules.
- Do not weaken RLS, grants, tests, or architecture gates to get a green build.
- The TypeScript kernel in `legacy/ts-kernel/` is a read-only oracle (MP-08). Do not add
  new code there. Do not build on it.
- Every behavioural change needs a test that would fail without it.
- A file existing is not evidence that a feature works. Report what was actually run.

## Workflow

1. Branch from `main`. Keep one concern per commit.
2. Fill in `.github/pull_request_template.md` completely.
3. Run the gates that apply to your change (see `.github/workflows/ci.yml`).
4. If you change a database migration, record the migration and its checksum impact.
5. If you change an architecture decision, add or update an ADR under `docs/where_we_are/others/decisions/adr/`.

## Commits and pushes

- Never force-push to `main`.
- Commit messages: `type(scope): summary`, for example `docs(plan): add §0 protocol`.

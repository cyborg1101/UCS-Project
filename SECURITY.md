# Security Policy

## Supported versions

The project is pre-release (Phase 0 closed 2026-12-16; PF in progress). Only the current `main` branch is supported.

## Reporting a vulnerability

Do not open a public issue for a security problem.

Report it privately to the repository owner through GitHub's private vulnerability
reporting (Security tab → "Report a vulnerability"). Include the affected path, steps to
reproduce, and the impact you observed.

## Scope notes

- Tenant isolation is enforced by PostgreSQL FORCE RLS and grants. An application-level
  check alone is not a security boundary.
- Audit hash-chain verification is not anchored externally (see ISSUE-005 in
  `docs/where_we_are/remediation/legacy-issue-register.md`). Do not treat audit tamper-evidence as
  tamper-proof against a superuser.
- Secrets must never be committed. Use `.env` files that are git-ignored.

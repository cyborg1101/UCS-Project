# Workflow: Architecture Review

Trigger for a new module, cross-module interaction, Kernel/Platform change, database ownership change, auth/tenant model change, event/API contract change, infrastructure proposal or significant dependency.

Canonical references:

- `docs/how_to_build/policies/adr-process.md` - ADR numbering, allocation process, consumed numbers and the ADR index.
- `docs/how_to_build/templates/adr-template.md` - the ADR file structure (SAD section 26.2).
- `docs/how_to_build/workflows/handoff.md` - handoff contract for the review output.
- `docs/how_to_build/standards/evidence-standard.md` - `PASS` / `FAIL` / `BLOCKED` / `NOT RUN` and the
  specified/implemented/tested/verified distinction.

This review is read-only. An ADR file is created or updated only after the owner approves the decision,
following `docs/how_to_build/policies/adr-process.md`.

1. Collect the exact proposal, business driver and requested decision.
2. Read `AGENTS.md`, binding SAD v3.2, the accepted general plan (`docs/what_to_build/General_plans/rising_up/rising_up.md`) and relevant BRD requirements.
3. Inspect current code, module tree, public facades, migrations, tests, `legacy/ts-kernel/.dependency-cruiser.cjs` (legacy oracle) and the Rust target-architecture gate `cargo xtask check-arch`.
4. Map module ownership, dependency direction, data ownership, trust boundaries and transaction boundaries.
5. Analyze security, consistency, retries/failure windows, observability, deployment, migration and backward-compatibility implications.
6. Compare at least one viable alternative for consequential decisions; include complexity and operational cost.
7. Classify each statement as accepted, proposed, open, implemented or verified. Identify the decision owner.
8. Propose the ADR only after the owner approves the decision; use
   `docs/how_to_build/templates/adr-template.md` and the numbering and allocation rules in
   `docs/how_to_build/policies/adr-process.md`. Do not allocate or reuse an ADR number outside that process.
9. Identify enforceable rules and propose legacy/ts-kernel/tests/checks rather than relying only on prompt instructions.
10. Return a read-only report with exact source references and unresolved questions.

No implementation starts while a material owner decision is unresolved. Do not relax existing dependency/security checks to make a proposal convenient.

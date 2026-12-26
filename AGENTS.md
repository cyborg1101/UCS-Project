# UCS — instructions for AI agents

Multi-tenant university management system: Rust modular monolith (`server/`), PostgreSQL 17, PgBouncer. `legacy/ts-kernel/` is a read-only TypeScript oracle.

## Sources (grep for the ID; do not read whole files)
- Behaviour: `docs/what_to_build/BRD/BRD.md`
- Architecture (binding): `docs/what_to_build/SAD/SAD_v3.2.md`
- Scope and order: `docs/what_to_build/General_plans/rising_up/rising_up.md` (`MVP_Implementation_Plan.md` is superseded)
- Current phase: `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md`
- Decisions, status, evidence: `docs/where_we_are/`
- Method: `docs/how_to_build/`

Precedence: observed code and tests for what exists; recorded owner decisions, then BRD/SAD, then plans for what should exist. On a material conflict, quote both and ask. Never shrink or expand scope yourself.

## Commands
Run `cargo` from `server/`; `just` from the root if installed.
- `cargo test -p <crate>` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check`
- `cargo xtask check-arch|check-sql|check-pools|check-runtime|check-secrets|check-contracts|check-legacy|check-doc|check-trace`
- `cargo xtask gen` · `cargo xtask vectors` · `cargo xtask migrate`
- Database tests need Docker; no linker or Docker means BLOCKED. Linux CI is the reference.

## Invariants
1. Modules talk only through `-api` crates or versioned events. Kernel and platform hold no business rules.
2. Tenant data only through `tenant_tx()`; FORCE RLS and least-privilege grants. Application filters are not isolation.
3. Never trust client tenant, user, role or ownership values.
4. Money is decimal, never `f64`. Time is UTC.
5. State change, audit, idempotency and outbox commit together.
6. No `unsafe`, `unwrap`, `expect`, `panic` in production code.
7. No hand edits to `contracts/generated/`, applied migrations or `legacy/`.
8. No new dependency or infrastructure without approval.

## Work
- Failing test first. PF phase: commit the red test before the production code.
- Full track for RLS, migrations, auth, money, audit, idempotency, events, contracts or cross-module changes; light track otherwise.
- Never weaken a test or gate. Never push, deploy, reset or drop without explicit approval. Do not log secrets or PII.
- After changing `opencode.json`, `.opencode/` or this file: `npm run check:agent-config` in `legacy/ts-kernel/`.
- Update `.opencode/context/` only when paths or layout changed.

## Done
Requirement mapped, tests meaningful, relevant gates actually run, review findings resolved. Report outcome, files, commands with PASS/FAIL/BLOCKED/NOT RUN, and gaps.

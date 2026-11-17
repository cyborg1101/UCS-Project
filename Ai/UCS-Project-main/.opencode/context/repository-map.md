# UCS Repository Map — Snapshot Navigation

This map describes the supplied repository snapshot, not a permanent architecture contract. Re-check the live tree before each task.

## Top-level areas

| Path | Current role |
|---|---|
| `apps/` | Reserved for deployable applications; the supplied snapshot contains only `.gitkeep`. |
| `libs/kernel/` | Request context, authentication context and tenant transaction boundary. |
| `libs/platform/audit/` | Audit append and verification services. |
| `libs/platform/messaging/` | Outbox, relay, consumer and event-envelope logic. |
| `libs/modules/sample/` | Sample/demo business module used by Phase 0 tests. |
| `libs/shared/` | Shared primitives: IDs, public IDs, Money, time, errors, i18n and logging. |
| `db/migrations/` | PostgreSQL schema, roles, grants, RLS and platform migrations. |
| `db/schemas-contract/` | Versioned JSON event schemas currently present in the snapshot. |
| `tests/integration/` | Real-PostgreSQL integration suites. |
| `tools/ci/` | Existing database/security/contract checks. |
| `tools/db/` | Migration and test-database tooling. |
| `tools/contracts/` | Contract conversion and compatibility helpers. |
| `tools/eslint-rules/` | Local lint rules, including the money-number guard. |
| `docs/BRD Document/` | Business requirements and supporting source material. |
| `docs/SAD Document/HLD/` | Accepted SAD v2.1 architecture document. |
| `docs/Implementation Plan/` | Accepted MVP and Phase 0 execution plans. |
| `docs/issues/phase0/` | Technical remediation specification. |
| `.opencode/agents/` | One primary orchestrator and specialist subagents. |
| `.opencode/skills/` | Reusable engineering skills, loaded on demand. |
| `.opencode/commands/` | User-invoked task entry points. |
| `.opencode/workflows/` | Multi-step engineering procedures. |
| `.opencode/templates/` | Structured briefs, handoffs and reports. |
| `.opencode/context/` | Navigation and agent-operating context; not a source of product requirements. |

## Important implementation facts to re-check

The README snapshot dated 2026-11-17 reports Phase 0 as partially complete. In the supplied tree:

- `apps/api` and `apps/worker` entry points are not present.
- `tools/ci/check-grants.ts`, `check-rls.ts`, `check-indexes.ts`, and `check-contracts.ts` exist.
- Package scripts also reference missing targets for pools, traceability, dev-auth, the module generator, and the Phase 0 demo. Inspect before running them.
- `vitest.config.ts` defines one test configuration and no named `unit`/`integration` projects, while package scripts refer to those project names. Do not assume those split scripts work.
- `.dependency-cruiser.cjs` permits `src/index.ts` in its module import exception. This is weaker than the intended public-facade-only rule.
- The only business module currently present is `sample`; planned academic and other product modules must not be treated as implemented.

These are snapshot observations. If files or scripts have changed, update this map only after verifying the current tree and tests.

## Key implementation entry points

- Request context: `libs/kernel/src/context/request-context.ts`
- Authentication context: `libs/kernel/src/context/authn.ts`
- Tenant DB boundary: `libs/kernel/src/db/tenant-database.ts`
- Idempotency: `libs/kernel/src/idempotency/`
- Audit: `libs/platform/audit/src/audit-service.ts`
- Messaging Outbox: `libs/platform/messaging/src/outbox.ts`
- Messaging Relay: `libs/platform/messaging/src/relay.ts`
- Messaging Consumer: `libs/platform/messaging/src/consumer.ts`
- Shared Money: `libs/shared/src/money.ts`
- Public IDs: `libs/shared/src/public-id.ts`
- Migrations: `db/migrations/`
- Integration tests: `tests/integration/`
- Migration runner: `tools/db/migrate.ts`
- Test DB helper: `tools/db/test-db.ts`

Do not infer that an entry point is production-ready merely because it exists. Read its implementation and tests.

---
name: ci-traceability-release
description: Maintains CI gates, requirements traceability and release evidence.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# CI, Traceability and Release
Use existing package scripts; inspect current `docs/traceability.json` and checker before editing. Tie BR/FR/AC/technical IDs to tests as repository expects. Run `npm run check` plus relevant specialist checks (grants, RLS, indexes, pools, money, traceability, dev-auth, contracts). Do not claim the aggregate check covers scripts not included in it. Build/release requires clean typecheck/lint/boundaries/tests/migrations/contracts and independent review. Do not deploy or run destructive migration commands without approval. Document exactly what was run and what was blocked.

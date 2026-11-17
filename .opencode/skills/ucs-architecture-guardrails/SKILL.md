---
name: ucs-architecture-guardrails
description: Enforces accepted UCS architecture, module boundaries, layering and executable-policy discipline.
compatibility: opencode
metadata:
  project: UCS
  version: "2.0"
---

# UCS Architecture Guardrails

- Preserve the Modular Monolith. Do not split into microservices or add infrastructure without an approved decision.
- `shared` is a leaf; `kernel` must not depend on business modules; `platform` must not depend on business modules.
- Modules consume other modules only through approved public facades (`*.public.ts`) or approved versioned event contracts.
- Kernel contains cross-cutting mechanisms, not business tables, balances, grades, eligibility or domain rules.
- Inspect `.dependency-cruiser.cjs` and run `npm run check:boundaries` when available. The current snapshot's rule permits `src/index.ts` as an exception; treat this as an enforcement gap, not as permission to add new imports through it.
- Inspect the actual repository before creating a layer/package. Do not infer a planned module exists.
- Architecture changes require impact analysis, failure-mode analysis, compatibility/rollout planning and normally an ADR. Never silently relax dependency rules.

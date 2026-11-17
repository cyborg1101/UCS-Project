---
name: ucs-architecture-guardrails
description: Enforces accepted UCS architecture, module boundaries and layering.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# UCS Architecture Guardrails
- Modular monolith; do not split into microservices without an approved decision.
- `shared` is a leaf; `kernel` must not depend on business modules; `platform` must not depend on business modules.
- Modules may consume another module only through its `*.public.ts` facade or approved events; no internal cross-module imports.
- Kernel contains cross-cutting mechanisms, not business tables, balances, grades, eligibility or domain rules.
- Use the existing `.dependency-cruiser.cjs` and `npm run check:boundaries` as executable policy.
- Inspect actual repository structure before creating a new layer or package.
- Architecture changes require impact analysis and normally an ADR; do not silently relax dependency rules.

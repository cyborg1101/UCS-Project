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
- Inspect `legacy/ts-kernel/.dependency-cruiser.cjs` and run `npm run check:boundaries` (from `legacy/ts-kernel/`) when available. Rust target-architecture boundaries are enforced by `cargo xtask check-arch` (run from `server/`). The live rule allows cross-module imports only through `*.public.ts` (`pathNot` is the same module `^libs/modules/$1/` plus `\\.public\\.ts$`), so `src/index.ts` is not an allowed cross-module import.
- Inspect the actual repository before creating a layer/package. Do not infer a planned module exists.
- Architecture changes require impact analysis, failure-mode analysis, compatibility/rollout planning and normally an ADR. Never silently relax dependency rules.

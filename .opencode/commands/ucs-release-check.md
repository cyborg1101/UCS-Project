---
description: Run release gates and report evidence.
agent: ucs-orchestrator
---

Change: $ARGUMENTS

Run `just check` if available, else its `cargo xtask` steps from `justfile`. Report each PASS/FAIL/BLOCKED/NOT RUN. No push or deploy. Acceptance: `docs/how_to_build/policies/component-acceptance.md`.

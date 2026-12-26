# UCS OpenCode environment
- **Active agents:** orchestrator, implementer (`ucs-backend-engineer`), QA, code reviewer, security. Five others are `disabled: true`, kept for the config gate.
- **Tracks:** light (`/ucs-quick`) and full (`/ucs-feature`).
- **Skills:** 9, loaded on demand.
- **Permissions:** shell asks by default; safe git and cargo commands are allowed. `cargo` runs project code, so this is not a sandbox.
- **Model:** none pinned.
- **After edits:** `cd legacy/ts-kernel && npm run check:agent-config`.
- **Rule of thumb:** add a rule only after an observed failure; prefer an `xtask` gate over prose.

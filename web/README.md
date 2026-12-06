# web/

React + pnpm frontend workspace.

**Owner task:** WEB-01..WEB-03 (M6). **Status:** structure implemented and verified.

## What exists

| Path | Role |
| --- | --- |
| `apps/admin`, `apps/proctor` | The two apps. Start page only: heading, one line of text, disabled button. |
| `packages/api-client` | Request descriptors for `/bff` and `/sync`. No I/O. |
| `packages/http` | The single transport (`createHttp`, `HttpError`). Re-exports the descriptor builders so apps need nothing else. |
| `packages/ui` | Framework-free element primitives. |
| `packages/i18n` | Arabic-first strings and RTL direction. |
| `packages/realtime` | WS ticket and frame types, and the two close codes §15.3 defines. |
| `packages/money-time` | Money as a decimal string, UTC timestamps. |
| `packages/tooling` | The boundary configuration the lint rules read. |
| `fixtures/` | One violating fixture per DR-W rule, plus a clean control. |

## Verified commands and results

```bash
cd web && pnpm install          # exit 0
pnpm lint                       # exit 0  (apps, packages, tests)
pnpm typecheck                  # exit 0  (whole-tree, no emit)
pnpm -r build                   # exit 0  9/9 projects
pnpm test                       # exit 0  8/8 tests
pnpm prove:boundaries           # exit 0  7/7 expectations
```

## DR-W1..W3 (SAD §10.5)

`eslint.config.js` implements the three rules locally so every failure names the rule:

- **DR-W1** no imports between features, or between the two apps
- **DR-W2** money never passes through `number` (ported from legacy `no-number-money.js`)
- **DR-W3** the API client is reached through `@ums/http` only, and no bare `fetch()`

`tests/prove-boundaries.mjs` asserts each violating fixture fails **on its expected rule**
— a failure for another reason does not count (plan §8.2). `pnpm lint` is deliberately
scoped to real code so the intentional fixture failures do not make the normal check red.

## Notes worth keeping

- Cross-package resolution goes through TypeScript **project references** (`composite`),
  not a `paths` shortcut. A `paths` mapping pulled sibling sources into each member's
  program and broke `rootDir` with TS6059.
- `HttpError` assigns its fields in the constructor body: Node's strip-only type erasure
  rejects TypeScript parameter properties.

import { defineConfig } from 'vitest/config';
import { resolve } from 'node:path';

const alias = {
  '@ucs/shared': resolve(__dirname, 'libs/shared/src/index.ts'),
  '@ucs/kernel': resolve(__dirname, 'libs/kernel/src/index.ts'),
  '@ucs/platform-audit': resolve(__dirname, 'libs/platform/audit/src/index.ts'),
  '@ucs/platform-messaging': resolve(__dirname, 'libs/platform/messaging/src/index.ts'),
  '@ucs/platform-files': resolve(__dirname, 'libs/platform/files/src/index.ts'),
  '@ucs/module-sample': resolve(__dirname, 'libs/modules/sample/src/index.ts'),
};

// Shared base for the `unit` and `integration` workspace projects
// (see vitest.workspace.ts). `include` is intentionally project-specific:
// workspace configs are merged with Vite's mergeConfig, which concatenates
// arrays, so a shared include would leak unit globs into the integration
// project.
export default defineConfig({
  resolve: { alias },
  test: {
    environment: 'node',
    globals: false,
    exclude: ['**/node_modules/**', '**/dist/**'],
    testTimeout: 30_000,
    hookTimeout: 120_000,
    pool: 'forks',
    poolOptions: { forks: { singleFork: true } },
    fileParallelism: false,
    sequence: { concurrent: false },
  },
});

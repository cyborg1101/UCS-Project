import { defineWorkspace } from 'vitest/config';

// Vitest 2.1.9 has no `test.projects` config field; named projects are
// declared through a workspace file. Both projects extend the shared
// settings in vitest.config.ts (aliases, node env, timeouts, forks,
// singleFork, fileParallelism, sequence).
export default defineWorkspace([
  {
    extends: './vitest.config.ts',
    test: {
      name: 'unit',
      include: [
        'libs/**/*.spec.ts',
        'apps/**/*.spec.ts',
        'tests/unit/**/*.spec.ts',
        'tests/*.spec.ts',
        'tools/**/*.spec.ts',
      ],
      exclude: [
        '**/node_modules/**',
        '**/dist/**',
        '**/*.int.spec.ts',
      ],
    },
  },
  {
    extends: './vitest.config.ts',
    test: {
      name: 'integration',
      include: ['tests/integration/**/*.int.spec.ts'],
      exclude: ['**/node_modules/**', '**/dist/**'],
    },
  },
]);

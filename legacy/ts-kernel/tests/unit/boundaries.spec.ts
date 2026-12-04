/**
 * [K-15 / ISSUE-012] Module boundary enforcement.
 *
 * The accepted architecture allows a module to be consumed ONLY through its
 * `*.public.ts` facade. These tests cruise a throw-away fixture tree with the
 * real `.dependency-cruiser.cjs` rule set, so a regression in the config (for
 * example re-allowing `index.ts`) fails here before it reaches CI.
 */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';

interface ForbiddenRule {
  name: string;
  severity: string;
  from: { path: string };
  to: { path: string; pathNot: string[] };
}

interface DependencyCruiserConfig {
  forbidden: ForbiddenRule[];
  options: Record<string, unknown>;
}

interface Violation {
  from: string;
  to: string;
  rule: { name: string };
}

interface CruisedModule {
  source: string;
  couldNotResolve?: boolean;
}

interface CruiseOutput {
  modules: CruisedModule[];
  summary: { violations: Violation[] };
}

interface CruiseApi {
  cruise: (
    files: string[],
    options: Record<string, unknown>,
  ) => Promise<{ output: CruiseOutput }>;
}

const REPO_ROOT = resolve(__dirname, '../..');
const RULE_NAME = 'no-module-to-module-except-public';
const requireCjs = createRequire(__filename);
const config = requireCjs(join(REPO_ROOT, '.dependency-cruiser.cjs')) as DependencyCruiserConfig;

const tempRoots: string[] = [];

afterEach(() => {
  for (const dir of tempRoots.splice(0)) {
    rmSync(dir, { recursive: true, force: true });
  }
});

function moduleA(): Record<string, string> {
  return {
    'libs/modules/a/src/internal.ts': 'export const internal = 1;\n',
    'libs/modules/a/src/a.public.ts': "export { internal } from './internal';\n",
    'libs/modules/a/src/index.ts':
      "export { internal } from './internal';\nexport * from './a.public';\n",
  };
}

function moduleBImporting(specifier: string): Record<string, string> {
  return {
    'libs/modules/b/src/index.ts': `import { internal } from '${specifier}';\nexport const b = internal;\n`,
  };
}

async function boundaryViolations(files: Record<string, string>): Promise<Violation[]> {
  const root = mkdtempSync(join(tmpdir(), 'ucs-boundaries-'));
  tempRoots.push(root);

  for (const [relative, contents] of Object.entries(files)) {
    const target = join(root, relative);
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, contents);
  }

  const { cruise } = (await import('dependency-cruiser')) as unknown as CruiseApi;
  const previousCwd = process.cwd();
  process.chdir(root);
  try {
    const result = await cruise(['libs'], {
      ...config.options,
      ruleSet: { forbidden: config.forbidden },
      validate: true,
    });

    const unresolved = result.output.modules.filter((module) => module.couldNotResolve);
    if (unresolved.length > 0) {
      throw new Error(
        `fixture has unresolved imports: ${unresolved.map((module) => module.source).join(', ')}`,
      );
    }

    return result.output.summary.violations;
  } finally {
    process.chdir(previousCwd);
  }
}

function describeViolation(violation: Violation): string {
  return `${violation.from} -> ${violation.to}`;
}

describe('[K-15 / ISSUE-012] module boundary enforcement', () => {
  it('rejects importing another module index.ts', async () => {
    const violations = await boundaryViolations({
      ...moduleA(),
      ...moduleBImporting('../../a/src/index'),
    });

    expect(violations.map(describeViolation)).toEqual([
      'libs/modules/b/src/index.ts -> libs/modules/a/src/index.ts',
    ]);
    expect(violations[0]?.rule.name).toBe(RULE_NAME);
  });

  it('allows importing another module *.public.ts facade', async () => {
    const violations = await boundaryViolations({
      ...moduleA(),
      ...moduleBImporting('../../a/src/a.public'),
    });

    expect(violations).toEqual([]);
  });

  it('rejects importing another module internal file', async () => {
    const violations = await boundaryViolations({
      ...moduleA(),
      ...moduleBImporting('../../a/src/internal'),
    });

    expect(violations.map(describeViolation)).toEqual([
      'libs/modules/b/src/index.ts -> libs/modules/a/src/internal.ts',
    ]);
    expect(violations[0]?.rule.name).toBe(RULE_NAME);
  });

  it('allows a module to import its own internals (the $1 backreference)', async () => {
    const violations = await boundaryViolations(moduleA());

    expect(violations).toEqual([]);
  });
});

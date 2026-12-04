import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
import {
  validateTraceability,
  type TraceabilityDoc,
} from '../../tools/ci/check-traceability';

const dirs: string[] = [];

function fixture(): string {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ucs-trace-'));
  dirs.push(dir);
  fs.writeFileSync(path.join(dir, 'plan.md'), '# plan\n');
  fs.writeFileSync(path.join(dir, 'impl.ts'), 'export const x = 1;\n');
  fs.writeFileSync(
    path.join(dir, 'x.spec.ts'),
    "import { it } from 'vitest';\nit('does the thing', () => {});\n",
  );
  return dir;
}

function doc(overrides: Partial<TraceabilityDoc['entries'][number]> = {}): TraceabilityDoc {
  return {
    entries: [
      {
        id: 'K-01',
        requirement: 'smoke',
        source: 'plan.md',
        implementation: ['impl.ts'],
        tests: [{ file: 'x.spec.ts', name: 'does the thing' }],
        ...overrides,
      },
    ],
  };
}

afterEach(() => {
  for (const dir of dirs.splice(0)) fs.rmSync(dir, { recursive: true, force: true });
});

describe('[K-15] check:traceability validation', () => {
  it('accepts a complete mapping', () => {
    const result = validateTraceability(fixture(), doc(), ['K-01']);
    expect(result.errors).toEqual([]);
  });

  it('fails a missing required id', () => {
    const result = validateTraceability(fixture(), doc(), ['K-01', 'AC-039']);
    expect(result.errors).toContain('required id is not covered: AC-039');
  });

  it('fails an unknown id', () => {
    const result = validateTraceability(fixture(), doc({ id: 'K-99' }), ['K-01']);
    expect(result.errors.some((e) => e.includes('not in the required'))).toBe(true);
  });

  it('fails a duplicate id', () => {
    const d = doc();
    d.entries.push({ ...d.entries[0]! });
    const result = validateTraceability(fixture(), d, ['K-01']);
    expect(result.errors.some((e) => e.includes('duplicate id'))).toBe(true);
  });

  it('fails a missing implementation file', () => {
    const result = validateTraceability(fixture(), doc({ implementation: ['nope.ts'] }), ['K-01']);
    expect(result.errors.some((e) => e.includes('implementation file does not exist'))).toBe(true);
  });

  it('fails a test name that is not in the file', () => {
    const result = validateTraceability(
      fixture(),
      doc({ tests: [{ file: 'x.spec.ts', name: 'invented test' }] }),
      ['K-01'],
    );
    expect(result.errors.some((e) => e.includes('test name not found'))).toBe(true);
  });

  it('fails an empty test list instead of passing vacuously', () => {
    const result = validateTraceability(fixture(), doc({ tests: [] }), ['K-01']);
    expect(result.errors).toContain('K-01: no tests');
  });
});

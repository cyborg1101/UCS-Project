#!/usr/bin/env node
// PF-T01 count check: every automated legacy Vitest test has a parity-matrix row.
// Runs `vitest list` for both workspace projects in legacy/ts-kernel (read-only)
// and compares the counts with the "Automated legacy tests" table in parity-matrix.md.
//
// Usage: node tools/dev/count-legacy-parity.mjs [--matrix PATH] [--json]

import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, '..', '..');
const LEGACY = join(ROOT, 'legacy', 'ts-kernel');
const VITEST = join(LEGACY, 'node_modules', 'vitest', 'vitest.mjs');

const args = process.argv.slice(2);
function argValue(name) {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : undefined;
}
const MATRIX = resolve(ROOT, argValue('--matrix') ?? 'docs/where_we_are/others/engineering_records/phase-pf/parity-matrix.md');
const AS_JSON = args.includes('--json');

if (!existsSync(VITEST)) {
  console.error(`BLOCKED: ${VITEST} is missing; run "npm ci" in legacy/ts-kernel first.`);
  process.exit(2);
}
if (!existsSync(MATRIX)) {
  console.error(`FAIL: matrix not found: ${MATRIX}`);
  process.exit(2);
}

function listProject(project) {
  const dir = mkdtempSync(join(tmpdir(), 'ucs-parity-'));
  const out = join(dir, 'list.json');
  try {
    execFileSync(process.execPath, [VITEST, 'list', '--project', project, '--json', out], {
      cwd: LEGACY,
      stdio: 'ignore',
    });
    return JSON.parse(readFileSync(out, 'utf8'));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function matrixRows(path) {
  const text = readFileSync(path, 'utf8');
  const start = text.indexOf('## Automated legacy tests');
  if (start < 0) throw new Error('section "## Automated legacy tests" not found');
  const rest = text.slice(start);
  const end = rest.indexOf('\n## ', 1);
  const section = end >= 0 ? rest.slice(0, end) : rest;
  const rows = section
    .split('\n')
    .filter((line) => line.startsWith('| `'));
  return rows.map((line) => {
    const cells = line.split('|').map((c) => c.trim());
    // | Legacy-ID | K | Given/When/Then | Source | Rust-Test-ID | Status | Decision |
    return {
      id: cells[1].replace(/`/g, ''),
      k: cells[2],
      source: cells[4].replace(/`/g, ''),
      rustTestId: cells[5],
      status: cells[6],
      decision: cells[7],
    };
  });
}

const unit = listProject('unit');
const integration = listProject('integration');
const rows = matrixRows(MATRIX);

const matrixUnit = rows.filter((r) => !r.source.includes('.int.spec.ts')).length;
const matrixIntegration = rows.filter((r) => r.source.includes('.int.spec.ts')).length;
const diffD = rows.filter((r) => r.status === 'DIFF-D');
const byDecision = {};
for (const r of diffD) {
  const key = r.decision.split(' — ')[0];
  byDecision[key] = (byDecision[key] ?? 0) + 1;
}
const uniqueIds = new Set(rows.map((r) => r.id));
const ok =
  rows.length === unit.length + integration.length &&
  matrixUnit === unit.length &&
  matrixIntegration === integration.length &&
  uniqueIds.size === rows.length;

const report = {
  matrix: MATRIX,
  vitest: { unit: unit.length, integration: integration.length, total: unit.length + integration.length },
  matrixRows: { unit: matrixUnit, integration: matrixIntegration, total: rows.length },
  uniqueLegacyIds: uniqueIds.size,
  diffDRows: diffD.length,
  diffDByDecision: byDecision,
  recordedPhase0Baseline: { unit: 159, integration: 220 },
  ok,
};

if (AS_JSON) {
  console.log(JSON.stringify(report, null, 2));
} else {
  console.log(`parity-matrix: ${relative(ROOT, MATRIX).replaceAll('\\', '/')}`);
  console.log(`vitest list: unit=${unit.length} integration=${integration.length} total=${unit.length + integration.length}`);
  console.log(`matrix rows: unit=${matrixUnit} integration=${matrixIntegration} total=${rows.length} (unique Legacy-IDs: ${uniqueIds.size})`);
  console.log(`recorded Phase 0 baseline (plan §3): unit=159 integration=220; live integration=${integration.length} (delta ${integration.length - 220})`);
  console.log(`DIFF-D rows: ${diffD.length}${Object.entries(byDecision).map(([k, v]) => `; ${k}=${v}`).join('')}`);
  console.log(ok ? 'PASS: matrix row count equals the automated it count' : 'FAIL: row count mismatch');
}
process.exit(ok ? 0 : 1);

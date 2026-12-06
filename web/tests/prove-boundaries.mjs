#!/usr/bin/env node
/**
 * Negative proof for the web boundary rules (EC-21).
 *
 * Every violating fixture must fail lint, and the failure must be the *expected* rule —
 * a failure for another reason does not count (plan §8.2). A clean fixture and the real
 * code must pass. Exits 1 if any expectation is not met.
 */
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '..');

/** [label, path, expected rule id, expected to fail?] */
const CASES = [
  ['DR-W1 cross-feature', 'fixtures/cross-feature', 'ums/no-cross-feature', true],
  ['DR-W1 cross-app', 'fixtures/cross-app', 'ums/no-cross-feature', true],
  ['DR-W2 money-number', 'fixtures/money-number', 'ums/money-not-number', true],
  ['DR-W3 http-bypass', 'fixtures/http-bypass', 'ums/http-only', true],
  ['clean control', 'fixtures/clean', null, false],
  ['real apps', 'apps', null, false],
  ['real packages', 'packages', null, false],
];

let failures = 0;

for (const [label, target, rule, shouldFail] of CASES) {
  const result = spawnSync('npx', ['eslint', target], {
    cwd: ROOT,
    encoding: 'utf8',
    shell: false,
  });
  const output = `${result.stdout ?? ''}${result.stderr ?? ''}`;
  const failed = result.status !== 0;
  const ruleHit = rule === null ? null : output.includes(rule);

  let ok;
  if (shouldFail) {
    ok = failed && ruleHit === true;
  } else {
    ok = !failed;
  }

  if (ok) {
    console.log(`PASS  ${label.padEnd(22)} exit=${result.status}${rule === null ? '' : `  rule=${rule}`}`);
  } else {
    failures += 1;
    console.log(`FAIL  ${label.padEnd(22)} exit=${result.status}  expected=${shouldFail ? 'failure' : 'pass'}${rule === null ? '' : ` on ${rule}`}`);
    for (const line of output.split('\n').slice(0, 8)) {
      if (line.trim() !== '') console.log(`        ${line}`);
    }
  }
}

console.log(
  failures === 0
    ? `\nweb boundary proof: PASS (${CASES.length}/${CASES.length} expectations met)`
    : `\nweb boundary proof: FAIL (${failures} unmet expectation(s))`,
);
process.exit(failures === 0 ? 0 : 1);

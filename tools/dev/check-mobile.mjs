#!/usr/bin/env node
/**
 * The mobile dependency-rule check (MOB-02, MOB-03).
 *
 * SAD §10.5 has three mobile rules, and Dart's own analyser cannot express any of them as
 * a package rule, so they are enforced here as a path/text check that runs with Node (the
 * Dart SDK is absent, and a check that needs the missing SDK would never run):
 *
 *   DR-M1  Kotlin or Java outside ums_native is prohibited
 *   DR-M2  a feature does not import from another feature
 *   DR-M3  the generated client contains only /bff and /sync
 *
 * Each rule has a violating fixture under mobile/fixtures/, and this script asserts the
 * failure is for the expected rule — a failure for another reason does not count.
 *
 * Exit 0 when the real tree is clean and every fixture fails as predicted; 1 otherwise.
 */
import { readdirSync, readFileSync, statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '../..');
const MOBILE = path.join(ROOT, 'mobile');

const KOTLIN_JAVA = new Set(['.kt', '.kts', '.java']);
const ALLOWED_PREFIXES = ['/bff', '/sync'];

/**
 * The anchors are resolved against the tree being scanned, never against the real
 * repository. A fixture tree must be judged by its own layout, otherwise every rule
 * silently inspects the real tree and the negative proof is meaningless.
 */
function anchors(root) {
  return {
    native: path.join(root, 'packages/ums_native'),
    api: path.join(root, 'packages/ums_api'),
  };
}

function walk(dir, out = []) {
  let entries;
  try {
    entries = readdirSync(dir, { withFileTypes: true });
  } catch {
    return out;
  }
  for (const entry of entries) {
    if (entry.name === '.dart_tool' || entry.name === 'build' || entry.name === 'node_modules') {
      continue;
    }
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(full, out);
    else if (entry.isFile()) out.push(full);
  }
  return out;
}

/** DR-M1 — no Kotlin/Java outside ums_native. */
function checkNativeLocation(files, root) {
  const { native } = anchors(root);
  const violations = [];
  for (const file of files) {
    if (!KOTLIN_JAVA.has(path.extname(file))) continue;
    const insideNative = file === native || file.startsWith(`${native}${path.sep}`);
    if (!insideNative) {
      violations.push({
        rule: 'DR-M1',
        file: path.relative(ROOT, file),
        message: 'Kotlin/Java is allowed only inside packages/ums_native',
      });
    }
  }
  return violations;
}

/** A feature root is any `lib/features/<name>/` directory. */
function featureOf(file) {
  const normalised = file.split(path.sep).join('/');
  const match = /\/lib\/features\/([^/]+)\//.exec(normalised);
  return match ? match[1] : null;
}

/** DR-M2 — a feature does not import from another feature. */
function checkFeatureImports(files) {
  const violations = [];
  for (const file of files) {
    if (path.extname(file) !== '.dart') continue;
    const self = featureOf(file);
    if (self === null) continue;
    const text = readFileSync(file, 'utf8');
    for (const match of text.matchAll(/^\s*(?:import|export)\s+['"]([^'"]+)['"]/gm)) {
      const specifier = match[1];
      const other = /\/features\/([^/]+)\//.exec(specifier);
      if (other !== null && other[1] !== self) {
        violations.push({
          rule: 'DR-M2',
          file: path.relative(ROOT, file),
          message: `feature \`${self}\` imports feature \`${other[1]}\` (${specifier})`,
        });
      }
    }
  }
  return violations;
}

/** DR-M3 — the client must contain nothing outside /bff and /sync. */
function checkEndpointFamilies(files, root) {
  const { api } = anchors(root);
  const violations = [];
  for (const file of files) {
    const insideApi = file.startsWith(`${api}${path.sep}`);
    if (!insideApi || path.extname(file) !== '.dart') continue;
    const text = readFileSync(file, 'utf8');
    // Absolute path literals are the only way a route can leak into the client.
    for (const match of text.matchAll(/['"](\/[a-zA-Z][^'"]*)['"]/g)) {
      const literal = match[1];
      const ok = ALLOWED_PREFIXES.some(
        (prefix) => literal === prefix || literal.startsWith(`${prefix}/`),
      );
      if (!ok) {
        violations.push({
          rule: 'DR-M3',
          file: path.relative(ROOT, file),
          message: `endpoint \`${literal}\` is outside ${ALLOWED_PREFIXES.join(' and ')}`,
        });
      }
    }
  }
  return violations;
}

function runAll(dir) {
  const files = walk(dir);
  return [
    ...checkNativeLocation(files, dir),
    ...checkFeatureImports(files),
    ...checkEndpointFamilies(files, dir),
  ];
}

/** [label, directory, expected rule or null for "must be clean"] */
const FIXTURES = [
  ['DR-M1 kotlin outside native', 'fixtures/kotlin-outside', 'DR-M1'],
  ['DR-M2 cross-feature', 'fixtures/cross-feature', 'DR-M2'],
  ['DR-M3 foreign endpoint', 'fixtures/foreign-endpoint', 'DR-M3'],
  ['clean control', 'fixtures/clean', null],
];

let failures = 0;

const real = runAll(MOBILE).filter(
  (violation) => !violation.file.startsWith(`mobile${path.sep}fixtures${path.sep}`),
);
if (real.length === 0) {
  console.log('check-mobile: PASS (mobile/ is clean: DR-M1, DR-M2, DR-M3)');
} else {
  failures += 1;
  console.log(`check-mobile: FAIL (${real.length} violation(s) in mobile/)`);
  for (const violation of real) {
    console.log(`  [${violation.rule}] ${violation.file}: ${violation.message}`);
  }
}

for (const [label, dir, expected] of FIXTURES) {
  const found = runAll(path.join(MOBILE, dir));
  const rules = [...new Set(found.map((violation) => violation.rule))];
  if (expected === null) {
    if (found.length === 0) {
      console.log(`  PASS  ${label.padEnd(28)} clean`);
    } else {
      failures += 1;
      console.log(`  FAIL  ${label.padEnd(28)} expected clean, got ${rules.join(',')}`);
    }
  } else if (rules.includes(expected)) {
    console.log(`  PASS  ${label.padEnd(28)} fails on ${expected}`);
  } else {
    failures += 1;
    console.log(`  FAIL  ${label.padEnd(28)} expected ${expected}, got ${rules.join(',') || 'nothing'}`);
  }
}

console.log(
  failures === 0
    ? `\ncheck-mobile: PASS (real tree clean, ${FIXTURES.length}/${FIXTURES.length} fixtures as predicted)`
    : `\ncheck-mobile: FAIL (${failures} problem(s))`,
);
process.exit(failures === 0 ? 0 : 1);

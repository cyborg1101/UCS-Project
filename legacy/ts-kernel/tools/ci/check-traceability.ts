import fs from 'node:fs';
import path from 'node:path';
import { loadRequiredIds } from './traceability/required-ids';

export interface TraceabilityTest {
  file: string;
  name: string;
}

export interface TraceabilityEntry {
  id: string;
  requirement: string;
  source: string;
  implementation: string[];
  tests: TraceabilityTest[];
}

export interface TraceabilityDoc {
  snapshotDate?: string;
  description?: string;
  source?: string;
  entries: TraceabilityEntry[];
}

export interface ValidationResult {
  errors: string[];
  warnings: string[];
}

function exists(rootDir: string, relative: string): boolean {
  return fs.existsSync(path.resolve(rootDir, relative));
}

function testNamePresent(rootDir: string, file: string, name: string): boolean {
  const text = fs.readFileSync(path.resolve(rootDir, file), 'utf8');
  // Titles are written with escaped apostrophes in the source; compare both forms.
  return text.includes(name) || text.includes(name.replace(/'/g, "\\'"));
}

/**
 * Validate a traceability document against the required Phase 0 ID set.
 * Exported so the gate's own tests exercise the real validator.
 */
export function validateTraceability(
  rootDir: string,
  doc: TraceabilityDoc,
  required: readonly string[],
  // Root against which `source` documents are resolved. After REP-01 the docs stay at
  // the repository root while test/implementation files live in legacy/ts-kernel.
  sourceRoot: string = rootDir,
): ValidationResult {
  const errors: string[] = [];
  const warnings: string[] = [];

  if (!doc || !Array.isArray(doc.entries)) {
    return { errors: ['traceability document is missing an entries array'], warnings };
  }
  if (doc.entries.length === 0) errors.push('traceability document has no entries');

  const requiredSet = new Set(required);
  const seen = new Set<string>();

  for (const entry of doc.entries) {
    const where = entry && typeof entry.id === 'string' ? entry.id : '<unknown id>';
    if (!entry || typeof entry !== 'object') {
      errors.push('entry is not an object');
      continue;
    }
    if (!entry.id || typeof entry.id !== 'string') {
      errors.push('entry is missing a string id');
      continue;
    }
    if (seen.has(entry.id)) errors.push(`${where}: duplicate id`);
    seen.add(entry.id);
    if (!requiredSet.has(entry.id)) errors.push(`${where}: id is not in the required Phase 0 set`);

    if (typeof entry.requirement !== 'string' || entry.requirement.trim() === '') {
      errors.push(`${where}: missing requirement description`);
    }
    if (typeof entry.source !== 'string' || entry.source.trim() === '') {
      errors.push(`${where}: missing source document`);
    } else if (!exists(sourceRoot, entry.source.split('#')[0]!)) {
      errors.push(`${where}: source document does not exist: ${entry.source}`);
    }

    if (!Array.isArray(entry.implementation) || entry.implementation.length === 0) {
      errors.push(`${where}: no implementation files`);
    } else {
      for (const file of entry.implementation) {
        if (typeof file !== 'string' || !exists(rootDir, file)) {
          errors.push(`${where}: implementation file does not exist: ${String(file)}`);
        }
      }
    }

    if (!Array.isArray(entry.tests) || entry.tests.length === 0) {
      errors.push(`${where}: no tests`);
    } else {
      for (const test of entry.tests) {
        if (!test || typeof test.file !== 'string' || !exists(rootDir, test.file)) {
          errors.push(`${where}: test file does not exist: ${String(test?.file)}`);
          continue;
        }
        if (typeof test.name !== 'string' || test.name.trim() === '') {
          errors.push(`${where}: empty test name in ${test.file}`);
          continue;
        }
        if (!testNamePresent(rootDir, test.file, test.name)) {
          errors.push(`${where}: test name not found in ${test.file}: ${test.name}`);
        }
      }
    }
  }

  for (const id of required) {
    if (!seen.has(id)) errors.push(`required id is not covered: ${id}`);
  }

  // These are explicit partial-evidence markers, not silent successes.
  for (const id of ['K-11', 'E-06', 'G2']) {
    if (seen.has(id)) warnings.push(`${id}: mapped evidence is partial; see the final remediation report`);
  }

  return { errors, warnings };
}

function main(): void {
  const rootDir = process.cwd();
  // UCS_REPO_ROOT points at the repository root that owns docs/ (see check-agent-config).
  const docsRoot = process.env.UCS_REPO_ROOT
    ? path.resolve(rootDir, process.env.UCS_REPO_ROOT)
    : rootDir;
  const required = loadRequiredIds(docsRoot);
  const file = path.join(docsRoot, 'docs/traceability.json');
  if (!fs.existsSync(file)) {
    console.error('check:traceability FAILED: docs/traceability.json is missing');
    process.exit(1);
  }

  let doc: TraceabilityDoc;
  try {
    doc = JSON.parse(fs.readFileSync(file, 'utf8')) as TraceabilityDoc;
  } catch (error) {
    console.error(`check:traceability FAILED: invalid JSON (${(error as Error).message})`);
    process.exit(1);
  }

  const { errors, warnings } = validateTraceability(rootDir, doc, required.required, docsRoot);
  for (const warning of warnings) console.warn(`WARN: ${warning}`);
  if (errors.length > 0) {
    for (const error of errors) console.error(`FAIL: ${error}`);
    for (const [id, reason] of Object.entries(required.excluded)) {
      console.warn(`EXCLUDED ${id}: ${reason}`);
    }
    console.error(`\ncheck:traceability FAILED (${errors.length} error${errors.length === 1 ? '' : 's'})`);
    process.exit(1);
  }

  console.log(
    `check:traceability OK — ${required.required.length} required Phase 0 IDs covered, ` +
      `${Object.keys(required.excluded).length} documented exclusions.`,
  );
}

if (process.argv[1] && /check-traceability(?:\.ts)?$/.test(process.argv[1])) main();

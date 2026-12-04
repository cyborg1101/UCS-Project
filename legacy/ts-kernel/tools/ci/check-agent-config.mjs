#!/usr/bin/env node
/**
 * Static consistency checks for the repository-local OpenCode V1 environment.
 *
 * Installed OpenCode is 1.19.3 (V1). V1 uses a singular `permission` map with
 * actions ("allow" | "ask" | "deny") or pattern maps. V2 `permissions` arrays
 * and `experimental.subagent_depth` are rejected at load time by V1.
 *
 * This validates configuration structure and references only. It does not
 * execute agents, evaluate model behavior, or prove application correctness.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

// Repository root that owns the agent configuration (opencode.json, .opencode/, AGENTS.md).
// Defaults to two levels above this script. After REP-01 the TS tree lives in
// legacy/ts-kernel while the agent configuration stays at the repository root, so
// that package sets UCS_REPO_ROOT=../.. explicitly. The gate itself is unchanged.
// Two roots: the agent configuration (opencode.json, .opencode/, AGENTS.md) and the
// package whose scripts are validated. Both default to the package root; after REP-01
// the agent configuration lives at the repository root, so UCS_REPO_ROOT overrides it.
const packageRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const root = process.env.UCS_REPO_ROOT
  ? path.resolve(process.cwd(), process.env.UCS_REPO_ROOT)
  : packageRoot;
const readPackage = (rel) => fs.readFileSync(path.resolve(packageRoot, rel), 'utf8');
const packageExists = (rel) => fs.existsSync(path.resolve(packageRoot, rel));
const errors = [];
const warnings = [];
const fail = (m) => errors.push(m);
const warn = (m) => warnings.push(m);
const exists = (rel) => fs.existsSync(path.resolve(root, rel));
const read = (rel) => {
  try {
    return fs.readFileSync(path.resolve(root, rel), 'utf8');
  } catch {
    fail(`Cannot read required file: ${rel}`);
    return '';
  }
};

const PERMISSION_KEYS = new Set([
  'read', 'edit', 'glob', 'grep', 'list', 'bash', 'task', 'external_directory',
  'todowrite', 'question', 'webfetch', 'websearch', 'lsp', 'doom_loop', 'skill',
]);
const SCALAR_ONLY = new Set(['todowrite', 'question', 'webfetch', 'websearch', 'doom_loop']);
const ACTIONS = new Set(['allow', 'ask', 'deny']);
const READ_ONLY = new Set([
  'ucs-architect', 'ucs-code-reviewer', 'ucs-requirements-analyst', 'ucs-security-engineer',
]);
const WRITERS = new Set([
  'ucs-backend-engineer', 'ucs-database-engineer', 'ucs-devops-documentation',
  'ucs-frontend-engineer', 'ucs-qa-engineer',
]);
const SPECIALISTS = [...READ_ONLY, ...WRITERS].sort();
const EXPECTED = [...SPECIALISTS, 'ucs-orchestrator'].sort();

function validateAction(label, value) {
  if (typeof value === 'string') {
    if (!ACTIONS.has(value)) fail(`${label}: invalid action "${value}"`);
    return;
  }
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    fail(`${label}: expected an action or a pattern map`);
    return;
  }
  const entries = Object.entries(value);
  if (entries.length === 0) fail(`${label}: empty pattern map`);
  for (const [pattern, action] of entries) {
    if (!pattern || typeof pattern !== 'string') fail(`${label}: invalid pattern key`);
    if (!ACTIONS.has(action)) fail(`${label}: pattern "${pattern}" has invalid action "${action}"`);
  }
}

function validatePermissionMap(label, map) {
  if (!map || typeof map !== 'object' || Array.isArray(map)) {
    fail(`${label}: permission must be an object`);
    return;
  }
  for (const [key, value] of Object.entries(map)) {
    if (!PERMISSION_KEYS.has(key)) fail(`${label}: unknown permission key "${key}"`);
    if (SCALAR_ONLY.has(key) && typeof value !== 'string') {
      fail(`${label}: ${key} accepts only a scalar action in OpenCode V1`);
      continue;
    }
    validateAction(`${label}.${key}`, value);
  }
}

function parseFrontmatter(content, label) {
  const m = content.match(/^---\r?\n([\s\S]*?)\r?\n---(?:\r?\n|$)/);
  if (!m) {
    fail(`${label}: missing YAML frontmatter`);
    return null;
  }
  return m[1];
}

function scalar(fm, key) {
  const m = fm.match(new RegExp(`^${key}:\\s*(.*?)\\s*$`, 'm'));
  return m ? m[1].replace(/^['"]|['"]$/g, '') : null;
}

// ---------------------------------------------------------------------------
// opencode.json
// ---------------------------------------------------------------------------
let config = null;
try {
  config = JSON.parse(read('opencode.json'));
} catch (error) {
  fail(`opencode.json: invalid JSON (${error.message})`);
}
if (config) {
  if ('permissions' in config) {
    fail('opencode.json: V2 `permissions` is not supported by OpenCode V1; use `permission`');
  }
  if (config.experimental && 'subagent_depth' in config.experimental) {
    fail('opencode.json: `experimental.subagent_depth` is V2-era; use top-level `subagent_depth`');
  }
  if (!Number.isInteger(config.subagent_depth) || config.subagent_depth < 1) {
    fail('opencode.json: top-level `subagent_depth` must be a positive integer');
  }
  validatePermissionMap('opencode.json.permission', config.permission);
}

// ---------------------------------------------------------------------------
// agents
// ---------------------------------------------------------------------------
const agentsDir = '.opencode/agents';
const agentFiles = exists(agentsDir)
  ? fs.readdirSync(path.resolve(root, agentsDir)).filter((f) => f.endsWith('.md')).map((f) => `${agentsDir}/${f}`).sort()
  : [];
for (const name of EXPECTED) {
  if (!agentFiles.includes(`${agentsDir}/${name}.md`)) fail(`${agentsDir}: missing required agent ${name}.md`);
}
for (const file of agentFiles) {
  const name = path.basename(file, '.md');
  if (!EXPECTED.includes(name)) fail(`${file}: unexpected agent (not in the approved roster)`);
  const content = read(file);
  if (/^permissions:/m.test(content)) {
    fail(`${file}: V2 \`permissions\` array is rejected by OpenCode V1; use \`permission\``);
  }
  const fm = parseFrontmatter(content, file);
  if (!fm) continue;
  for (const key of ['description', 'mode', 'steps']) {
    if (!scalar(fm, key)) fail(`${file}: missing frontmatter \`${key}\``);
  }
  const mode = scalar(fm, 'mode');
  if (mode && !['primary', 'subagent', 'all'].includes(mode)) fail(`${file}: invalid mode "${mode}"`);
  const steps = scalar(fm, 'steps');
  if (steps && (!/^\d+$/.test(steps) || Number(steps) < 1)) fail(`${file}: steps must be a positive integer`);
  const model = scalar(fm, 'model');
  if (model && !/^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.:-]+$/.test(model)) {
    fail(`${file}: invalid model "${model}"`);
  }
  const line = fm.match(/^permission:\s*(\{.*\})\s*$/m);
  if (!line) {
    fail(`${file}: missing V1 \`permission: { ... }\` map`);
    continue;
  }
  let perms;
  try {
    perms = JSON.parse(line[1]);
  } catch (error) {
    fail(`${file}: permission map is not valid JSON/YAML flow mapping (${error.message})`);
    continue;
  }
  validatePermissionMap(`${file}.permission`, perms);

  if (READ_ONLY.has(name)) {
    if (perms.edit !== 'deny') fail(`${file}: read-only agent must set edit: deny`);
    if (!perms.task || perms.task['*'] !== 'deny') fail(`${file}: read-only agent must deny all task delegation`);
    if (perms.bash === 'allow') fail(`${file}: read-only agent must not allow unrestricted bash`);
  }
  if (WRITERS.has(name)) {
    if (!perms.edit || perms.edit === 'deny') fail(`${file}: write agent must be able to edit`);
    if (!perms.task || perms.task['*'] !== 'deny') fail(`${file}: write agent must deny task delegation`);
  }
  if (name === 'ucs-orchestrator') {
    const task = perms.task;
    if (!task || typeof task !== 'object' || task['*'] !== 'deny') {
      fail(`${file}: orchestrator must use an explicit task map with "*": deny`);
    } else {
      for (const specialist of SPECIALISTS) {
        if (task[specialist] !== 'allow') fail(`${file}: orchestrator must allow task "${specialist}"`);
      }
    }
  }
  if (/sk-[A-Za-z0-9]{20,}|BEGIN (?:RSA |EC )?PRIVATE KEY/.test(content)) {
    fail(`${file}: secret-looking literal`);
  }
}

// ---------------------------------------------------------------------------
// skills / commands / workflows / templates
// ---------------------------------------------------------------------------
for (const dir of ['.opencode/skills', '.opencode/commands', '.opencode/workflows', '.opencode/templates']) {
  if (!exists(dir)) fail(`missing required directory ${dir}`);
}
if (exists('.opencode/skills')) {
  for (const entry of fs.readdirSync(path.resolve(root, '.opencode/skills'), { withFileTypes: true })) {
    if (!entry.isDirectory()) continue;
    if (!exists(`.opencode/skills/${entry.name}/SKILL.md`)) {
      fail(`.opencode/skills/${entry.name}: missing SKILL.md`);
    }
  }
}

// ---------------------------------------------------------------------------
// package.json script targets
// ---------------------------------------------------------------------------
let knownMissing = new Set();
try {
  const manifest = JSON.parse(read('.opencode/context/known-missing-paths.json'));
  knownMissing = new Set(Object.keys(manifest.paths ?? {}));
} catch {
  // The manifest is optional for this static gate; missing-script targets still fail.
}
let pkg = null;
try {
  pkg = JSON.parse(readPackage('package.json'));
} catch (error) {
  fail(`package.json: invalid JSON (${error.message})`);
}
if (pkg) {
  if (!pkg.scripts || typeof pkg.scripts !== 'object') fail('package.json: missing scripts');
  else {
    if (!pkg.scripts['check:agent-config']) fail('package.json: missing check:agent-config script');
    for (const [name, command] of Object.entries(pkg.scripts)) {
      if (typeof command !== 'string') {
        fail(`package.json: script "${name}" is not a string`);
        continue;
      }
      for (const match of command.matchAll(/(?:^|\s)((?:tools|apps|libs|scripts)\/[A-Za-z0-9_./-]+\.(?:ts|tsx|mjs|js))/g)) {
        const target = match[1];
        if (packageExists(target)) {
          if (knownMissing.has(target)) warn(`${target}: remove stale known-missing manifest entry; target now exists`);
        } else if (knownMissing.has(target)) {
          warn(`${name} -> ${target}: documented missing target in supplied snapshot`);
        } else {
          fail(`package.json: script "${name}" references missing target ${target}`);
        }
      }
    }
  }
}

// ---------------------------------------------------------------------------
// report
// ---------------------------------------------------------------------------
for (const warning of warnings) console.warn(`WARN: ${warning}`);
if (errors.length > 0) {
  for (const error of errors) console.error(`FAIL: ${error}`);
  console.error(`\ncheck:agent-config FAILED (${errors.length} error${errors.length === 1 ? '' : 's'})`);
  process.exit(1);
}
console.log(`check:agent-config OK — OpenCode V1 permission maps validated for ${agentFiles.length} agents.`);

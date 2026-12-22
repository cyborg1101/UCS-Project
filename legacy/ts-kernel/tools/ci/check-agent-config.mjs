#!/usr/bin/env node
/**
 * Static consistency checks for the repository-local OpenCode V2 environment.
 *
 * Installed OpenCode is v2.6.4 (observed 2026-12-22). OpenCode 2.6.4 reads the
 * native V2 schema:
 *   - top-level `permissions` is an ordered array of
 *     `{ action, resource, effect }` rules (last matching rule wins);
 *   - agent frontmatter uses a `permissions:` list;
 *   - `experimental.subagent_depth` and `experimental.todo` are the supported
 *     keys (a top-level `subagent_depth` is ignored by V2);
 *   - V2 actions are `shell` and `subagent` (not V1 `bash` / `task`).
 *
 * OpenCode 2.6.4 still translates supported V1 fields, but V1 shapes are
 * deprecated. This repository uses native V2, and this gate rejects V1-only
 * configuration so the environment cannot silently regress.
 *
 * This validates static configuration, references and security boundaries
 * only. It does not execute agents, evaluate model behavior, or prove
 * application correctness.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

// Repository root that owns the agent configuration (opencode.json, .opencode/, AGENTS.md).
// The package lives in legacy/ts-kernel, so the configuration root defaults to two levels
// above the package root (the repository root). UCS_REPO_ROOT can override it when the
// checker is run from another location. Two roots: the agent configuration and the package
// whose scripts are validated.
const packageRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const root = process.env.UCS_REPO_ROOT
  ? path.resolve(process.cwd(), process.env.UCS_REPO_ROOT)
  : path.resolve(packageRoot, '../..');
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

const READ_ONLY = new Set([
  'ucs-architect', 'ucs-code-reviewer', 'ucs-requirements-analyst', 'ucs-security-engineer',
]);
const WRITERS = new Set([
  'ucs-backend-engineer', 'ucs-database-engineer', 'ucs-devops-documentation',
  'ucs-frontend-engineer', 'ucs-qa-engineer',
]);
const SPECIALISTS = [...READ_ONLY, ...WRITERS].sort();
const EXPECTED = [...SPECIALISTS, 'ucs-orchestrator'].sort();

const ACTIONS = new Set(['allow', 'ask', 'deny']);
const V2_PERMISSION_ACTIONS = new Set([
  'read', 'edit', 'glob', 'grep', 'shell', 'subagent', 'skill', 'question',
  'webfetch', 'websearch', 'generate_image', 'external_directory', 'execute', '*',
]);
const V1_ACTION_NAMES = new Set([
  'bash', 'task', 'write', 'patch', 'list', 'todowrite', 'doom_loop', 'lsp',
]);
const V1_TOP_LEVEL_KEYS = [
  'permission', 'subagent_depth', 'agent', 'command', 'tools', 'snapshot',
  'attachment', 'reference', 'plugin', 'mode', 'small_model', 'autoupdate',
  'autoshare', 'disabled_providers', 'enabled_providers',
];
// Native V2 keys this repository config is allowed to use. Anything else
// (notably the V2 `agents`/`commands` maps) could override agent definitions
// or global guards outside the reviewed file-based roster and is rejected.
const ALLOWED_TOP_LEVEL_KEYS = new Set(['$schema', 'default_agent', 'experimental', 'watcher', 'permissions']);
const ALLOWED_EXPERIMENTAL_KEYS = new Set(['todo', 'subagent_depth']);
const ALLOWED_WATCHER_KEYS = new Set(['ignore']);
const ALLOWED_AGENT_FRONTMATTER_KEYS = new Set([
  'description', 'mode', 'model', 'steps', 'permissions', 'hidden', 'color', 'disabled', 'request',
]);

// OpenCode's documented default base policy, applied before global rules.
const DEFAULT_BASE = [
  { action: '*', resource: '*', effect: 'allow' },
  { action: 'read', resource: '*.env', effect: 'ask' },
  { action: 'read', resource: '*.env.*', effect: 'ask' },
  { action: 'read', resource: '*.env.example', effect: 'allow' },
];

const REQUIRED_DOCS = {
  '.opencode/agents': [],
  '.opencode/commands': [],
  '.opencode/skills': [],
  '.opencode/workflows': [],
  '.opencode/templates': [
    'agent-evaluation-record.md',
    'feature-brief.md',
    'implementation-verification-report.md',
    'task-handoff.md',
    'test-matrix.md',
  ],
  '.opencode/context': [
    'handoff-protocol.md',
    'known-missing-paths.json',
    'repository-map.md',
    'source-map.md',
  ],
  'docs/how_to_build': [
    'README.md',
    'policies/adr-process.md',
    'policies/agent-environment.md',
    'policies/agent-evaluation.md',
    'policies/brd-authoring.md',
    'policies/component-acceptance.md',
    'policies/component-records.md',
    'policies/documentation-handling.md',
    'policies/documentation-review.md',
    'policies/issue-closure.md',
    'policies/runbook-index.md',
    'standards/evidence-standard.md',
    'standards/identifier-conventions.md',
    'standards/naming-conventions.md',
    'standards/terminology.md',
    'templates/adr-template.md',
    'templates/audit-report.md',
    'templates/component-edit-log.md',
    'templates/component-execution-log.md',
    'templates/component-issues.md',
    'templates/component-properties.md',
    'templates/issues-tree.md',
    'templates/migration-report.md',
    'templates/plan.md',
    'templates/work-item.md',
    'workflows/component-lifecycle.md',
    'workflows/documentation-change.md',
    'workflows/handoff.md',
    'workflows/issue-handling.md',
    'workflows/review-and-acceptance.md',
    'workflows/start-work.md',
  ],
};

const COMPONENT_RECORDS = ['properties.md', 'execution_log.md', 'Issues.md', 'edit_log.md'];

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------
function escapeRegExp(value) {
  return value.replace(/[.+^${}()|[\]\\]/g, '\\$&');
}

function globToRegExp(pattern) {
  // Mirrors the OpenCode v2.6.4 runtime matcher: '*' and '**' both match any
  // characters (including '/'), '?' matches one character, everything else is
  // literal. In particular '**/.env*' keeps the literal '/' and does not match
  // a root-level '.env'.
  let out = '^';
  let i = 0;
  while (i < pattern.length) {
    if (pattern.startsWith('**', i)) {
      out += '.*';
      i += 2;
    } else if (pattern[i] === '*') {
      out += '.*';
      i += 1;
    } else if (pattern[i] === '?') {
      out += '.';
      i += 1;
    } else {
      out += escapeRegExp(pattern[i]);
      i += 1;
    }
  }
  out += '$';
  return new RegExp(out, 'i');
}

function matches(pattern, value) {
  return globToRegExp(pattern).test(value);
}

function effectiveEffect(rules, action, resource) {
  let effect = 'ask';
  for (const rule of rules) {
    const actionMatch = rule.action === '*' || rule.action === action;
    if (actionMatch && matches(rule.resource, resource)) effect = rule.effect;
  }
  return effect;
}

function expectEffect(label, rules, action, resource, expected) {
  const actual = effectiveEffect(rules, action, resource);
  const expectedList = Array.isArray(expected) ? expected : [expected];
  if (!expectedList.includes(actual)) {
    fail(`${label}: expected ${action} "${resource}" -> ${expectedList.join('|')}, got ${actual}`);
  }
}

function validateRule(label, rule, index) {
  if (!rule || typeof rule !== 'object' || Array.isArray(rule)) {
    fail(`${label}[${index}]: expected an object with action/resource/effect`);
    return false;
  }
  const keys = Object.keys(rule).sort();
  const expected = ['action', 'effect', 'resource'];
  if (keys.join(',') !== expected.join(',')) {
    fail(`${label}[${index}]: rule must contain exactly action, resource and effect (got ${keys.join(', ')})`);
    return false;
  }
  for (const key of expected) {
    if (typeof rule[key] !== 'string' || rule[key].trim() === '') {
      fail(`${label}[${index}].${key}: must be a non-empty string`);
      return false;
    }
  }
  if (V1_ACTION_NAMES.has(rule.action)) {
    fail(`${label}[${index}]: V1 permission action "${rule.action}" is not native V2; use the V2 action name`);
    return false;
  }
  if (!V2_PERMISSION_ACTIONS.has(rule.action)) {
    fail(`${label}[${index}]: unknown V2 permission action "${rule.action}"`);
    return false;
  }
  if (!ACTIONS.has(rule.effect)) {
    fail(`${label}[${index}]: invalid effect "${rule.effect}" (expected allow | ask | deny)`);
    return false;
  }
  return true;
}

function validateRuleset(label, value) {
  if (!Array.isArray(value)) {
    fail(`${label}: V2 permissions must be an array of {action, resource, effect} rules`);
    return null;
  }
  if (value.length === 0) {
    fail(`${label}: permissions array must not be empty`);
    return null;
  }
  let ok = true;
  for (let i = 0; i < value.length; i += 1) {
    if (!validateRule(label, value[i], i)) ok = false;
  }
  return ok ? value : null;
}

function parseYamlValue(raw) {
  const s = raw.trim();
  if (s === '') return '';
  if (s.startsWith('"') && s.endsWith('"')) {
    try {
      return JSON.parse(s);
    } catch {
      return s.slice(1, -1);
    }
  }
  if (s.startsWith("'") && s.endsWith("'")) return s.slice(1, -1).replace(/''/g, "'");
  if (/^-?\d+$/.test(s)) return Number(s);
  if (s === 'true') return true;
  if (s === 'false') return false;
  return s;
}

function parseFrontmatter(content, label) {
  const m = content.match(/^---\r?\n([\s\S]*?)\r?\n---(?:\r?\n|$)([\s\S]*)$/);
  if (!m) {
    fail(`${label}: missing YAML frontmatter`);
    return null;
  }
  const lines = m[1].split(/\r?\n/);
  const fields = {};
  const seenKeys = new Set();
  let permissions;
  let i = 0;
  while (i < lines.length) {
    const line = lines[i];
    if (!line.trim() || /^\s*#/.test(line)) {
      i += 1;
      continue;
    }
    const top = line.match(/^([A-Za-z0-9_-]+):\s*(.*)$/);
    if (!top) {
      fail(`${label}: unsupported frontmatter line: ${line.trim()}`);
      i += 1;
      continue;
    }
    const key = top[1];
    const rest = top[2];
    if (seenKeys.has(key)) {
      fail(`${label}: duplicate frontmatter key "${key}"`);
    }
    seenKeys.add(key);
    if (key === 'permissions') {
      if (rest.startsWith('[')) {
        try {
          permissions = JSON.parse(rest);
        } catch (error) {
          fail(`${label}: permissions flow list is not valid JSON (${error.message})`);
          permissions = [];
        }
        i += 1;
      } else if (rest === '') {
        const items = [];
        let current = null;
        i += 1;
        while (i < lines.length) {
          const l = lines[i];
          if (!l.trim()) {
            i += 1;
            continue;
          }
          if (/^\S/.test(l)) break;
          const item = l.match(/^\s*-\s+([A-Za-z0-9_-]+):\s*(.*)$/);
          if (item) {
            if (current) items.push(current);
            current = {};
            current[item[1]] = parseYamlValue(item[2]);
            i += 1;
            continue;
          }
          const kv = l.match(/^\s+([A-Za-z0-9_-]+):\s*(.*)$/);
          if (kv && current) {
            current[kv[1]] = parseYamlValue(kv[2]);
            i += 1;
            continue;
          }
          fail(`${label}: cannot parse permissions line: ${l.trim()}`);
          i += 1;
        }
        if (current) items.push(current);
        permissions = items;
      } else {
        fail(`${label}: permissions must be a YAML list`);
        i += 1;
      }
      continue;
    }
    fields[key] = parseYamlValue(rest);
    i += 1;
    // Skip indented nested content (for example skill metadata).
    while (i < lines.length && (/^\s/.test(lines[i]) || !lines[i].trim())) i += 1;
  }
  return { fields, permissions, raw: m[1], body: m[2] };
}

function checkDocReferences(content, label) {
  const re = /(?<![\w/.-])((?:docs\/how_to_build\/|\.opencode\/)(?:[A-Za-z0-9_.-]+\/)*[A-Za-z0-9_.-]+\.(?:md|json))/g;
  for (const match of content.matchAll(re)) {
    const ref = match[1];
    if (ref.includes('*') || ref.includes('<')) continue;
    if (!exists(ref)) fail(`${label}: references missing file ${ref}`);
  }
}

function walkDirs(dir, visit) {
  const abs = path.resolve(root, dir);
  if (!fs.existsSync(abs)) return;
  for (const entry of fs.readdirSync(abs, { withFileTypes: true })) {
    if (!entry.isDirectory()) continue;
    const rel = `${dir}/${entry.name}`;
    visit(rel);
    walkDirs(rel, visit);
  }
}

// ---------------------------------------------------------------------------
// opencode.json (native V2)
// ---------------------------------------------------------------------------
let config = null;
try {
  config = JSON.parse(read('opencode.json'));
} catch (error) {
  fail(`opencode.json: invalid JSON (${error.message})`);
}
let configRules = null;
if (config) {
  if (typeof config !== 'object' || Array.isArray(config)) {
    fail('opencode.json: root must be an object');
  } else {
    for (const key of Object.keys(config)) {
      if (V1_TOP_LEVEL_KEYS.includes(key)) {
        fail(`opencode.json: V1/deprecated top-level field "${key}" is not the native V2 shape`);
      } else if (!ALLOWED_TOP_LEVEL_KEYS.has(key)) {
        fail(`opencode.json: top-level field "${key}" is not allowed by this repository's reviewed V2 configuration`);
      }
    }
    if (config.$schema !== 'https://opencode.ai/config.json') {
      fail('opencode.json: $schema must be https://opencode.ai/config.json');
    }
    if (config.default_agent !== 'ucs-orchestrator') {
      fail('opencode.json: default_agent must be "ucs-orchestrator"');
    }
    const experimental = config.experimental;
    if (!experimental || typeof experimental !== 'object' || Array.isArray(experimental)) {
      fail('opencode.json: missing experimental object (requires todo and subagent_depth)');
    } else {
      for (const key of Object.keys(experimental)) {
        if (!ALLOWED_EXPERIMENTAL_KEYS.has(key)) {
          fail(`opencode.json: experimental field "${key}" is not allowed by this repository's reviewed V2 configuration`);
        }
      }
      if (experimental.todo !== true) {
        fail('opencode.json: experimental.todo must be true so agents can use todowrite');
      }
      if (!Number.isInteger(experimental.subagent_depth) || experimental.subagent_depth < 1) {
        fail('opencode.json: experimental.subagent_depth must be a positive integer (V2 ignores top-level subagent_depth)');
      }
    }
    if (!config.watcher || typeof config.watcher !== 'object' || Array.isArray(config.watcher)) {
      fail('opencode.json: missing watcher object');
    } else {
      for (const key of Object.keys(config.watcher)) {
        if (!ALLOWED_WATCHER_KEYS.has(key)) fail(`opencode.json: watcher field "${key}" is not allowed`);
      }
      if (!Array.isArray(config.watcher.ignore) || config.watcher.ignore.length === 0) {
        fail('opencode.json: watcher.ignore must be a non-empty array of patterns');
      } else {
        for (const pattern of config.watcher.ignore) {
          if (typeof pattern !== 'string' || pattern.trim() === '') {
            fail('opencode.json: watcher.ignore entries must be non-empty strings');
          }
        }
      }
    }
    configRules = validateRuleset('opencode.json.permissions', config.permissions);
    if (configRules) {
      for (const [index, rule] of configRules.entries()) {
        if (rule.action === 'edit' || rule.action === 'subagent') {
          fail(`opencode.json.permissions[${index}]: ${rule.action} rules must be declared per agent, not globally (global rules are appended after built-in agent rules)`);
        }
      }
      const global = [...DEFAULT_BASE, ...configRules];
      expectEffect('opencode.json.permissions', global, 'skill', '*', 'allow');
      expectEffect('opencode.json.permissions', global, 'webfetch', '*', 'allow');
      expectEffect('opencode.json.permissions', global, 'websearch', '*', 'allow');
      expectEffect('opencode.json.permissions', global, 'question', '*', 'allow');

      expectEffect('opencode.json.permissions', global, 'read', 'src/app.ts', 'allow');
      expectEffect('opencode.json.permissions', global, 'read', '.env', 'ask');
      expectEffect('opencode.json.permissions', global, 'read', '.env.local', 'ask');
      expectEffect('opencode.json.permissions', global, 'read', 'src/.env.local', 'ask');
      expectEffect('opencode.json.permissions', global, 'read', '.env.example', 'allow');
      expectEffect('opencode.json.permissions', global, 'read', 'server.pem', 'ask');
      expectEffect('opencode.json.permissions', global, 'read', 'secrets/server.pem', 'ask');
      expectEffect('opencode.json.permissions', global, 'read', 'id.key', 'ask');
      expectEffect('opencode.json.permissions', global, 'read', 'secrets/key.key', 'ask');

      expectEffect('opencode.json.permissions', global, 'external_directory', '/tmp/other/file', 'ask');
      expectEffect('opencode.json.permissions', global, 'external_directory', '/data/data/com.termux/files/home/UCS-Project/file', 'allow');
      expectEffect('opencode.json.permissions', global, 'external_directory', '/data/data/com.termux/files/usr/tmp/opencode/file', 'allow');

      expectEffect('opencode.json.permissions', global, 'shell', 'git status --short', 'allow');
      expectEffect('opencode.json.permissions', global, 'shell', 'cargo test -p ums-problem', 'allow');
      expectEffect('opencode.json.permissions', global, 'shell', 'git push origin main', 'deny');
      expectEffect('opencode.json.permissions', global, 'shell', 'git reset --hard', 'deny');
      expectEffect('opencode.json.permissions', global, 'shell', 'git clean -fd', 'deny');
      expectEffect('opencode.json.permissions', global, 'shell', 'rm -rf build', 'deny');
      expectEffect('opencode.json.permissions', global, 'shell', 'rm file.txt', 'ask');
      expectEffect('opencode.json.permissions', global, 'shell', 'git commit -m x', 'ask');
      expectEffect('opencode.json.permissions', global, 'shell', 'git restore file', 'ask');
      expectEffect('opencode.json.permissions', global, 'shell', 'git checkout -- file', 'ask');
      expectEffect('opencode.json.permissions', global, 'shell', 'git checkout .', 'ask');
      expectEffect('opencode.json.permissions', global, 'shell', 'sudo ls', 'ask');
      expectEffect('opencode.json.permissions', global, 'shell', 'npm run db:reset', 'ask');
      expectEffect('opencode.json.permissions', global, 'shell', 'npm run db:template', 'ask');
      expectEffect('opencode.json.permissions', global, 'shell', 'dropdb ucs', 'ask');
      expectEffect('opencode.json.permissions', global, 'shell', 'psql -c "DROP TABLE x"', 'ask');
      expectEffect('opencode.json.permissions', global, 'shell', 'psql -c "TRUNCATE x"', 'ask');
      expectEffect('opencode.json.permissions', global, 'shell', 'npm publish', 'ask');
      expectEffect('opencode.json.permissions', global, 'shell', 'docker compose down -v', 'ask');
    }
  }
}

// ---------------------------------------------------------------------------
// agents
// ---------------------------------------------------------------------------
function markdownFilesRecursive(dir) {
  const found = [];
  const abs = path.resolve(root, dir);
  if (!fs.existsSync(abs)) return found;
  for (const entry of fs.readdirSync(abs, { withFileTypes: true })) {
    const rel = `${dir}/${entry.name}`;
    if (entry.isDirectory()) {
      if (entry.name === 'node_modules') continue;
      found.push(...markdownFilesRecursive(rel));
    } else if (entry.name.endsWith('.md')) {
      found.push(rel);
    }
  }
  return found.sort();
}

// OpenCode v2.6.4 also discovers agent files under agent/, mode/ and modes/.
// Any such file could shadow or append permissions to a roster agent.
for (const alternate of ['.opencode/agent', '.opencode/mode', '.opencode/modes']) {
  for (const found of markdownFilesRecursive(alternate)) {
    fail(`${found}: alternate agent directory is not allowed; keep agent files flat under .opencode/agents/`);
  }
}

const agentsDir = '.opencode/agents';
const agentFiles = markdownFilesRecursive(agentsDir);
for (const file of agentFiles) {
  if (path.posix.dirname(file) !== agentsDir) {
    fail(`${file}: nested agent files are not allowed; keep agent files flat under .opencode/agents/`);
  }
}
for (const name of EXPECTED) {
  if (!agentFiles.includes(`${agentsDir}/${name}.md`)) fail(`${agentsDir}: missing required agent ${name}.md`);
}
const agents = new Map();
for (const file of agentFiles) {
  const name = path.basename(file, '.md');
  if (!EXPECTED.includes(name)) fail(`${file}: unexpected agent (not in the approved roster)`);
  const content = read(file);
  if (/sk-[A-Za-z0-9]{20,}|BEGIN (?:RSA |EC )?PRIVATE KEY/.test(content)) {
    fail(`${file}: secret-looking literal`);
  }
  if (/^permission:/m.test(content)) {
    fail(`${file}: V1 singular \`permission:\` is deprecated; use the native V2 \`permissions:\` list`);
  }
  const fm = parseFrontmatter(content, file);
  if (!fm) continue;
  for (const key of ['permission', 'tools', 'temperature', 'top_p', 'prompt', 'maxSteps', 'disable']) {
    if (key in fm.fields) fail(`${file}: V1/deprecated frontmatter field "${key}" is not native V2`);
  }
  if ('name' in fm.fields) {
    fail(`${file}: frontmatter name is not allowed; the agent ID is derived from the flat file name`);
  }
  for (const key of Object.keys(fm.fields)) {
    if (!ALLOWED_AGENT_FRONTMATTER_KEYS.has(key)
      && !['permission', 'tools', 'temperature', 'top_p', 'prompt', 'maxSteps', 'disable', 'name'].includes(key)) {
      fail(`${file}: frontmatter field "${key}" is not allowed by this repository's reviewed agent schema`);
    }
  }
  for (const key of ['description', 'mode', 'steps']) {
    if (fm.fields[key] === undefined || fm.fields[key] === '') fail(`${file}: missing frontmatter \`${key}\``);
  }
  const mode = fm.fields.mode;
  if (mode && !['primary', 'subagent', 'all'].includes(mode)) fail(`${file}: invalid mode "${mode}"`);
  if (name === 'ucs-orchestrator' && mode !== 'primary') fail(`${file}: orchestrator must have mode: primary`);
  if (name !== 'ucs-orchestrator' && mode !== 'subagent') fail(`${file}: specialist agent must have mode: subagent`);
  const steps = fm.fields.steps;
  if (steps !== undefined && (!Number.isInteger(steps) || steps < 1)) {
    fail(`${file}: steps must be a positive integer`);
  }
  const model = fm.fields.model;
  if (model && !/^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.:-]+(?:#[A-Za-z0-9_.-]+)?$/.test(String(model))) {
    fail(`${file}: invalid model "${model}"`);
  }
  if (fm.permissions === undefined) {
    fail(`${file}: missing native V2 \`permissions:\` list`);
    continue;
  }
  const agentRules = validateRuleset(`${file}.permissions`, fm.permissions);
  if (!agentRules) continue;
  agents.set(name, { file, content, fm, rules: agentRules });
  checkDocReferences(content, file);

  const effective = [...DEFAULT_BASE, ...(configRules ?? []), ...agentRules];

  // Sensitive reads and external-directory boundaries apply to every agent.
  for (const [resource, expected] of [
    ['.env', 'ask'],
    ['.env.local', 'ask'],
    ['src/.env.local', 'ask'],
    ['.env.example', 'allow'],
    ['server.pem', 'ask'],
    ['secrets/server.pem', 'ask'],
    ['id.key', 'ask'],
    ['secrets/key.key', 'ask'],
  ]) {
    expectEffect(file, effective, 'read', resource, expected);
  }
  expectEffect(file, effective, 'external_directory', '/tmp/other/file', 'ask');
  expectEffect(file, effective, 'external_directory', '/data/data/com.termux/files/home/UCS-Project/file', 'allow');
  expectEffect(file, effective, 'external_directory', '/data/data/com.termux/files/usr/tmp/opencode/file', 'allow');

  if (READ_ONLY.has(name)) {
    expectEffect(file, effective, 'edit', '*', 'deny');
    expectEffect(file, effective, 'subagent', '*', 'deny');
    expectEffect(file, effective, 'shell', '*', 'ask');
    for (const rule of agentRules) {
      if (rule.action === 'shell' && rule.effect === 'allow') {
        fail(`${file}: read-only agent must not contain an agent-level shell allow rule (${rule.resource})`);
      }
    }
    for (const command of [
      'git add file', 'git commit -m x', 'git checkout -- file', 'git restore file',
      'git reset --hard', 'git clean -fd', 'git push origin main', 'git switch main',
      'git merge other', 'mkdir dir', 'touch file', 'mv a b', 'cp a b', 'rm file',
      'sed -i s/a/b/ file', 'tee file', 'npm install pkg', 'npm publish',
      'npm run db:reset', 'dropdb ucs', 'psql -c "DROP TABLE x"',
      'psql -c "TRUNCATE x"', 'psql -c "CREATE TABLE x"', 'psql -c "ALTER TABLE x"',
      'psql -c "DELETE FROM x"', 'psql -c "UPDATE x"', 'psql -c "INSERT INTO x"',
      'sudo ls', 'docker compose down -v',
    ]) {
      expectEffect(file, effective, 'shell', command, 'deny');
    }
  }
  if (WRITERS.has(name)) {
    expectEffect(file, effective, 'edit', '*', 'allow');
    expectEffect(file, effective, 'subagent', '*', 'deny');
    expectEffect(file, effective, 'shell', 'git push origin main', 'deny');
    expectEffect(file, effective, 'shell', 'git reset --hard', 'deny');
    expectEffect(file, effective, 'shell', 'git clean -fd', 'deny');
    expectEffect(file, effective, 'shell', 'rm -rf build', 'deny');
    expectEffect(file, effective, 'shell', 'git commit -m x', 'ask');
    expectEffect(file, effective, 'shell', 'rm file', 'ask');
    expectEffect(file, effective, 'shell', 'npm run db:reset', 'ask');
    expectEffect(file, effective, 'shell', 'sudo ls', 'ask');
    expectEffect(file, effective, 'shell', 'psql -c "DROP TABLE x"', 'ask');
    expectEffect(file, effective, 'shell', 'npm publish', 'ask');
    expectEffect(file, effective, 'shell', 'docker compose down -v', 'ask');
    expectEffect(file, effective, 'shell', 'git status --short', 'allow');
  }
  if (name === 'ucs-orchestrator') {
    expectEffect(file, effective, 'edit', '*', 'allow');
    expectEffect(file, effective, 'subagent', '*', 'deny');
    for (const specialist of SPECIALISTS) {
      expectEffect(file, effective, 'subagent', specialist, 'allow');
    }
    for (const builtin of ['build', 'plan', 'general', 'explore', 'title', 'summary', 'compaction']) {
      expectEffect(file, effective, 'subagent', builtin, 'deny');
    }
    expectEffect(file, effective, 'shell', 'git push origin main', 'deny');
    expectEffect(file, effective, 'shell', 'git reset --hard', 'deny');
    expectEffect(file, effective, 'shell', 'git clean -fd', 'deny');
    expectEffect(file, effective, 'shell', 'rm -rf build', 'deny');
    expectEffect(file, effective, 'shell', 'git commit -m x', 'ask');
    expectEffect(file, effective, 'shell', 'rm file', 'ask');
    expectEffect(file, effective, 'shell', 'sudo ls', 'ask');
    expectEffect(file, effective, 'shell', 'npm run db:reset', 'ask');
    expectEffect(file, effective, 'shell', 'psql -c "DROP TABLE x"', 'ask');
    expectEffect(file, effective, 'shell', 'npm publish', 'ask');
    expectEffect(file, effective, 'shell', 'docker compose down -v', 'ask');
    expectEffect(file, effective, 'shell', 'git status --short', 'allow');

    const allowedSubagents = agentRules
      .filter((r) => r.action === 'subagent' && r.effect === 'allow')
      .map((r) => r.resource)
      .sort();
    if (allowedSubagents.join(',') !== SPECIALISTS.join(',')) {
      fail(`${file}: orchestrator subagent allowlist must be exactly the nine approved specialists (got ${allowedSubagents.join(', ')})`);
    }
  }
}
if (config && config.default_agent && !agents.has(config.default_agent)) {
  fail(`opencode.json: default_agent "${config.default_agent}" does not match an agent definition`);
}

// ---------------------------------------------------------------------------
// commands / workflows / templates / skills / context
// ---------------------------------------------------------------------------
for (const [dir, required] of Object.entries(REQUIRED_DOCS)) {
  if (!exists(dir)) {
    fail(`missing required directory ${dir}`);
    continue;
  }
  for (const rel of required) {
    if (!exists(`${dir}/${rel}`)) fail(`missing required file ${dir}/${rel}`);
  }
}

const commandsDir = '.opencode/commands';
if (exists(commandsDir)) {
  const files = fs.readdirSync(path.resolve(root, commandsDir)).filter((f) => f.endsWith('.md')).sort();
  if (files.length === 0) fail(`${commandsDir}: no command files found`);
  for (const file of files) {
    const label = `${commandsDir}/${file}`;
    const content = read(label);
    const fm = parseFrontmatter(content, label);
    if (fm) {
      if (!fm.fields.description) fail(`${label}: missing frontmatter description`);
      if (!fm.fields.agent) fail(`${label}: missing frontmatter agent`);
      else if (!EXPECTED.includes(fm.fields.agent)) {
        fail(`${label}: command agent "${fm.fields.agent}" is not an approved agent`);
      }
    }
    checkDocReferences(content, label);
  }
}

const workflowsDir = '.opencode/workflows';
if (exists(workflowsDir)) {
  const files = fs.readdirSync(path.resolve(root, workflowsDir)).filter((f) => f.endsWith('.md')).sort();
  if (files.length === 0) fail(`${workflowsDir}: no workflow files found`);
  for (const file of files) {
    const label = `${workflowsDir}/${file}`;
    const content = read(label);
    if (!content.trim()) fail(`${label}: empty workflow`);
    checkDocReferences(content, label);
  }
}

const templatesDir = '.opencode/templates';
if (exists(templatesDir)) {
  for (const file of fs.readdirSync(path.resolve(root, templatesDir)).filter((f) => f.endsWith('.md'))) {
    const label = `${templatesDir}/${file}`;
    checkDocReferences(read(label), label);
  }
}

const skillsDir = '.opencode/skills';
if (exists(skillsDir)) {
  for (const entry of fs.readdirSync(path.resolve(root, skillsDir), { withFileTypes: true })) {
    if (!entry.isDirectory()) continue;
    const label = `${skillsDir}/${entry.name}/SKILL.md`;
    if (!exists(label)) {
      fail(`${skillsDir}/${entry.name}: missing SKILL.md`);
      continue;
    }
    const content = read(label);
    const fm = parseFrontmatter(content, label);
    if (fm) {
      if (fm.fields.name !== entry.name) {
        fail(`${label}: frontmatter name "${fm.fields.name}" must match directory "${entry.name}"`);
      }
      if (!fm.fields.description) fail(`${label}: missing frontmatter description`);
    }
    checkDocReferences(content, label);
  }
}

const contextDir = '.opencode/context';
if (exists(contextDir)) {
  for (const file of fs.readdirSync(path.resolve(root, contextDir)).filter((f) => f.endsWith('.md'))) {
    const label = `${contextDir}/${file}`;
    checkDocReferences(read(label), label);
  }
}

// known-missing-paths manifest: stale entries warn; malformed fails.
let knownMissing = new Set();
if (exists('.opencode/context/known-missing-paths.json')) {
  try {
    const manifest = JSON.parse(read('.opencode/context/known-missing-paths.json'));
    if (!manifest.paths || typeof manifest.paths !== 'object' || Array.isArray(manifest.paths)) {
      fail('.opencode/context/known-missing-paths.json: paths must be an object');
    } else {
      for (const [target, note] of Object.entries(manifest.paths)) {
        knownMissing.add(target);
        if (typeof note !== 'string' || note.trim() === '') {
          fail(`.opencode/context/known-missing-paths.json: entry "${target}" must have a description`);
        }
        if (exists(target)) {
          warn(`${target}: remove stale known-missing manifest entry; target now exists`);
        }
      }
    }
  } catch (error) {
    fail(`.opencode/context/known-missing-paths.json: invalid JSON (${error.message})`);
  }
}

// ---------------------------------------------------------------------------
// component records: all four records in every tracked component folder
// ---------------------------------------------------------------------------
for (const lane of ['docs/where_we_are/what_is_built', 'docs/where_we_are/in_building']) {
  walkDirs(lane, (dir) => {
    const present = COMPONENT_RECORDS.filter((f) => exists(`${dir}/${f}`));
    if (present.length === 0) return;
    for (const record of COMPONENT_RECORDS) {
      if (!present.includes(record)) {
        fail(`${dir}: tracked component record is missing ${record}`);
      }
    }
  });
}

// ---------------------------------------------------------------------------
// package.json script targets + agent-config wiring
// ---------------------------------------------------------------------------
let pkg = null;
try {
  pkg = JSON.parse(readPackage('package.json'));
} catch (error) {
  fail(`package.json: invalid JSON (${error.message})`);
}
if (pkg) {
  if (!pkg.scripts || typeof pkg.scripts !== 'object') {
    fail('package.json: missing scripts');
  } else {
    if (!pkg.scripts['check:agent-config']) {
      fail('package.json: missing check:agent-config script');
    } else if (!String(pkg.scripts['check:agent-config']).includes('check-agent-config.mjs')) {
      fail('package.json: check:agent-config must invoke tools/ci/check-agent-config.mjs');
    }
    if (!String(pkg.scripts.check ?? '').includes('check:agent-config')) {
      fail('package.json: aggregate check script must include check:agent-config');
    }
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
// CI wiring: the checker must run on agent-environment changes
// ---------------------------------------------------------------------------
const ciWorkflow = exists('.github/workflows/ci.yml') ? read('.github/workflows/ci.yml') : '';
if (ciWorkflow && !ciWorkflow.includes('npm run check:agent-config')) {
  fail('.github/workflows/ci.yml: missing a step that runs npm run check:agent-config');
}
const ciChanges = exists('.github/scripts/ci-changes.sh') ? read('.github/scripts/ci-changes.sh') : '';
if (ciChanges) {
  for (const pattern of ['.opencode/*', 'opencode.json', 'docs/how_to_build/*', 'AGENTS.md']) {
    if (!ciChanges.includes(pattern)) {
      fail(`.github/scripts/ci-changes.sh: path filter does not map "${pattern}" to the agent-config job`);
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
const ruleCount = configRules ? configRules.length : 0;
console.log(`check:agent-config OK — OpenCode V2 permissions validated for ${agentFiles.length} agents (${ruleCount} global rules, ${SPECIALISTS.length} specialists).`);

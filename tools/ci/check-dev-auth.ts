import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';

/**
 * check:dev-auth (MVP plan risk R-6).
 *
 * The development-only Google bypass must never be enabled in a production
 * configuration, and the API must refuse to start if it is. This gate checks
 * configuration sources, the API guard itself, and proves the refusal by
 * launching the real API entry point with NODE_ENV=production.
 */

export interface DevAuthResult {
  errors: string[];
  warnings: string[];
  scanned: string[];
}

const TRUTHY = new Set(['1', 'true', 'yes', 'on']);
const SOURCE_DIR = 'apps/api/src';

function walk(rootDir: string, dir: string, out: string[]): void {
  const absolute = path.resolve(rootDir, dir);
  if (!fs.existsSync(absolute)) return;
  for (const entry of fs.readdirSync(absolute, { withFileTypes: true })) {
    const child = path.posix.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (['node_modules', 'dist', 'coverage'].includes(entry.name)) continue;
      walk(rootDir, child, out);
    } else if (entry.isFile()) {
      out.push(child);
    }
  }
}

function parseEnv(text: string): Map<string, string> {
  const values = new Map<string, string>();
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    if (!line || line.startsWith('#')) continue;
    const match = line.match(/^(?:export\s+)?([A-Z0-9_]+)\s*=\s*(.*)$/);
    if (!match) continue;
    values.set(match[1]!, match[2]!.trim().replace(/^['"]|['"]$/g, ''));
  }
  return values;
}

function isProductionConfig(file: string): boolean {
  return /(^|\/)\.env\.(production|prod)(\.|$)/.test(file) || /(^|\/)production[^/]*\.env$/.test(file);
}

function isExample(file: string): boolean {
  return /\.env\.(example|sample)$/.test(file) || /\.env\.example\./.test(file);
}

function looksLikePlaceholder(value: string): boolean {
  return /^(REPLACE|CHANGE_ME|CHANGEME|PLACEHOLDER|example|demo|local|test|dev|x{8,})/i.test(value);
}

/** Static checks; exported so unit tests can exercise the real rules. */
export function checkDevAuthStatic(rootDir: string): DevAuthResult {
  const errors: string[] = [];
  const warnings: string[] = [];
  const scanned: string[] = [];

  const configFiles: string[] = [];
  for (const entry of fs.readdirSync(rootDir, { withFileTypes: true })) {
    if (entry.isFile() && /^\.env/.test(entry.name)) configFiles.push(entry.name);
  }
  for (const app of fs.existsSync(path.resolve(rootDir, 'apps'))
    ? fs.readdirSync(path.resolve(rootDir, 'apps'), { withFileTypes: true })
    : []) {
    if (app.isDirectory()) walk(rootDir, `apps/${app.name}`, configFiles);
  }
  walk(rootDir, '.github', configFiles);
  walk(rootDir, '.devcontainer', configFiles);
  for (const entry of fs.readdirSync(rootDir, { withFileTypes: true })) {
    if (entry.isFile() && /^(Dockerfile|docker-compose)/.test(entry.name)) configFiles.push(entry.name);
  }

  for (const file of configFiles) {
    if (!/\.env|Dockerfile|docker-compose/.test(file) && !file.endsWith('.yml') && !file.endsWith('.yaml')) continue;
    const text = fs.readFileSync(path.resolve(rootDir, file), 'utf8');
    scanned.push(file);
    if (isExample(file)) {
      for (const [key, value] of parseEnv(text)) {
        if (key === 'DEV_AUTH_BYPASS' && TRUTHY.has(value.toLowerCase())) {
          warnings.push(`${file}: example enables DEV_AUTH_BYPASS; ensure it is clearly non-production`);
        }
      }
      continue;
    }
    const env = parseEnv(text);
    const bypass = (env.get('DEV_AUTH_BYPASS') ?? '').toLowerCase();
    if (isProductionConfig(file) || /NODE_ENV\s*[:=]\s*production/.test(text)) {
      if (TRUTHY.has(bypass)) errors.push(`${file}: DEV_AUTH_BYPASS must not be enabled in production`);
      if (/DEV_AUTH_BYPASS\s*[:=]\s*['"]?(1|true|yes|on)/i.test(text)) {
        errors.push(`${file}: production config contains a truthy DEV_AUTH_BYPASS`);
      }
    }
    // A bypass flag in any non-example deploy config is sensitive either way.
    if (!isProductionConfig(file) && !/\.env/.test(file) && TRUTHY.has(bypass)) {
      errors.push(`${file}: DEV_AUTH_BYPASS must not be set in deploy configuration`);
    }
  }

  // Source-level guard and secret rules.
  const sourceFiles: string[] = [];
  walk(rootDir, SOURCE_DIR, sourceFiles);
  const sources = sourceFiles
    .filter((file) => file.endsWith('.ts') && !file.endsWith('.spec.ts'))
    .map((file) => ({ file, text: fs.readFileSync(path.resolve(rootDir, file), 'utf8') }));
  scanned.push(...sources.map((s) => s.file));

  const config = sources.find((s) => s.file.endsWith('/config.ts'))?.text ?? '';
  if (!config) {
    errors.push(`${SOURCE_DIR}/config.ts: missing API configuration source`);
  } else {
    const productionGuard =
      /NODE_ENV\s*===\s*['"]production['"]\s*&&\s*devAuthBypass/.test(config) ||
      /devAuthBypass\s*&&\s*NODE_ENV\s*===\s*['"]production['"]/.test(config);
    if (!productionGuard) errors.push('apps/api/src/config.ts: missing production guard on DEV_AUTH_BYPASS');
    if (!/throw new ConfigError\([^)]*DEV_AUTH_BYPASS/.test(config)) {
      errors.push('apps/api/src/config.ts: production guard must throw when DEV_AUTH_BYPASS is enabled');
    }
    if (/DEV_AUTH_TOKEN[^\n]{0,80}\?\?\s*['"][^'"]+['"]/.test(config)) {
      errors.push('apps/api/src/config.ts: DEV_AUTH_TOKEN must not have a hardcoded fallback');
    }
    if (/DEV_TENANT_ID[^\n]{0,80}\?\?\s*['"][0-9a-f-]{36}['"]/i.test(config)) {
      errors.push('apps/api/src/config.ts: DEV_TENANT_ID must not have a hardcoded fallback');
    }
    if (/PUBLIC_ID_SECRET[^\n]{0,160}\.default\(/.test(config)) {
      errors.push('apps/api/src/config.ts: PUBLIC_ID_SECRET must not have a default');
    }
  }

  for (const { file, text } of sources) {
    if (/DEV_AUTH_TOKEN\s*[:=]\s*['"][^'"]{8,}['"]/.test(text)) {
      errors.push(`${file}: hardcoded DEV_AUTH_TOKEN`);
    }
    if (/sk-[A-Za-z0-9]{20,}|BEGIN [A-Z ]*PRIVATE KEY|['"][A-Fa-f0-9]{64,}['"]/.test(text)) {
      errors.push(`${file}: secret-looking literal`);
    }
  }

  // Non-example .env files must not carry a real dev token.
  for (const file of configFiles) {
    if (!/\.env/.test(file) || isExample(file)) continue;
    const env = parseEnv(fs.readFileSync(path.resolve(rootDir, file), 'utf8'));
    const token = env.get('DEV_AUTH_TOKEN');
    if (token && !looksLikePlaceholder(token) && token.length > 12) {
      errors.push(`${file}: committed DEV_AUTH_TOKEN value`);
    }
  }

  return { errors, warnings, scanned: [...new Set(scanned)].sort() };
}

/** Prove the production refusal with the real entry point. */
export function checkProductionRefusal(rootDir: string): string[] {
  const env = {
    ...process.env,
    NODE_ENV: 'production',
    DEV_AUTH_BYPASS: '1',
    DEV_AUTH_TOKEN: 'production-proof-token',
    DEV_TENANT_ID: '00000000-0000-7000-8000-0000000000aa',
    PUBLIC_ID_SECRET: 'production-proof-public-id-secret-000000000000',
    DATABASE_URL: 'postgres://app_sample@127.0.0.1:5432/ucs',
    API_PORT: '6550',
  };
  const result = spawnSync(
    process.execPath,
    ['node_modules/tsx/dist/cli.mjs', 'apps/api/src/main.ts'],
    { cwd: rootDir, env, encoding: 'utf8', timeout: 20_000 },
  );
  if (result.error) return [`runtime proof failed to start: ${result.error.message}`];
  if (result.status === 0) {
    return ['API started with NODE_ENV=production and DEV_AUTH_BYPASS=1; it must refuse to start'];
  }
  const output = `${result.stdout ?? ''}${result.stderr ?? ''}`;
  if (!/DEV_AUTH_BYPASS/.test(output)) {
    return [`production proof failed for the wrong reason: ${output.trim().slice(0, 300)}`];
  }
  return [];
}

function main(): void {
  const rootDir = process.cwd();
  const staticResult = checkDevAuthStatic(rootDir);
  const runtimeErrors = checkProductionRefusal(rootDir);
  const errors = [...staticResult.errors, ...runtimeErrors];
  for (const warning of staticResult.warnings) console.warn(`WARN: ${warning}`);
  if (errors.length > 0) {
    for (const error of errors) console.error(`FAIL: ${error}`);
    console.error(`\ncheck:dev-auth FAILED (${errors.length} error${errors.length === 1 ? '' : 's'})`);
    process.exit(1);
  }
  console.log(
    `check:dev-auth OK — scanned ${staticResult.scanned.length} config/source files; ` +
      'production rejects DEV_AUTH_BYPASS.',
  );
}

if (process.argv[1] && /check-dev-auth(?:\.ts)?$/.test(process.argv[1])) main();

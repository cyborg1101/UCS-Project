import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
import { checkDevAuthStatic } from '../../tools/ci/check-dev-auth';

const dirs: string[] = [];

function fixture(): string {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ucs-dev-auth-'));
  dirs.push(dir);
  fs.mkdirSync(path.join(dir, 'apps/api/src/auth'), { recursive: true });
  fs.mkdirSync(path.join(dir, '.github/workflows'), { recursive: true });
  fs.writeFileSync(
    path.join(dir, 'apps/api/src/config.ts'),
    [
      "const schema = z.object({ DEV_AUTH_TOKEN: z.string().optional(), DEV_TENANT_ID: z.string().optional(), PUBLIC_ID_SECRET: z.string().min(1) });",
      "if (raw.NODE_ENV === 'production' && devAuthBypass) {",
      "  throw new ConfigError('DEV_AUTH_BYPASS must not be enabled when NODE_ENV=production');",
      '}',
    ].join('\n'),
  );
  fs.writeFileSync(
    path.join(dir, 'apps/api/src/auth/dev-auth.ts'),
    "export const provider = (config: { devAuthBypass: boolean }) => config.devAuthBypass;\n",
  );
  fs.writeFileSync(path.join(dir, 'apps/api/.env.example'), 'DEV_AUTH_BYPASS=0\n');
  return dir;
}

afterEach(() => {
  for (const dir of dirs.splice(0)) fs.rmSync(dir, { recursive: true, force: true });
});

describe('[R-6] check:dev-auth static rules', () => {
  it('accepts a guarded production configuration with example placeholders', () => {
    const result = checkDevAuthStatic(fixture());
    expect(result.errors).toEqual([]);
  });

  it('rejects DEV_AUTH_BYPASS in a production env file', () => {
    const dir = fixture();
    fs.writeFileSync(path.join(dir, 'apps/api/.env.production'), 'NODE_ENV=production\nDEV_AUTH_BYPASS=1\n');
    const result = checkDevAuthStatic(dir);
    expect(result.errors.some((e) => e.includes('DEV_AUTH_BYPASS must not be enabled in production'))).toBe(true);
  });

  it('rejects a missing production guard', () => {
    const dir = fixture();
    fs.writeFileSync(path.join(dir, 'apps/api/src/config.ts'), 'const x = 1;\n');
    const result = checkDevAuthStatic(dir);
    expect(result.errors.some((e) => e.includes('missing production guard'))).toBe(true);
  });

  it('rejects a hardcoded development token', () => {
    const dir = fixture();
    fs.writeFileSync(
      path.join(dir, 'apps/api/src/auth/dev-auth.ts'),
      "const DEV_AUTH_TOKEN = 'a-real-development-token';\n",
    );
    const result = checkDevAuthStatic(dir);
    expect(result.errors.some((e) => e.includes('hardcoded DEV_AUTH_TOKEN'))).toBe(true);
  });

  it('rejects a secret-looking literal', () => {
    const dir = fixture();
    fs.writeFileSync(
      path.join(dir, 'apps/api/src/auth/dev-auth.ts'),
      "const key = 'sk-1234567890abcdefghijklmnop';\n",
    );
    const result = checkDevAuthStatic(dir);
    expect(result.errors.some((e) => e.includes('secret-looking literal'))).toBe(true);
  });

  it('rejects a bypass flag in deploy configuration', () => {
    const dir = fixture();
    fs.writeFileSync(
      path.join(dir, '.github/workflows/deploy.yml'),
      'env:\n  NODE_ENV: production\n  DEV_AUTH_BYPASS: "1"\n',
    );
    const result = checkDevAuthStatic(dir);
    expect(result.errors.length).toBeGreaterThan(0);
  });
});

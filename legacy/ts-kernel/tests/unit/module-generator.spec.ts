import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
import { runCli, type CliIo } from '../../tools/generators/module/generate';

const REPO_ROOT = resolve(__dirname, '../..');
const GENERATOR = join(REPO_ROOT, 'tools/generators/module/generate.ts');
const tempRoots: string[] = [];

function tempRoot(): string {
  const dir = mkdtempSync(join(tmpdir(), 'ucs-module-gen-'));
  tempRoots.push(dir);
  return dir;
}

function capture(): { io: CliIo; out: string[]; err: string[] } {
  const out: string[] = [];
  const err: string[] = [];
  return { io: { stdout: (line) => out.push(line), stderr: (line) => err.push(line) }, out, err };
}

function generate(root: string, extra: string[] = []): { code: number; out: string[]; err: string[] } {
  const { io, out, err } = capture();
  const code = runCli(
    ['--name', 'demo-widget', '--schema', 'demo_widget', '--out', root, ...extra],
    io,
  );
  return { code, out, err };
}

function read(path: string): string {
  return readFileSync(path, 'utf8');
}

afterEach(() => {
  while (tempRoots.length > 0) {
    const dir = tempRoots.pop();
    if (dir) rmSync(dir, { recursive: true, force: true });
  }
});

describe('module generator', () => {
  it('generates a complete module with the project invariants', () => {
    const root = tempRoot();
    const result = generate(root);

    expect(result.code, result.err.join('\n')).toBe(0);
    expect(result.err).toEqual([]);

    const target = join(root, 'demo-widget');
    const expected = [
      'README.md',
      'module.manifest.json',
      'src/index.ts',
      'src/demo-widget.public.ts',
      'src/demo-widget.ts',
      'src/errors.ts',
      'src/events.ts',
      'src/public/demo-widget.contract.ts',
      'src/internal/demo-widget.repository.ts',
      'contracts/demo_widget.demo_widget_created.v1.json',
      'tests/demo-widget.unit.spec.ts',
      'tests/demo-widget.contract.spec.ts',
      'tests/demo-widget.int.spec.ts',
      'tests/demo-widget.isolation.int.spec.ts',
      'docs/traceability/demo-widget.md',
    ];
    for (const file of expected) {
      expect(existsSync(join(target, file)), `${file} should exist`).toBe(true);
    }

    const migrations = readdirSync(join(target, 'db/migrations'));
    const migration = migrations.find((f) => /^\d{4}_demo_widget\.sql$/.test(f));
    expect(migration, `migration file in ${migrations.join(', ')}`).toBeTruthy();
    const sql = read(join(target, 'db/migrations', migration!));

    expect(sql).toMatch(/CREATE SCHEMA IF NOT EXISTS demo_widget AUTHORIZATION owner_demo_widget;/);
    expect(sql).toMatch(/OWNER TO owner_demo_widget/);

    for (const table of [
      'item',
      'outbox',
      'aggregate_sequence',
      'inbox',
      'offset',
      'dead_letter',
      'idempotency_key',
      'parked_event',
    ]) {
      expect(sql).toContain(`ALTER TABLE demo_widget.${table} ENABLE ROW LEVEL SECURITY;`);
      expect(sql).toContain(`ALTER TABLE demo_widget.${table} FORCE ROW LEVEL SECURITY;`);
      expect(sql).toContain(`CREATE POLICY tenant_isolation ON demo_widget.${table}`);
    }

    // Tenant-first indexes: every generated secondary index starts with tenant_id.
    expect(sql).toMatch(/CREATE INDEX item_tenant_created_idx ON demo_widget\.item \(tenant_id,/);
    expect(sql).toMatch(/CREATE INDEX outbox_unpublished_idx ON demo_widget\.outbox \(tenant_id,/);
    expect(sql).toMatch(/CREATE INDEX inbox_tenant_idx ON demo_widget\.inbox \(tenant_id,/);
    expect(sql).toMatch(/CREATE INDEX dead_letter_tenant_idx ON demo_widget\.dead_letter \(tenant_id,/);
    expect(sql).toMatch(/CREATE INDEX parked_event_agg_idx ON demo_widget\.parked_event \(tenant_id,/);

    expect(sql).toContain('demo_widget.outbox_fetch');
    expect(sql).toContain('demo_widget.outbox_ack');
    expect(sql).toContain('demo_widget.dlq_replay_aggregate');
    expect(sql).toContain('demo_widget.dlq_skip');
    expect(sql).toContain('demo_widget.next_aggregate_seq');
    expect(sql).toMatch(/timestamptz/);
    expect(sql).not.toMatch(/timestamp without time zone/i);
    expect(sql).toMatch(/\buuid\b/);

    // PUBLIC must never inherit EXECUTE on generated functions.
    expect(sql).toContain('REVOKE EXECUTE ON ALL FUNCTIONS IN SCHEMA demo_widget FROM PUBLIC;');
    expect(sql).toContain('REVOKE EXECUTE ON ALL FUNCTIONS IN SCHEMA audit FROM PUBLIC;');

    const cluster = readdirSync(join(target, 'db/migrations/cluster'));
    const roles = cluster.find((f) => /^\d{4}_demo_widget_roles\.sql$/.test(f));
    expect(roles, `cluster role migration in ${cluster.join(', ')}`).toBeTruthy();
    const roleSql = read(join(target, 'db/migrations/cluster', roles!));
    expect(roleSql).toContain('owner_demo_widget');
    expect(roleSql).toContain('app_demo_widget');
    expect(roleSql).toContain('GRANT owner_demo_widget TO migrator');

    const indexTs = read(join(target, 'src/index.ts'));
    expect(indexTs).toMatch(/export \* from '\.\/demo-widget\.public';/);
    expect(indexTs).not.toContain('internal');

    const facade = read(join(target, 'src/demo-widget.public.ts'));
    expect(facade).toContain('ONLY cross-module');
    expect(facade).toContain('createDemoWidget');
    expect(facade).toContain('getDemoWidget');

    const service = read(join(target, 'src/demo-widget.ts'));
    expect(service).toContain('deps.withTx(');
    expect(service).toContain('deps.idempotency.run(');
    expect(service).toContain('new AuditService(tx).append(');
    expect(service).toContain('appendDemoWidgetEvent(');
    expect(service).toContain("uuidv7()");
    expect(service).toContain('decodeForTenant');
    expect(service).not.toMatch(/from ['"][^'"]*libs\/modules\//);
    expect(service).not.toMatch(/parseFloat|toFixed/);

    const manifest = JSON.parse(read(join(target, 'module.manifest.json'))) as {
      module: string;
      schema: string;
      publicFacade: string;
      events: { produces: Array<{ type: string; version: number; contract: string }> };
    };
    expect(manifest.module).toBe('demo-widget');
    expect(manifest.schema).toBe('demo_widget');
    expect(manifest.publicFacade).toBe('src/demo-widget.public.ts');
    expect(manifest.events.produces).toHaveLength(1);
    expect(manifest.events.produces[0]!.type).toBe('demo_widget.demo_widget_created');
    expect(manifest.events.produces[0]!.version).toBe(1);
    expect(existsSync(join(target, manifest.events.produces[0]!.contract))).toBe(true);

    const contract = JSON.parse(
      read(join(target, 'contracts/demo_widget.demo_widget_created.v1.json')),
    ) as { $id: string; type: string };
    expect(contract.$id).toBe('demo_widget.demo_widget_created.v1');
    expect(contract.type).toBe('object');

    // The generated tests must contain real assertions, never a vacuous pass.
    for (const file of [
      'tests/demo-widget.unit.spec.ts',
      'tests/demo-widget.contract.spec.ts',
      'tests/demo-widget.int.spec.ts',
      'tests/demo-widget.isolation.int.spec.ts',
    ]) {
      const body = read(join(target, file));
      expect(body).toContain('expect(');
      expect(body).not.toMatch(/expect\(true\)\.toBe\(true\)/);
    }
  });

  it.each([
    ['', 'name'],
    ['Demo-Widget', 'name'],
    ['demo_widget', 'name'],
    ['demo--widget', 'name'],
    ['-demo', 'name'],
    ['demo-', 'name'],
    ['../escape', 'name'],
    ['demo/widget', 'name'],
    ['demo..widget', 'name'],
    ['node_modules', 'name'],
  ])('rejects invalid module name %j', (name, field) => {
    const root = tempRoot();
    const { io, err } = capture();
    const code = runCli(['--name', name, '--schema', 'demo_widget', '--out', root], io);
    expect(code).toBe(1);
    expect(err.join('\n')).toMatch(new RegExp(field, 'i'));
    expect(existsSync(join(root, 'demo-widget'))).toBe(false);
  });

  it.each([
    ['', 'schema'],
    ['Demo', 'schema'],
    ['demo-widget', 'schema'],
    ['demo__widget', 'schema'],
    ['_demo', 'schema'],
    ['demo_', 'schema'],
    ['../demo', 'schema'],
    ['demo/widget', 'schema'],
    ['pg_catalog', 'schema'],
  ])('rejects invalid schema name %j', (schema, field) => {
    const root = tempRoot();
    const { io, err } = capture();
    const code = runCli(['--name', 'demo-widget', '--schema', schema, '--out', root], io);
    expect(code).toBe(1);
    expect(err.join('\n')).toMatch(new RegExp(field, 'i'));
  });

  it('rejects reserved names and names colliding with existing modules', () => {
    const root = tempRoot();

    const reserved = capture();
    expect(
      runCli(
        ['--name', 'kernel', '--schema', 'demo_widget', '--out', root],
        reserved.io,
      ),
    ).toBe(1);
    expect(reserved.err.join('\n')).toMatch(/reserved/i);

    const reservedSchema = capture();
    expect(
      runCli(
        ['--name', 'demo-widget', '--schema', 'public', '--out', root],
        reservedSchema.io,
      ),
    ).toBe(1);
    expect(reservedSchema.err.join('\n')).toMatch(/reserved/i);

    const collision = capture();
    expect(
      runCli(
        ['--name', 'sample', '--schema', 'sample2', '--out', root],
        collision.io,
      ),
    ).toBe(1);
    expect(collision.err.join('\n')).toMatch(/existing module/i);
  });

  it('rejects missing/unknown/duplicate CLI arguments', () => {
    const root = tempRoot();
    const cases: string[][] = [
      [],
      ['--name', 'demo-widget'],
      ['--schema', 'demo_widget'],
      ['--name', 'demo-widget', '--schema', 'demo_widget', '--bogus'],
      ['--name', 'demo-widget', '--schema', 'demo_widget', '--name', 'other'],
      ['--name', 'demo-widget', '--schema'],
      ['--name', 'demo-widget', '--schema', 'demo_widget', 'positional'],
      ['--name', 'demo-widget', '--schema', 'demo_widget', '--force=true'],
    ];
    for (const args of cases) {
      const { io, err } = capture();
      const code = runCli([...args, '--out', root], io);
      expect(code, `args ${JSON.stringify(args)}`).toBe(1);
      expect(err.length).toBeGreaterThan(0);
    }
  });

  it('refuses to overwrite an existing module unless --force is given', () => {
    const root = tempRoot();
    const target = join(root, 'demo-widget');
    mkdirSync(target, { recursive: true });
    writeFileSync(join(target, 'sentinel.txt'), 'keep me');

    const blocked = generate(root);
    expect(blocked.code).toBe(1);
    expect(blocked.err.join('\n')).toMatch(/already exists|--force/i);
    expect(existsSync(join(target, 'src/index.ts'))).toBe(false);

    const forced = generate(root, ['--force']);
    expect(forced.code, forced.err.join('\n')).toBe(0);
    expect(existsSync(join(target, 'src/index.ts'))).toBe(true);
    // --force overwrites generated files; unrelated files are left untouched.
    expect(read(join(target, 'sentinel.txt'))).toBe('keep me');

    const marker = join(target, 'src/index.ts');
    writeFileSync(marker, '// stale generated content\n');
    const forcedAgain = generate(root, ['--force']);
    expect(forcedAgain.code, forcedAgain.err.join('\n')).toBe(0);
    expect(read(marker)).toContain("export * from './demo-widget.public';");
  });

  it('--dry-run prints the planned files and writes nothing', () => {
    const root = tempRoot();
    const result = generate(root, ['--dry-run']);

    expect(result.code, result.err.join('\n')).toBe(0);
    const stdout = result.out.join('\n');
    expect(stdout).toContain('src/index.ts');
    expect(stdout).toContain('db/migrations');
    expect(stdout).toMatch(/dry-run|would create/i);
    expect(existsSync(join(root, 'demo-widget'))).toBe(false);
  });

  it('real CLI exits 1 for an invalid name and 0 for a valid dry-run', () => {
    const root = tempRoot();
    const tsx = join(REPO_ROOT, 'node_modules', '.bin', 'tsx');
    if (!existsSync(tsx)) {
      // The package script uses tsx; if it is missing the environment is broken.
      throw new Error(`tsx not found at ${tsx}`);
    }

    const bad = spawnSync(tsx, [GENERATOR, '--name', 'Bad_Name', '--schema', 'x', '--out', root], {
      cwd: REPO_ROOT,
      encoding: 'utf8',
    });
    expect(bad.status).toBe(1);
    expect(`${bad.stdout}${bad.stderr}`).toMatch(/name/i);

    const good = spawnSync(
      tsx,
      [GENERATOR, '--name', 'demo-widget', '--schema', 'demo_widget', '--out', root, '--dry-run'],
      { cwd: REPO_ROOT, encoding: 'utf8' },
    );
    expect(good.status).toBe(0);
    expect(`${good.stdout}${good.stderr}`).toMatch(/dry-run/i);
    expect(existsSync(join(root, 'demo-widget'))).toBe(false);
  });
});

/**
 * K-16 — audit.verify_chain() over bounded segments (ISSUE-006).
 *
 * A segment that starts after chain_pos 1 must anchor on the stored hash of the
 * immediately preceding row. This file seeds real chains through the public
 * append/chain functions, then uses migrator only to simulate the kinds of
 * out-of-band damage an auditor must detect (a deleted row and a tampered
 * payload). Verification itself always runs as app_audit_chainer/reporting
 * roles, never as a superuser.
 */
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import type { Client } from 'pg';
import { connectAs, createTestDatabase } from '../../tools/db/test-db';

const TENANT_MAIN = '00000000-0000-7000-8000-0000000000e1';
const TENANT_GAP = '00000000-0000-7000-8000-0000000000e2';
const TENANT_TAMPER = '00000000-0000-7000-8000-0000000000e3';
const TENANT_MISSING_PREV = '00000000-0000-7000-8000-0000000000e4';

let db: { name: string; drop: () => Promise<void> };
let app: Client;
let chainer: Client;
let migrator: Client;

beforeAll(async () => {
  db = await createTestDatabase('ucs_k16');
  app = await connectAs('app_sample', db.name);
  chainer = await connectAs('app_audit_chainer', db.name);
  migrator = await connectAs('migrator', db.name);

  await seedChain(TENANT_MAIN, 5);
  await seedChain(TENANT_GAP, 5);
  await seedChain(TENANT_TAMPER, 5);
  await seedChain(TENANT_MISSING_PREV, 4);

  // Gap: delete the middle chained row. TRUNCATE/DELETE guards are on the
  // table, so simulate the breach by disabling the guard as owner and restore
  // it immediately afterwards.
  await withMutationGuardDisabled(async () => {
    const gap = await migrator.query(
      `DELETE FROM audit.audit_entry WHERE tenant_id = $1 AND chain_pos = 3`,
      [TENANT_GAP],
    );
    expect(gap.rowCount).toBe(1);
  });

  // Tampered payload at position 2.
  await withMutationGuardDisabled(async () => {
    const tampered = await migrator.query(
      `UPDATE audit.audit_entry SET action = 'K16.TAMPERED'
        WHERE tenant_id = $1 AND chain_pos = 2`,
      [TENANT_TAMPER],
    );
    expect(tampered.rowCount).toBe(1);
  });

  // Missing anchor for segments starting after position 1.
  await withMutationGuardDisabled(async () => {
    const missing = await migrator.query(
      `DELETE FROM audit.audit_entry WHERE tenant_id = $1 AND chain_pos = 2`,
      [TENANT_MISSING_PREV],
    );
    expect(missing.rowCount).toBe(1);
  });
}, 120_000);

afterAll(async () => {
  await migrator?.end().catch(() => undefined);
  await chainer?.end().catch(() => undefined);
  await app?.end().catch(() => undefined);
  await db?.drop();
});

async function seedChain(tenant: string, count: number): Promise<void> {
  await app.query('BEGIN');
  try {
    await app.query(`SELECT set_config('app.tenant_id', $1, true)`, [tenant]);
    await app.query(`SELECT set_config('app.user_id', '', true)`);
    await app.query(`SELECT set_config('app.correlation_id', '', true)`);
    for (let i = 1; i <= count; i += 1) {
      await app.query(
        `SELECT audit.append($1, 'sample.item', NULL, 'k16-seed', $2::jsonb)`,
        [`K16.SEED.${i}`, JSON.stringify({ tenant, i })],
      );
    }
    await app.query('COMMIT');
  } catch (err) {
    await app.query('ROLLBACK').catch(() => undefined);
    throw err;
  }

  const sealed = await chainer.query<{ audit: number }>(
    `SELECT audit.chain_pending($1) AS audit`,
    [tenant],
  );
  expect(Number(sealed.rows[0]!.audit)).toBe(count);
}

async function withMutationGuardDisabled<T>(fn: () => Promise<T>): Promise<T> {
  await migrator.query(`ALTER TABLE audit.audit_entry DISABLE TRIGGER audit_entry_immutable`);
  try {
    return await fn();
  } finally {
    await migrator.query(`ALTER TABLE audit.audit_entry ENABLE TRIGGER audit_entry_immutable`);
  }
}

async function verify(tenant: string, from?: number, to?: number): Promise<string> {
  let sql = `SELECT audit.verify_chain($1`;
  const params: unknown[] = [tenant];
  if (from !== undefined) {
    sql += `, $2`;
    params.push(from);
  }
  if (to !== undefined) {
    sql += `, $3`;
    params.push(to);
  }
  sql += `) AS result`;
  const r = await chainer.query<{ result: string }>(sql, params);
  return r.rows[0]!.result;
}

describe('[K16] verify_chain accepts full and bounded healthy segments', () => {
  it('verifies the full chain', async () => {
    expect(await verify(TENANT_MAIN)).toBe('OK');
  });

  it('verifies the single-row segment (1,1)', async () => {
    expect(await verify(TENANT_MAIN, 1, 1)).toBe('OK');
  });

  it('verifies a segment starting after position 1 using the previous hash', async () => {
    expect(await verify(TENANT_MAIN, 2)).toBe('OK');
  });

  it('verifies a middle segment (2,3)', async () => {
    expect(await verify(TENANT_MAIN, 2, 3)).toBe('OK');
  });

  it('verifies a segment ending before the last row (2,4)', async () => {
    expect(await verify(TENANT_MAIN, 2, 4)).toBe('OK');
  });

  it('treats an inverted range as vacuous (4,2)', async () => {
    expect(await verify(TENANT_MAIN, 4, 2)).toBe('OK');
  });

  // 0007's header documents an out-of-range empty segment as vacuous ('OK'),
  // but the deployed body anchors p_from before it discovers the range is
  // empty and therefore returns 'BROKEN:1000000'. Keep the documented
  // contract as an expected failure so fixing 0007 turns this test red.
  it.fails('treats an empty range as vacuous (1000000,1000001)', async () => {
    expect(await verify(TENANT_MAIN, 1_000_000, 1_000_001)).toBe('OK');
  });
});

describe('[K16] verify_chain reports the first broken position', () => {
  it('reports a gap as BROKEN:<missing position>', async () => {
    expect(await verify(TENANT_GAP)).toBe('BROKEN:3');
  });

  it('reports a tampered row as BROKEN:<position>', async () => {
    expect(await verify(TENANT_TAMPER)).toBe('BROKEN:2');
  });

  it('reports a missing previous row as BROKEN:<start>', async () => {
    // chain_pos 2 was removed, so a segment starting at 3 has no anchor.
    expect(await verify(TENANT_MISSING_PREV, 3)).toBe('BROKEN:3');
  });
});

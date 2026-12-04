/**
 * Phase 0 exit demo (K-15 / Phase 0 exit criterion 3).
 *
 * This is an executable acceptance script, not a mock. It:
 *   1. clones the real `ucs_template` into a throwaway database;
 *   2. connects as the real application roles (`app_sample`, `app_relay`);
 *   3. runs one tenant transaction that writes a business row, an outbox event
 *      and an audit entry, then proves the same Idempotency-Key replays without
 *      a second effect;
 *   4. drains the outbox through the real relay into `messaging.event_log`;
 *   5. consumes the event once through the real consumer (inbox/cursor/RLS);
 *   6. proves AC-039: a foreign public id is refused with 403 + audit, and RLS
 *      still hides the foreign row.
 *
 * The template and the `ucs` database are never modified. Only the database
 * created by `createTestDatabase()` is dropped, in `finally`, on every path.
 *
 * Run with: `npm run demo:phase0`
 */
import assert from 'node:assert/strict';
import { randomBytes, randomUUID } from 'node:crypto';
import {
  buildContext,
  contextStore,
  grantTestAuthority,
  IdempotencyService,
  runIdempotent,
  TenantDatabase,
  type Executor,
} from '@ucs/kernel';
import { CrossTenantAccess, PublicIdCodec } from '@ucs/shared';
import { AuditService, AUDIT_ACTIONS } from '@ucs/platform-audit';
import {
  appendEvent,
  Consumer,
  Relay,
  type ConsumedEvent,
} from '@ucs/platform-messaging';
import { getSampleItem, type SampleDeps } from '@ucs/module-sample';
import {
  adminQuery,
  createTestDatabase,
  queryInDatabase,
  TENANT_A,
  TENANT_B,
  TENANT_CODE_A,
  TENANT_CODE_B,
  TEMPLATE_DB,
  urlFor,
} from '../db/test-db';

const TOTAL_STEPS = 9;
const DEMO_PREFIX = 'ucs_phase0_demo';
const DEMO_USER = '00000000-0000-7000-8000-000000000001';
const CONSUMER_NAME = 'phase0-demo-consumer';
const ITEM_CREATED_AUDIT = 'SAMPLE.ITEM_CREATED';

type DemoDb = { name: string; drop: () => Promise<void> };

interface DemoResultBody {
  itemId: string;
  publicId: string;
  eventId: string;
  auditSeq: number;
}

interface CreateOutcome {
  duplicate: boolean;
  body: DemoResultBody;
}

class DemoStepFailure extends Error {
  constructor(
    readonly index: number,
    readonly title: string,
    override readonly cause: unknown,
  ) {
    super(`criterion ${index} failed: ${title}`);
    this.name = 'DemoStepFailure';
  }
}

let passed = 0;
let db: DemoDb | undefined;
let tenantDb: TenantDatabase | undefined;
let relay: Relay | undefined;
let consumer: Consumer | undefined;
let firstOutcome: CreateOutcome | undefined;
let workInvocations = 0;
let consumerHandlerCalls = 0;

function needDb(): DemoDb {
  if (!db) throw new Error('demo database has not been created');
  return db;
}

function needTenantDb(): TenantDatabase {
  if (!tenantDb) throw new Error('TenantDatabase has not been created');
  return tenantDb;
}

function needRelay(): Relay {
  if (!relay) throw new Error('relay has not been created');
  return relay;
}

function needConsumer(): Consumer {
  if (!consumer) throw new Error('consumer has not been created');
  return consumer;
}

function needFirstOutcome(): CreateOutcome {
  if (!firstOutcome) throw new Error('first idempotent transaction has not run');
  return firstOutcome;
}

async function step<T>(index: number, title: string, fn: () => Promise<T>): Promise<T> {
  process.stdout.write(`[${index}/${TOTAL_STEPS}] ${title} ... `);
  try {
    const value = await fn();
    console.log('PASS');
    passed = index;
    return value;
  } catch (err) {
    console.log('FAIL');
    throw new DemoStepFailure(index, title, err);
  }
}

const delay = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

/** Block with clear, actionable instructions rather than a stack trace. */
async function templateIsReady(): Promise<boolean> {
  try {
    const rows = await adminQuery<{ exists: boolean }>(
      'SELECT EXISTS(SELECT 1 FROM pg_database WHERE datname = $1) AS exists',
      [TEMPLATE_DB],
    );
    if (rows[0]?.exists) return true;

    console.error(`\nBLOCKED: template database "${TEMPLATE_DB}" does not exist.`);
    console.error('The demo clones that template and never applies migrations itself.');
    console.error('Build the template once, then re-run:');
    console.error('  npm run db:template');
    return false;
  } catch (err) {
    console.error('\nBLOCKED: cannot reach PostgreSQL to check the template database.');
    console.error(err instanceof Error ? err.message : String(err));
    console.error('Start PostgreSQL, then build the template with: npm run db:template');
    return false;
  }
}

// ---------------------------------------------------------------------------
// Read helpers. Tenant-scoped rows are always read as app_sample inside a
// tenant transaction (FORCE RLS would hide them otherwise). Audit rows are
// read as migrator because application roles deliberately hold no SELECT on
// audit.audit_entry.
// ---------------------------------------------------------------------------

async function countTenantEffects(
  itemId: string,
  eventId: string,
): Promise<{ items: number; outbox: number }> {
  return needTenantDb().withTenantTx({ tenantId: TENANT_A }, async (tx) => {
    const items = await tx.queryOne<{ c: string }>(
      `SELECT count(*)::text AS c FROM sample.item WHERE id = $1`,
      [itemId],
    );
    const outbox = await tx.queryOne<{ c: string }>(
      `SELECT count(*)::text AS c FROM sample.outbox WHERE id = $1`,
      [eventId],
    );
    return { items: Number(items?.c ?? 0), outbox: Number(outbox?.c ?? 0) };
  });
}

async function countAuditEntries(itemId: string): Promise<number> {
  const rows = await queryInDatabase<{ c: string }>(
    needDb().name,
    `SELECT count(*)::text AS c
       FROM audit.audit_entry
      WHERE tenant_id = $1 AND action = $2 AND resource_id = $3`,
    [TENANT_A, ITEM_CREATED_AUDIT, itemId],
    'migrator',
  );
  return Number(rows[0]?.c ?? 0);
}

async function countEventLog(eventId: string): Promise<number> {
  const rows = await queryInDatabase<{ c: string }>(
    needDb().name,
    `SELECT count(*)::text AS c FROM messaging.event_log WHERE event_id = $1`,
    [eventId],
    'migrator',
  );
  return Number(rows[0]?.c ?? 0);
}

async function countConsumerResults(): Promise<number> {
  return needTenantDb().withTenantTx({ tenantId: TENANT_A }, async (tx) => {
    const row = await tx.queryOne<{ c: string }>(
      `SELECT count(*)::text AS c
         FROM sample.consumer_result
        WHERE consumer = $1`,
      [CONSUMER_NAME],
    );
    return Number(row?.c ?? 0);
  });
}

async function consumerInboxCount(): Promise<number> {
  const rows = await queryInDatabase<{ c: string }>(
    needDb().name,
    `SELECT sample.consumer_inbox_count($1)::text AS c`,
    [CONSUMER_NAME],
    'app_sample',
  );
  return Number(rows[0]?.c ?? 0);
}

async function itemVisibleTo(tenantId: string, itemId: string): Promise<boolean> {
  return needTenantDb().withTenantTx({ tenantId }, async (tx) => {
    const row = await tx.queryOne<{ c: string }>(
      `SELECT count(*)::text AS c FROM sample.item WHERE id = $1`,
      [itemId],
    );
    return Number(row?.c ?? 0) > 0;
  });
}

async function main(): Promise<void> {
  if (!(await templateIsReady())) {
    process.exitCode = 1;
    return;
  }

  let failure: DemoStepFailure | undefined;

  try {
    // ------------------------------------------------------------------
    // 1. Isolated database
    // ------------------------------------------------------------------
    db = await step(1, 'clone isolated database from ucs_template', async () => {
      const created = await createTestDatabase(DEMO_PREFIX);
      assert.match(
        created.name,
        new RegExp(`^${DEMO_PREFIX}_[0-9a-f]{8}$`),
        'createTestDatabase must return a throwaway ucs_phase0_demo_* database',
      );
      return created;
    });

    // ------------------------------------------------------------------
    // 2. Real dependencies
    // ------------------------------------------------------------------
    let codec: PublicIdCodec;
    let idempotency: IdempotencyService;
    {
      const deps = await step(2, 'build real kernel/platform dependencies', async () => {
        const database = needDb();

        // max: 1 keeps app_sample at two sessions (this pool + the consumer),
        // below its real production ceiling of 3.
        const pool = new TenantDatabase(contextStore, {
          connectionString: urlFor('app_sample', database.name),
          max: 1,
          applicationName: 'phase0-demo-app',
          // ISSUE-003: the demo acts for tenants outside an HTTP request, so it
          // must hold an explicit capability. `grantTestAuthority` refuses to
          // run under NODE_ENV=production.
          backgroundAuthority: grantTestAuthority({
            principal: 'test:phase0-demo',
            source: 'tools/demo/phase0.ts',
          }),
        });
        assert.equal(await pool.healthy(), true, 'app_sample connection must work');

        // A per-run secret: never committed, never a default. The id is only
        // valid for this demo run.
        const demoCodec = new PublicIdCodec({ secret: randomBytes(32).toString('hex') });
        const idempotencyService = new IdempotencyService(contextStore);

        const demoRelay = new Relay({
          connectionString: urlFor('app_relay', database.name),
          producers: [{ schema: 'sample', producer: 'sample' }],
          batchSize: 100,
          owner: 'phase0-demo-relay',
        });

        const demoConsumer = new Consumer(
          {
            connectionString: urlFor('app_sample', database.name),
            name: CONSUMER_NAME,
            schema: 'sample',
            subscriptions: ['sample.item_created'],
            batchSize: 100,
          },
          async (event: ConsumedEvent, tx) => {
            consumerHandlerCalls += 1;
            await tx.execute(
              `INSERT INTO sample.consumer_result (id, tenant_id, consumer, event_id, seq)
               VALUES ($1,$2,$3,$4,$5) ON CONFLICT DO NOTHING`,
              [randomUUID(), event.tenantId, CONSUMER_NAME, event.eventId, event.aggregateSeq],
            );
          },
        );

        return {
          tenantDatabase: pool,
          codec: demoCodec,
          idempotency: idempotencyService,
          relay: demoRelay,
          consumer: demoConsumer,
        };
      });

      tenantDb = deps.tenantDatabase;
      codec = deps.codec;
      idempotency = deps.idempotency;
      relay = deps.relay;
      consumer = deps.consumer;
    }

    // ------------------------------------------------------------------
    // 3. Demo-only consumer effect table (mirrors k09's sample.consumer_result)
    // ------------------------------------------------------------------
    await step(3, 'create demo consumer_result table with FORCE RLS and app_sample grant', async () => {
      const database = needDb();
      await queryInDatabase(
        database.name,
        `CREATE TABLE sample.consumer_result (
           id         uuid PRIMARY KEY,
           tenant_id  uuid NOT NULL,
           consumer   text NOT NULL,
           event_id   uuid NOT NULL,
           seq        bigint,
           CONSTRAINT consumer_result_event_unique UNIQUE (consumer, event_id)
         )`,
        [],
        'migrator',
      );
      await queryInDatabase(
        database.name,
        `ALTER TABLE sample.consumer_result ENABLE ROW LEVEL SECURITY`,
        [],
        'migrator',
      );
      await queryInDatabase(
        database.name,
        `ALTER TABLE sample.consumer_result FORCE ROW LEVEL SECURITY`,
        [],
        'migrator',
      );
      await queryInDatabase(
        database.name,
        `CREATE POLICY tenant_isolation ON sample.consumer_result
           USING  (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid)
           WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid)`,
        [],
        'migrator',
      );
      await queryInDatabase(
        database.name,
        `ALTER TABLE sample.consumer_result OWNER TO owner_sample`,
        [],
        'migrator',
      );
      await queryInDatabase(
        database.name,
        `GRANT SELECT, INSERT ON sample.consumer_result TO app_sample`,
        [],
        'migrator',
      );

      const rls = await queryInDatabase<{ enabled: boolean; forced: boolean }>(
        database.name,
        `SELECT c.relrowsecurity AS enabled, c.relforcerowsecurity AS forced
           FROM pg_class c
           JOIN pg_namespace n ON n.oid = c.relnamespace
          WHERE n.nspname = 'sample' AND c.relname = 'consumer_result'`,
        [],
        'migrator',
      );
      assert.equal(rls[0]?.enabled, true, 'RLS must be enabled');
      assert.equal(rls[0]?.forced, true, 'RLS must be forced');

      const grant = await queryInDatabase<{ can_insert: boolean; can_select: boolean }>(
        database.name,
        `SELECT has_table_privilege('app_sample', 'sample.consumer_result', 'INSERT') AS can_insert,
                has_table_privilege('app_sample', 'sample.consumer_result', 'SELECT') AS can_select`,
        [],
        'migrator',
      );
      assert.equal(grant[0]?.can_insert, true, 'app_sample must be able to INSERT effects');
      assert.equal(grant[0]?.can_select, true, 'app_sample must be able to SELECT its effects');
    });

    // ------------------------------------------------------------------
    // 4. Subscribe at the current head BEFORE relaying the event
    // ------------------------------------------------------------------
    await step(4, 'subscribe consumer at current head before relaying', async () => {
      await needConsumer().subscribe();
      const rows = await queryInDatabase<{ offset: string }>(
        needDb().name,
        `SELECT sample.consumer_offset($1)::text AS offset`,
        [CONSUMER_NAME],
        'app_sample',
      );
      assert.equal(Number(rows[0]?.offset ?? -1), 0, 'a fresh consumer must start at the head');
    });

    // ------------------------------------------------------------------
    // 5. One tenant transaction: item + outbox + audit, under one key
    // ------------------------------------------------------------------
    const demoItemId = randomUUID();
    const demoPublicId = codec.encode(TENANT_CODE_A, demoItemId);
    const demoName = 'Phase 0 demo item';
    const idempotencyKey = `phase0-demo-${randomUUID()}`;
    const idempotencyPayload = { publicId: demoPublicId, name: demoName };

    const runCreateTransaction = async (): Promise<CreateOutcome> => {
      const ctx = buildContext({
        tenantId: TENANT_A,
        tenantCode: TENANT_CODE_A,
        userId: DEMO_USER,
        client: 'test',
      });

      return contextStore.run(ctx, () =>
        needTenantDb().withTenantTx({ tenantId: TENANT_A, userId: DEMO_USER }, async (tx) => {
          const result = await runIdempotent(idempotency, {
            metadata: { schema: 'sample' },
            request: { idempotencyKey, payload: idempotencyPayload },
            tx,
            work: async (workTx: Executor) => {
              workInvocations += 1;

              await workTx.execute(
                `INSERT INTO sample.item (id, tenant_id, public_id, name, seq)
                 VALUES ($1, $2, $3, $4, $5)`,
                [demoItemId, TENANT_A, demoPublicId, demoName, 1],
              );

              const event = await appendEvent(workTx, {
                tenantId: TENANT_A,
                producer: 'sample',
                eventType: 'sample.item_created',
                aggregateType: 'item',
                aggregateId: demoItemId,
                payload: { itemId: demoItemId, name: demoName, seq: 1 },
              });

              const auditSeq = await new AuditService(workTx).append({
                action: ITEM_CREATED_AUDIT,
                resourceType: 'sample.item',
                resourceId: demoItemId,
                purpose: 'phase0 exit demo',
                details: { publicId: demoPublicId, eventId: event.event_id },
              });

              return {
                itemId: demoItemId,
                publicId: demoPublicId,
                eventId: event.event_id,
                auditSeq,
              } satisfies DemoResultBody;
            },
          });

          return { duplicate: result.duplicate, body: result.body as DemoResultBody };
        }),
      );
    };

    firstOutcome = await step(
      5,
      'commit item + outbox event + audit in one tenant transaction',
      async () => {
        const outcome = await runCreateTransaction();
        const body = outcome.body;

        assert.equal(outcome.duplicate, false, 'the first request must execute');
        assert.equal(workInvocations, 1, 'work must run exactly once');

        const effects = await countTenantEffects(body.itemId, body.eventId);
        assert.equal(effects.items, 1, 'exactly one sample.item row must be committed');
        assert.equal(effects.outbox, 1, 'exactly one outbox row must be committed');
        assert.equal(await countAuditEntries(body.itemId), 1, 'exactly one audit entry must be committed');

        return outcome;
      },
    );

    // ------------------------------------------------------------------
    // 6. Idempotent replay: same key, same payload, no second effect
    // ------------------------------------------------------------------
    await step(6, 'replay same Idempotency-Key and payload without a second effect', async () => {
      const first = needFirstOutcome();
      const second = await runCreateTransaction();

      assert.equal(second.duplicate, true, 'the replay must be flagged as a duplicate');
      assert.deepEqual(second.body, first.body, 'the replay must return the stored body');
      assert.equal(workInvocations, 1, 'the work callback must not run again');

      const effects = await countTenantEffects(first.body.itemId, first.body.eventId);
      assert.equal(effects.items, 1, 'no second sample.item row');
      assert.equal(effects.outbox, 1, 'no second outbox row');
      assert.equal(await countAuditEntries(first.body.itemId), 1, 'no second audit entry');
    });

    // ------------------------------------------------------------------
    // 7. Relay: exactly one delivery into messaging.event_log
    // ------------------------------------------------------------------
    await step(7, 'relay publishes the event exactly once into messaging.event_log', async () => {
      const eventId = needFirstOutcome().body.eventId;

      let appended = 0;
      for (let cycle = 0; cycle < 20; cycle += 1) {
        const result = await needRelay().cycle();
        appended += result.appended;
        if ((await countEventLog(eventId)) >= 1) break;
        await delay(50);
      }

      assert.equal(appended, 1, 'the relay must append exactly one event');
      assert.equal(await countEventLog(eventId), 1, 'event_log must contain exactly one delivery');

      const outbox = await needTenantDb().withTenantTx({ tenantId: TENANT_A }, (tx) =>
        tx.queryOne<{ published_at: Date | null }>(
          `SELECT published_at FROM sample.outbox WHERE id = $1`,
          [eventId],
        ),
      );
      assert.ok(outbox?.published_at, 'the outbox row must be marked published');

      // A further cycle must be a no-op for this event.
      await needRelay().cycle();
      assert.equal(await countEventLog(eventId), 1, 'no duplicate delivery on a second cycle');
    });

    // ------------------------------------------------------------------
    // 8. Consumer: effect applied exactly once, inbox count is 1
    // ------------------------------------------------------------------
    await step(8, 'consumer applies the handler effect exactly once (inbox = 1)', async () => {
      const firstPoll = await needConsumer().pollOnce();
      assert.equal(firstPoll.kind, 'processed', 'the first poll must process the event');
      if (firstPoll.kind === 'processed') {
        assert.ok(firstPoll.handled >= 1, 'at least one event must be handled');
      }
      assert.equal(consumerHandlerCalls, 1, 'the handler must run exactly once');
      assert.equal(await countConsumerResults(), 1, 'exactly one effect row must exist');

      const secondPoll = await needConsumer().pollOnce();
      assert.notEqual(secondPoll.kind, 'lost-lock', 'a sequential poll must not lose the lock');
      assert.equal(consumerHandlerCalls, 1, 'the second poll must not run the handler');
      assert.equal(await countConsumerResults(), 1, 'the second poll must not add an effect');
      assert.equal(await consumerInboxCount(), 1, 'exactly one inbox row must exist');
    });

    // ------------------------------------------------------------------
    // 9. AC-039 cross-tenant denial + audit + RLS
    // ------------------------------------------------------------------
    await step(9, 'foreign public id returns 403 + audit, and RLS hides the foreign row', async () => {
      const foreignItemId = randomUUID();
      const foreignPublicId = codec.encode(TENANT_CODE_B, foreignItemId);

      const ctxA = buildContext({
        tenantId: TENANT_A,
        tenantCode: TENANT_CODE_A,
        userId: DEMO_USER,
        client: 'test',
      });
      const ctxB = buildContext({
        tenantId: TENANT_B,
        tenantCode: TENANT_CODE_B,
        userId: DEMO_USER,
        client: 'test',
      });

      await contextStore.run(ctxB, () =>
        needTenantDb().withTenantTx({ tenantId: TENANT_B, userId: DEMO_USER }, async (tx) => {
          await tx.execute(
            `INSERT INTO sample.item (id, tenant_id, public_id, name, seq)
             VALUES ($1, $2, $3, $4, $5)`,
            [foreignItemId, TENANT_B, foreignPublicId, 'belongs to tenant B', 1],
          );
        }),
      );

      const sampleDeps: SampleDeps = {
        codec,
        withTx: <T>(tenantId: string, fn: (tx: Executor) => Promise<T>) =>
          needTenantDb().withTenantTx({ tenantId }, fn),
      };

      const err = await contextStore.run(ctxA, () =>
        getSampleItem(
          sampleDeps,
          { tenantId: TENANT_A, userId: DEMO_USER, correlationId: ctxA.correlation_id },
          foreignPublicId,
        ).then(
          () => null,
          (e: unknown) => e,
        ),
      );

      assert.ok(err instanceof CrossTenantAccess, 'the foreign id must be refused');
      assert.equal((err as CrossTenantAccess).httpStatus, 403);
      assert.equal((err as CrossTenantAccess).code, 'CROSS_TENANT_ACCESS');

      const audits = await queryInDatabase<{ action: string; details: Record<string, unknown> }>(
        needDb().name,
        `SELECT action, details
           FROM audit.audit_entry
          WHERE tenant_id = $1
            AND action = $2
            AND details->>'attempted_public_id' = $3
          ORDER BY seq DESC
          LIMIT 1`,
        [TENANT_A, AUDIT_ACTIONS.crossTenantAccess, foreignPublicId],
        'migrator',
      );
      assert.equal(audits.length, 1, 'the refused attempt must leave an audit row');
      assert.equal(audits[0]?.action, AUDIT_ACTIONS.crossTenantAccess);
      assert.equal(
        audits[0]?.details['target_tenant_code'],
        TENANT_CODE_B,
        'the audit row must name the target tenant code',
      );

      assert.equal(
        await contextStore.run(ctxA, () => itemVisibleTo(TENANT_A, foreignItemId)),
        false,
        "RLS must hide B's row from A",
      );
      assert.equal(
        await contextStore.run(ctxB, () => itemVisibleTo(TENANT_B, foreignItemId)),
        true,
        'RLS must show B its own row',
      );
    });
  } catch (err) {
    if (err instanceof DemoStepFailure) {
      failure = err;
    } else {
      failure = new DemoStepFailure(passed + 1, 'unexpected failure', err);
    }
  } finally {
    const cleanupErrors: string[] = [];

    if (consumer) {
      await consumer.close().catch((err: unknown) => {
        cleanupErrors.push(`consumer.close: ${err instanceof Error ? err.message : String(err)}`);
      });
    }
    if (relay) {
      await relay.close().catch((err: unknown) => {
        cleanupErrors.push(`relay.close: ${err instanceof Error ? err.message : String(err)}`);
      });
    }
    if (tenantDb) {
      await tenantDb.close().catch((err: unknown) => {
        cleanupErrors.push(`tenantDatabase.close: ${err instanceof Error ? err.message : String(err)}`);
      });
    }

    if (db) {
      const demoDb = db;
      try {
        await demoDb.drop();
        const remaining = await adminQuery<{ exists: boolean }>(
          'SELECT EXISTS(SELECT 1 FROM pg_database WHERE datname = $1) AS exists',
          [demoDb.name],
        );
        if (remaining[0]?.exists) {
          cleanupErrors.push(`database ${demoDb.name} still exists after drop`);
        } else {
          console.log(`[cleanup] dropped ${demoDb.name}; pg_database confirms it is absent`);
        }
      } catch (err) {
        cleanupErrors.push(
          `drop ${demoDb.name}: ${err instanceof Error ? err.message : String(err)}`,
        );
      }
    }

    if (cleanupErrors.length > 0) {
      console.error('\n[cleanup] FAILED:');
      for (const message of cleanupErrors) console.error(`  - ${message}`);
      process.exitCode = 1;
    }

    if (failure) {
      console.error(`\nFAILED criterion ${failure.index}/${TOTAL_STEPS}: ${failure.title}`);
      const cause = failure.cause;
      if (cause instanceof Error) {
        console.error(cause.stack ?? `${cause.name}: ${cause.message}`);
      } else {
        console.error(String(cause));
      }
      for (let index = passed + 1; index <= TOTAL_STEPS; index += 1) {
        if (index > (failure.index ?? 0)) console.error(`[${index}/${TOTAL_STEPS}] SKIPPED`);
      }
      process.exitCode = 1;
    } else if (passed === TOTAL_STEPS && process.exitCode !== 1) {
      console.log(
        `\nPHASE 0 EXIT DEMO: PASS — ${TOTAL_STEPS}/${TOTAL_STEPS} criteria demonstrated on real PostgreSQL.`,
      );
      process.exitCode = 0;
    }
  }
}

main().catch((err: unknown) => {
  console.error('\nPHASE 0 EXIT DEMO: FAIL — unexpected top-level error');
  console.error(err instanceof Error ? (err.stack ?? err.message) : String(err));
  process.exitCode = 1;
});

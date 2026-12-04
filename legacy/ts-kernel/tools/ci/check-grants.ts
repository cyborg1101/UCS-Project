/**
 * check:grants (K-15)
 *
 * Guards the PostgreSQL privilege surface established by
 * db/migrations/0007_security_hardening.sql:
 *   1. no project function is executable by PUBLIC;
 *   2. reporting_reader has no write privilege;
 *   3. every SECURITY DEFINER function pins a safe search_path;
 *   4. every *explicit* EXECUTE grantee is inside the 0007 allowlist (the
 *      function owner is always implicitly allowed);
 *   5. only migration principals may be members of a function-owner role.
 *
 * Rule 4 reads the catalog ACL (`aclexplode(proacl)`) instead of calling
 * has_function_privilege() for every role. The two are not equivalent:
 * migrator is a member of relay_reader and consumer_reader so it can create
 * functions owned by those NOLOGIN roles, and PostgreSQL therefore reports
 * EXECUTE for migrator through role membership. That inherited privilege is
 * not a grant and cannot be revoked while migrator keeps the membership it
 * needs. Rule 5 keeps the real guarantee: no runtime application role may be
 * a member of an owner role and inherit its privileges.
 *
 * Superusers are intentionally excluded: PostgreSQL lets them execute
 * everything regardless of ACL. The migration separately requires
 * SECURITY DEFINER owners to be non-superuser and non-BYPASSRLS (rule 3's
 * owner check is covered by the integration spec).
 */
import { Client } from 'pg';

export const PROJECT_SCHEMAS = ['sample', 'audit', 'messaging', 'platform', 'kernel'];

/** Migration principals allowed to hold membership in function-owner roles. */
export const OWNER_ROLE_MIGRATION_PRINCIPALS = ['migrator'];

/**
 * Every role the running application connects as. `reporting_reader` is
 * included even though it is not a write path: a read-only login that can
 * create objects in `public` could still install a shadowing relation.
 */
export const RUNTIME_ROLES = [
  'app_sample',
  'app_relay',
  'app_audit_chainer',
  'app_kernel',
  'reporting_reader',
];

/** Explicit EXECUTE grants from 0007_security_hardening.sql, keyed by signature. */
export const EXPECTED_EXECUTE: Record<string, string[]> = {
  'audit.append(text,text,uuid,text,jsonb,text)': ['app_sample', 'app_relay'],
  'audit.canonical(jsonb)': ['app_audit_chainer', 'reporting_reader', 'migrator'],
  'audit.canonical_entry(audit.audit_entry)': [],
  'audit.chain_pending(uuid,integer)': ['app_audit_chainer', 'migrator'],
  'audit.ensure_month_partition(timestamp with time zone)': ['migrator'],
  'audit.forbid_audit_drop()': [],
  'audit.forbid_mutation()': [],
  'audit.forbid_truncate()': [],
  'audit.verify_chain(uuid,bigint,bigint)': [
    'reporting_reader',
    'migrator',
    'app_audit_chainer',
  ],
  'kernel.cancel_job(uuid)': ['app_kernel', 'app_sample'],
  'kernel.next_aggregate_seq(uuid,uuid)': [],
  'kernel.outbox_ack(uuid[])': ['app_relay'],
  'kernel.outbox_fetch(integer)': ['app_relay'],
  'kernel.publish_due_jobs(integer,text)': ['app_kernel'],
  'kernel.schedule_job(text,text,timestamp with time zone,jsonb,interval,text)': [
    'app_kernel',
    'app_sample',
  ],
  'messaging.acquire_lease(text,integer)': ['app_relay'],
  'messaging.current_epoch()': [],
  'messaging.ensure_month_partition(timestamp with time zone)': ['migrator'],
  'messaging.max_log_seq()': ['app_sample', 'app_relay'],
  'messaging.outbox_unpublished_age(text)': ['app_relay'],
  'messaging.read_subscribed(text,bigint,integer)': ['app_relay', 'app_sample'],
  'messaging.relay_batch(bigint,jsonb)': ['app_relay'],
  'messaging.release_lease(bigint)': ['app_relay'],
  'messaging.renew_lease(bigint,integer)': ['app_relay'],
  'messaging.subscribe(text,text)': ['app_relay', 'app_sample'],
  'sample.consumer_advance(text,bigint)': ['app_sample'],
  'sample.consumer_applied_seq(text,uuid)': ['app_sample'],
  'sample.consumer_dead_letter(text,uuid,uuid,uuid,bigint,jsonb,text,bigint)': ['app_sample'],
  'sample.consumer_dead_letters(text)': ['app_sample'],
  'sample.consumer_ensure(text,bigint)': ['app_sample'],
  'sample.consumer_inbox_count(text)': ['app_sample'],
  'sample.consumer_is_dead(text,uuid,integer)': ['app_sample'],
  'sample.consumer_is_parked(text,uuid)': ['app_sample'],
  'sample.consumer_offset(text)': ['app_sample'],
  'sample.consumer_park(text,uuid,uuid,uuid,bigint,bigint,bigint)': ['app_sample'],
  'sample.consumer_record(text,uuid,uuid,uuid,bigint,bigint)': ['app_sample'],
  'sample.consumer_release_followers(text,uuid,bigint)': ['app_sample'],
  'sample.consumer_rewind(text,bigint)': ['app_sample'],
  'sample.consumer_seen(text,uuid)': ['app_sample'],
  'sample.dlq_replay_aggregate(text,uuid)': ['app_sample', 'app_relay'],
  'sample.dlq_skip(uuid,text)': ['app_sample', 'app_relay'],
  'sample.next_aggregate_seq(uuid,uuid)': ['app_sample'],
  'sample.outbox_ack(uuid[])': ['app_relay'],
  'sample.outbox_fetch(integer)': ['app_relay'],
  'sample.parked_for_consumer(text)': ['app_sample', 'app_relay'],
};

export interface GrantFinding {
  schema: string;
  object: string;
  problem: string;
}

interface FunctionRow {
  signature: string;
  schema_name: string;
  proname: string;
  owner: string;
  prosecdef: boolean;
  proconfig: string[] | null;
  public_exec: boolean;
  exec_roles: string[];
}

interface OwnerRoleMembershipRow {
  owner_role: string;
  member: string;
}

interface TablePrivilegeRow {
  schema_name: string;
  table_name: string;
  can_insert: boolean;
  can_update: boolean;
  can_delete: boolean;
  can_truncate: boolean;
  can_references: boolean;
  can_trigger: boolean;
}

interface SequencePrivilegeRow {
  schema_name: string;
  sequence_name: string;
  can_usage: boolean;
  can_update: boolean;
}

interface SchemaCreateRow {
  role: string;
  can_create: boolean;
}

/**
 * A safe SECURITY DEFINER search_path must be pinned and explicit.
 *
 * `$user` is rejected because it reintroduces a caller-controlled schema.
 * `pg_temp` must be present AND last: PostgreSQL searches the temporary
 * schema first whenever it is absent from search_path, so an unqualified
 * relation or helper reference inside a definer body would resolve to a
 * table the caller created. Naming pg_temp explicitly at the end makes temp
 * resolution the last resort instead of the default (0009 hardening).
 */
function hasSafeSearchPath(proconfig: string[] | null): boolean {
  const searchPath = (proconfig ?? []).find((entry) => entry.startsWith('search_path='));
  if (!searchPath) return false;
  const lower = searchPath.toLowerCase();
  if (lower.includes('$user')) return false;

  const entries = lower
    .slice('search_path='.length)
    .split(',')
    .map((part) => part.trim().replace(/^"|"$/g, ''))
    .filter((part) => part.length > 0);
  return entries.length > 0 && entries[entries.length - 1] === 'pg_temp';
}

export async function findGrantViolations(client: Client): Promise<GrantFinding[]> {
  const findings: GrantFinding[] = [];

  const { rows: functions } = await client.query<FunctionRow>(
    `SELECT p.oid::regprocedure::text AS signature,
            n.nspname AS schema_name,
            p.proname,
            pg_get_userbyid(p.proowner) AS owner,
            p.prosecdef,
            p.proconfig,
            has_function_privilege('public', p.oid, 'EXECUTE') AS public_exec,
            coalesce((
              SELECT array_agg(grantee.rolname::text ORDER BY grantee.rolname)::text[]
                FROM aclexplode(p.proacl) a
                JOIN pg_roles grantee ON grantee.oid = a.grantee
               WHERE a.privilege_type = 'EXECUTE'
                 AND NOT grantee.rolsuper
            ), ARRAY[]::text[]) AS exec_roles
       FROM pg_proc p
       JOIN pg_namespace n ON n.oid = p.pronamespace
      WHERE n.nspname = ANY($1::text[])
      ORDER BY n.nspname, p.proname`,
    [PROJECT_SCHEMAS],
  );

  for (const fn of functions) {
    if (fn.public_exec) {
      findings.push({
        schema: fn.schema_name,
        object: fn.signature,
        problem: 'PUBLIC has EXECUTE',
      });
      // Every role inherits a PUBLIC grant; reporting that once is enough.
      continue;
    }

    if (fn.prosecdef && !hasSafeSearchPath(fn.proconfig)) {
      findings.push({
        schema: fn.schema_name,
        object: fn.signature,
        problem: `SECURITY DEFINER lacks a safe search_path (proconfig=${JSON.stringify(fn.proconfig)})`,
      });
    }

    const allowed = new Set([fn.owner, ...(EXPECTED_EXECUTE[fn.signature] ?? [])]);
    for (const role of fn.exec_roles) {
      if (!allowed.has(role)) {
        findings.push({
          schema: fn.schema_name,
          object: fn.signature,
          problem: `EXECUTE granted to role outside the 0007 allowlist: ${role}`,
        });
      }
    }
  }

  // Rule 4b: no runtime role may create objects in schema `public` (0009).
  //
  // A CREATE privilege on `public` lets an application role install a
  // shadowing relation or function, which is what makes an unqualified
  // reference inside a SECURITY DEFINER body dangerous. The privilege is
  // absent on a fresh PostgreSQL 15+ cluster but *present* on a cluster
  // upgraded from 14, so it is checked explicitly instead of assumed.
  const { rows: publicCreate } = await client.query<SchemaCreateRow>(
    `SELECT r.rolname AS role,
            has_schema_privilege(r.oid, 'public', 'CREATE') AS can_create
       FROM pg_roles r
      WHERE r.rolname = ANY($1::text[])
      ORDER BY r.rolname`,
    [RUNTIME_ROLES],
  );

  for (const row of publicCreate) {
    if (row.can_create) {
      findings.push({
        schema: 'public',
        object: row.role,
        problem: 'runtime role has CREATE on schema public (0009 revoked it from PUBLIC and every runtime role)',
      });
    }
  }

  // Rule 5: a runtime role that becomes a member of relay_reader,
  // consumer_reader or any other function-owner role inherits every privilege
  // of that role, including EXECUTE. Only migration principals may hold it.
  const { rows: ownerMemberships } = await client.query<OwnerRoleMembershipRow>(
    `SELECT owner.rolname AS owner_role,
            member.rolname AS member
       FROM (
         SELECT DISTINCT p.proowner
           FROM pg_proc p
           JOIN pg_namespace n ON n.oid = p.pronamespace
           JOIN pg_roles o ON o.oid = p.proowner
          WHERE n.nspname = ANY($1::text[])
            AND NOT o.rolsuper
       ) owners
       JOIN pg_roles owner ON owner.oid = owners.proowner
       JOIN pg_roles member ON member.oid <> owner.oid
      WHERE NOT member.rolsuper
        AND NOT (member.rolname = ANY($2::text[]))
        AND pg_has_role(member.oid, owner.oid, 'MEMBER')
      ORDER BY owner.rolname, member.rolname`,
    [PROJECT_SCHEMAS, OWNER_ROLE_MIGRATION_PRINCIPALS],
  );

  for (const membership of ownerMemberships) {
    findings.push({
      schema: 'roles',
      object: membership.member,
      problem: `member of function-owner role ${membership.owner_role} outside the migration allowlist`,
    });
  }

  const { rows: tables } = await client.query<TablePrivilegeRow>(
    `SELECT n.nspname AS schema_name,
            c.relname AS table_name,
            has_table_privilege('reporting_reader', c.oid, 'INSERT') AS can_insert,
            has_table_privilege('reporting_reader', c.oid, 'UPDATE') AS can_update,
            has_table_privilege('reporting_reader', c.oid, 'DELETE') AS can_delete,
            has_table_privilege('reporting_reader', c.oid, 'TRUNCATE') AS can_truncate,
            has_table_privilege('reporting_reader', c.oid, 'REFERENCES') AS can_references,
            has_table_privilege('reporting_reader', c.oid, 'TRIGGER') AS can_trigger
       FROM pg_class c
       JOIN pg_namespace n ON n.oid = c.relnamespace
      WHERE n.nspname = ANY('{sample,audit,platform}'::text[])
        AND c.relkind IN ('r', 'p')
      ORDER BY schema_name, table_name`,
  );

  for (const table of tables) {
    const writes = [
      table.can_insert && 'INSERT',
      table.can_update && 'UPDATE',
      table.can_delete && 'DELETE',
      table.can_truncate && 'TRUNCATE',
      table.can_references && 'REFERENCES',
      table.can_trigger && 'TRIGGER',
    ].filter(Boolean);
    if (writes.length > 0) {
      findings.push({
        schema: table.schema_name,
        object: `${table.schema_name}.${table.table_name}`,
        problem: `reporting_reader has write privilege: ${writes.join(', ')}`,
      });
    }
  }

  const { rows: sequences } = await client.query<SequencePrivilegeRow>(
    `SELECT n.nspname AS schema_name,
            c.relname AS sequence_name,
            has_sequence_privilege('reporting_reader', c.oid, 'USAGE') AS can_usage,
            has_sequence_privilege('reporting_reader', c.oid, 'UPDATE') AS can_update
       FROM pg_class c
       JOIN pg_namespace n ON n.oid = c.relnamespace
      WHERE n.nspname = ANY('{sample,audit,platform}'::text[])
        AND c.relkind = 'S'
      ORDER BY schema_name, sequence_name`,
  );

  for (const seq of sequences) {
    if (seq.can_usage || seq.can_update) {
      findings.push({
        schema: seq.schema_name,
        object: `${seq.schema_name}.${seq.sequence_name}`,
        problem: 'reporting_reader has sequence write privilege',
      });
    }
  }

  return findings;
}

async function main(): Promise<void> {
  const url =
    process.env.DATABASE_URL ??
    `postgres://migrator@${process.env.PGHOST ?? '127.0.0.1'}:${process.env.PGPORT ?? '5432'}/${process.env.PGDATABASE ?? 'ucs'}`;
  const client = new Client({ connectionString: url });
  await client.connect();
  try {
    const findings = await findGrantViolations(client);
    if (findings.length > 0) {
      console.error('check:grants FAILED');
      for (const finding of findings) {
        console.error(`  ${finding.object}: ${finding.problem}`);
      }
      process.exitCode = 1;
      return;
    }
    console.log('check:grants OK');
  } finally {
    await client.end();
  }
}

if (require.main === module) {
  main().catch((err) => {
    console.error('check:grants error:', err instanceof Error ? err.message : err);
    process.exit(1);
  });
}

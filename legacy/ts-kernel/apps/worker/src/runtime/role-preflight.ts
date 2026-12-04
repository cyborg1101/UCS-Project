import { Client } from 'pg';
import { expectedRoleFor, WorkerConfigError as ConfigError } from '../config';
import type { WorkerDatabaseVariable } from '../config';

/**
 * Startup role preflight (SAD v2.1 §10.4, `ISSUE-003` sibling finding).
 *
 * `loadConfig` pins each URL's *username* to the documented role, but a
 * connection string is a claim, not proof: `pg_hba.conf` can map any user to any
 * database role (`usermap`), a `.pgpass`/service file can rewrite credentials,
 * and an operator can point the URL at a role whose attributes have been changed
 * since the cluster migration. This preflight therefore asks the server what the
 * session actually is before any background loop starts work:
 *
 *   - `current_user` must equal the expected role;
 *   - the session must not be a superuser or have BYPASSRLS;
 *   - it must not inherit an owner/reader role (migrator membership, owner_*,
 *     *_reader) — those would hand a background loop schema-owner powers.
 *
 * It fails closed: a mismatch aborts worker startup rather than running the
 * relay, the timer loop or the audit chainer under a more privileged identity.
 * Diagnostics name the variable, the expected role and the observed role, and
 * never include the password, host, port or database of the connection string.
 */

export interface RolePreflightTarget {
  variable: WorkerDatabaseVariable;
  /** Effective role the server reported (`current_user`). */
  role: string;
  isSuperuser: boolean;
  bypassRls: boolean;
  /** Roles the session is a member of (direct or inherited), excluding itself. */
  memberships: string[];
}

export interface RolePreflightResult {
  variable: WorkerDatabaseVariable;
  role: string;
}

/** Attribute rows read from `pg_roles` for the connected session. */
interface SessionRoleRow {
  current_user: string;
  rolsuper: boolean;
  rolbypassrls: boolean;
  memberships: string[] | null;
}

/**
 * Attributes that must never belong to a background runtime identity. Kept as a
 * list of *role names* rather than a privilege check because PostgreSQL reports
 * inherited privileges through membership, which is exactly the escalation
 * route this guard closes.
 */
const ESCALATING_MEMBERSHIPS = [
  'postgres',
  'migrator',
  'owner_sample',
  'owner_kernel',
  'relay_reader',
  'consumer_reader',
];

/** SQL is constant; the only variable is the expected-role comparison in JS. */
const SESSION_ROLE_SQL = `
  SELECT current_user AS current_user,
         r.rolsuper AS rolsuper,
         r.rolbypassrls AS rolbypassrls,
         ARRAY(
           SELECT m.rolname
             FROM pg_auth_members am
             JOIN pg_roles m ON m.oid = am.roleid
            WHERE am.member = r.oid
            ORDER BY m.rolname
         ) AS memberships
    FROM pg_roles r
   WHERE r.rolname = current_user
`;

/** Validate one observed session against its expected role. */
export function assertSessionRole(
  target: RolePreflightTarget,
  expectedRole: string,
): void {
  if (target.role !== expectedRole) {
    throw new ConfigError(
      `${target.variable}: server reports current_user=${target.role} but ${expectedRole} is required`,
    );
  }
  if (target.isSuperuser) {
    throw new ConfigError(`${target.variable}: ${target.role} must not be a superuser`);
  }
  if (target.bypassRls) {
    throw new ConfigError(`${target.variable}: ${target.role} must not have BYPASSRLS`);
  }
  const escalated = target.memberships.filter((name) => ESCALATING_MEMBERSHIPS.includes(name));
  if (escalated.length > 0) {
    throw new ConfigError(
      `${target.variable}: ${target.role} must not be a member of ${escalated.join(', ')}`,
    );
  }
}

/**
 * Read the effective session role for one connection string. The client is
 * short-lived and closed in a `finally`, so a failed preflight cannot leave a
 * connection open — `app_relay` and `app_audit_chainer` carry CONNECTION LIMIT 1.
 */
export async function inspectSessionRole(
  variable: WorkerDatabaseVariable,
  connectionString: string,
): Promise<RolePreflightTarget> {
  const client = new Client({ connectionString, application_name: 'ums-worker-preflight' });
  try {
    await client.connect();
    const res = await client.query<SessionRoleRow>(SESSION_ROLE_SQL);
    const row = res.rows[0];
    if (!row) {
      throw new ConfigError(`${variable}: could not read the effective session role`);
    }
    return {
      variable,
      role: row.current_user,
      isSuperuser: row.rolsuper,
      bypassRls: row.rolbypassrls,
      memberships: row.memberships ?? [],
    };
  } catch (err) {
    if (err instanceof ConfigError) throw err;
    // Never surface the driver message verbatim: it can contain the host, port,
    // database name and sometimes the username.
    const code = (err as { code?: unknown } | null)?.code;
    const suffix = typeof code === 'string' ? ` (code ${code})` : '';
    throw new ConfigError(`${variable}: role preflight could not connect${suffix}`);
  } finally {
    await client.end().catch(() => undefined);
  }
}

/**
 * Run the preflight for every configured background connection. Returns the
 * verified role per variable so the runtime can log what it proved, not what it
 * hoped.
 */
export async function verifyRuntimeRoles(
  connectionStringFor: (variable: WorkerDatabaseVariable) => string,
  variables: readonly WorkerDatabaseVariable[],
): Promise<RolePreflightResult[]> {
  const results: RolePreflightResult[] = [];
  for (const variable of variables) {
    const expected = expectedRoleFor(variable);
    const observed = await inspectSessionRole(variable, connectionStringFor(variable));
    assertSessionRole(observed, expected);
    results.push({ variable, role: observed.role });
  }
  return results;
}

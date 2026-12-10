/**
 * Versioned expected connection-pool topology (SAD v2.1 §10.4).
 *
 * This file is the checked-in expectation that `check:pools` compares against
 * both its own arithmetic and the live PostgreSQL catalog (`pg_roles`). It is
 * deliberately limited to the roles and processes that exist in Phase 0.
 *
 * Source of every number:
 *   - `docs/what_to_build/SAD/historical/SAD_v2-1.md` §10.4, table "التحجيم والقيم
 *     الابتدائية" (pool_size, per-process client caps, replicas, ratio column).
 *   - `db/migrations/cluster/0001_roles.sql` (the enforced CONNECTION LIMIT).
 *
 * The SAD rule is: total clients of a role across every process may not exceed
 * `pool_size × 1.25` for hot roles (exam/integrity/identity) and
 * `pool_size × 2.0` for every other role. PgBouncer transaction pooling means
 * the client count may legitimately exceed the PostgreSQL CONNECTION LIMIT,
 * which is why the ratio is the authoritative constraint; the `documentedRatio`
 * column additionally pins the exact SAD row so a topology edit cannot silently
 * drift to the cap.
 *
 * `NOLOGIN` roles never accept client connections and therefore carry no pool.
 * The only documented exception to `pool_size === CONNECTION LIMIT` is a
 * NOLOGIN owner/reader role, for which PostgreSQL stores `-1` (unlimited, but
 * unreachable because the role cannot log in).
 */

export type ProcessName = 'api' | 'jobs' | 'relay' | 'scheduler';

export interface ProcessTopology {
  name: ProcessName;
  /** Number of identical replicas of this process (SAD §10.4 "الأعداد"). */
  replicas: number;
  description: string;
}

/**
 * SAD §10.4 process counts. `relay` and `scheduler` are separate processes even
 * though Phase 0 may deploy one replica of each while developing; the expected
 * topology keeps the documented production count so adding replicas without
 * recalculating the pools fails the gate.
 */
export const PROCESS_TOPOLOGY: readonly ProcessTopology[] = [
  { name: 'api', replicas: 3, description: 'NestJS HTTP API (+ exam-edge in the full SAD)' },
  { name: 'jobs', replicas: 2, description: 'Background jobs / export workers' },
  { name: 'relay', replicas: 2, description: 'Outbox relay (single writer per epoch)' },
  { name: 'scheduler', replicas: 2, description: 'Scheduler / audit hash chainer' },
] as const;

export interface RolePool {
  process: ProcessName;
  /** Maximum clients one replica of `process` may open for this role. */
  perProcessMax: number;
}

export interface RoleTopology {
  role: string;
  /** SAD §10.4 pool_size; PostgreSQL CONNECTION LIMIT must equal this. */
  connectionLimit: number;
  canLogin: boolean;
  /** SAD §10.4 "الأدوار الساخنة": exam, integrity, identity. */
  hot: boolean;
  /** Exact ratio printed in the SAD §10.4 table (clients / pool_size). */
  documentedRatio: number;
  pools: readonly RolePool[];
  note: string;
}

/**
 * SAD §10.4 ratio caps.
 * - hot roles: 1.25
 * - all other roles: 2.0
 */
export const RATIO_CAP = {
  hot: 1.25,
  nonHot: 2.0,
} as const;

export function ratioCapFor(role: Pick<RoleTopology, 'hot'>): number {
  return role.hot ? RATIO_CAP.hot : RATIO_CAP.nonHot;
}

/**
 * Phase 0 subset of the SAD §10.4 table.
 *
 * The sample module is the only business module in this repository, so the
 * `app_sample` row replaces the future `app_<module>` rows. `reporting_reader`
 * and the relay/scheduler roles are included because their limits are already
 * created by the cluster migration and are the tightest roles in the system
 * (CONNECTION LIMIT 1 for `app_relay` and `app_audit_chainer`).
 */
export const POOL_TOPOLOGY: readonly RoleTopology[] = [
  {
    role: 'app_sample',
    connectionLimit: 3,
    canLogin: true,
    hot: false,
    documentedRatio: 1.0,
    pools: [{ process: 'api', perProcessMax: 1 }],
    note: 'Sample module API pool: 1 client × 3 api replicas = 3, exactly the limit.',
  },
  {
    role: 'app_kernel',
    connectionLimit: 4,
    canLogin: true,
    hot: false,
    documentedRatio: 1.75,
    pools: [
      { process: 'api', perProcessMax: 1 },
      { process: 'jobs', perProcessMax: 1 },
      { process: 'scheduler', perProcessMax: 1 },
    ],
    note: 'Kernel timers: api 1×3 + jobs 1×2 + scheduler 1×2 = 7 clients; SAD §10.4 ratio 1.75.',
  },
  {
    role: 'reporting_reader',
    connectionLimit: 4,
    canLogin: true,
    hot: false,
    documentedRatio: 2.0,
    pools: [
      { process: 'api', perProcessMax: 2 },
      { process: 'jobs', perProcessMax: 1 },
    ],
    note: 'Read-only reporting: api 2×3 = 6 plus jobs export 1×2 = 2; SAD ratio 2.0.',
  },
  {
    role: 'app_relay',
    connectionLimit: 1,
    canLogin: true,
    hot: false,
    documentedRatio: 2.0,
    pools: [{ process: 'relay', perProcessMax: 1 }],
    note: 'Relay: 1 client × 2 relay replicas = 2; PgBouncer transaction pool size 1.',
  },
  {
    role: 'app_audit_chainer',
    connectionLimit: 1,
    canLogin: true,
    hot: false,
    documentedRatio: 2.0,
    pools: [{ process: 'scheduler', perProcessMax: 1 }],
    note: 'Audit chainer: 1 client × 2 scheduler replicas = 2; pool size 1.',
  },
  {
    role: 'migrator',
    connectionLimit: 8,
    canLogin: true,
    hot: false,
    documentedRatio: 0,
    pools: [],
    note: 'Migration principal, not a runtime pool. Limit 8 is the SAD budget line.',
  },
  {
    role: 'owner_sample',
    connectionLimit: -1,
    canLogin: false,
    hot: false,
    documentedRatio: 0,
    pools: [],
    note: 'NOLOGIN schema owner; no client connections by construction.',
  },
  {
    role: 'owner_kernel',
    connectionLimit: -1,
    canLogin: false,
    hot: false,
    documentedRatio: 0,
    pools: [],
    note: 'NOLOGIN owner of kernel timer tables; no client connections by construction.',
  },
  {
    role: 'relay_reader',
    connectionLimit: -1,
    canLogin: false,
    hot: false,
    documentedRatio: 0,
    pools: [],
    note: 'NOLOGIN owner of relay SECURITY DEFINER functions; no pool.',
  },
  {
    role: 'consumer_reader',
    connectionLimit: -1,
    canLogin: false,
    hot: false,
    documentedRatio: 0,
    pools: [],
    note: 'NOLOGIN owner of consumer-state SECURITY DEFINER functions; no pool.',
  },
] as const;

export const TOPOLOGY_ROLES: readonly string[] = POOL_TOPOLOGY.map((r) => r.role);

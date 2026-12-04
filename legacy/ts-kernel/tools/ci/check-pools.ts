/**
 * check:pools (K-02-T05 / K-14-T05 / K-15)
 *
 * Recomputes the SAD §10.4 connection-pool topology and compares it with the
 * real PostgreSQL catalog. The check is intentionally non-vacuous:
 *
 *   1. The versioned topology in `tools/ci/pool-topology.ts` is validated
 *      structurally (unique roles, known processes, positive caps, NOLOGIN
 *      roles carry no pool, LOGIN roles have a positive CONNECTION LIMIT).
 *   2. Demand is computed as `Σ (replicas × perProcessMax)` per role.
 *   3. The live role's `pg_roles.rolconnlimit` must equal the documented
 *      `pool_size`, and `rolcanlogin` must match the topology.
 *   4. The computed ratio must not drift from the exact SAD row and must not
 *      exceed the documented cap (hot 1.25, non-hot 2.0).
 *
 * The check never writes to the database. It only reads `pg_roles`, which is
 * cluster-wide, so it connects to the maintenance database `postgres` by
 * default instead of `ucs`/`ucs_template`. If PostgreSQL is unreachable the
 * check FAILS; it never passes by default.
 */
import { Client } from 'pg';
import {
  POOL_TOPOLOGY,
  PROCESS_TOPOLOGY,
  ratioCapFor,
  type ProcessName,
  type ProcessTopology,
  type RolePool,
  type RoleTopology,
} from './pool-topology';

export interface TopologyIssue {
  role?: string;
  field: string;
  problem: string;
}

export interface RoleDemandPart {
  process: ProcessName;
  replicas: number;
  perProcessMax: number;
  subtotal: number;
}

export interface RoleDemand {
  role: string;
  canLogin: boolean;
  hot: boolean;
  connectionLimit: number;
  documentedRatio: number;
  ratioCap: number;
  demand: number;
  /** `demand / connectionLimit`, or 0 when there is no demand. */
  ratio: number;
  parts: RoleDemandPart[];
}

export interface RoleEvaluation extends RoleDemand {
  ok: boolean;
  problems: string[];
}

export interface TopologyEvaluation {
  roles: RoleEvaluation[];
  issues: TopologyIssue[];
  ok: boolean;
}

export interface RoleRow {
  rolname: string;
  rolconnlimit: number;
  rolcanlogin: boolean;
}

export interface RoleComparisonFinding {
  role: string;
  problem: string;
}

const EPSILON = 1e-9;

function isPositiveInteger(value: unknown): value is number {
  return typeof value === 'number' && Number.isInteger(value) && value > 0;
}

function isInteger(value: unknown): value is number {
  return typeof value === 'number' && Number.isInteger(value);
}

function processByName(
  processes: readonly ProcessTopology[],
  name: string,
): ProcessTopology | undefined {
  return processes.find((p) => p.name === name);
}

/**
 * Structural validation. It is exported so `tests/unit/check-pools.spec.ts`
 * can exercise bad topologies without touching PostgreSQL.
 */
export function validateTopology(
  topology: readonly RoleTopology[],
  processes: readonly ProcessTopology[] = PROCESS_TOPOLOGY,
): TopologyIssue[] {
  const issues: TopologyIssue[] = [];

  if (topology.length === 0) {
    issues.push({ field: 'roles', problem: 'topology is empty' });
  }
  if (processes.length === 0) {
    issues.push({ field: 'processes', problem: 'process topology is empty' });
  }

  const processNames = new Set<string>();
  for (const process of processes) {
    if (process.name.trim() === '') {
      issues.push({ field: 'processes', problem: 'process has an empty name' });
    }
    if (processNames.has(process.name)) {
      issues.push({ field: 'processes', problem: `duplicate process ${process.name}` });
    }
    processNames.add(process.name);
    if (!isPositiveInteger(process.replicas)) {
      issues.push({
        field: `processes.${process.name}.replicas`,
        problem: `replicas must be a positive integer, got ${String(process.replicas)}`,
      });
    }
  }

  const roleNames = new Set<string>();
  for (const role of topology) {
    if (role.role.trim() === '') {
      issues.push({ field: 'roles', problem: 'role has an empty name' });
      continue;
    }
    if (roleNames.has(role.role)) {
      issues.push({ role: role.role, field: 'role', problem: 'duplicate role' });
    }
    roleNames.add(role.role);

    if (!isInteger(role.connectionLimit)) {
      issues.push({
        role: role.role,
        field: 'connectionLimit',
        problem: `CONNECTION LIMIT must be an integer, got ${String(role.connectionLimit)}`,
      });
    } else if (role.canLogin && role.connectionLimit <= 0) {
      issues.push({
        role: role.role,
        field: 'connectionLimit',
        problem: `LOGIN role needs a positive CONNECTION LIMIT, got ${role.connectionLimit}`,
      });
    } else if (!role.canLogin && role.connectionLimit !== -1) {
      issues.push({
        role: role.role,
        field: 'connectionLimit',
        problem: `NOLOGIN role must use -1 (unlimited but unreachable), got ${role.connectionLimit}`,
      });
    }

    if (typeof role.canLogin !== 'boolean') {
      issues.push({ role: role.role, field: 'canLogin', problem: 'canLogin must be boolean' });
    }
    if (typeof role.hot !== 'boolean') {
      issues.push({ role: role.role, field: 'hot', problem: 'hot must be boolean' });
    }
    if (
      typeof role.documentedRatio !== 'number' ||
      !Number.isFinite(role.documentedRatio) ||
      role.documentedRatio < 0
    ) {
      issues.push({
        role: role.role,
        field: 'documentedRatio',
        problem: `documentedRatio must be a finite non-negative number, got ${String(role.documentedRatio)}`,
      });
    } else if (role.documentedRatio > ratioCapFor(role) + EPSILON) {
      issues.push({
        role: role.role,
        field: 'documentedRatio',
        problem: `documented ratio ${role.documentedRatio} exceeds the ${role.hot ? 'hot' : 'non-hot'} cap ${ratioCapFor(role)}`,
      });
    }

    if (!Array.isArray(role.pools)) {
      issues.push({ role: role.role, field: 'pools', problem: 'pools must be an array' });
      continue;
    }
    if (!role.canLogin && role.pools.length > 0) {
      issues.push({
        role: role.role,
        field: 'pools',
        problem: 'NOLOGIN role cannot carry client pools',
      });
    }

    const seenProcesses = new Set<string>();
    for (const pool of role.pools as readonly RolePool[]) {
      if (seenProcesses.has(pool.process)) {
        issues.push({
          role: role.role,
          field: `pools.${pool.process}`,
          problem: 'duplicate process in the same role',
        });
      }
      seenProcesses.add(pool.process);
      if (processByName(processes, pool.process) === undefined) {
        issues.push({
          role: role.role,
          field: `pools.${pool.process}`,
          problem: `unknown process ${pool.process}`,
        });
      }
      if (!isPositiveInteger(pool.perProcessMax)) {
        issues.push({
          role: role.role,
          field: `pools.${pool.process}.perProcessMax`,
          problem: `perProcessMax must be a positive integer, got ${String(pool.perProcessMax)}`,
        });
      }
    }
  }

  return issues;
}

/**
 * Pure demand arithmetic. Throws only for an unknown process; callers validate
 * the topology first so the throw indicates a programming error, not bad data.
 */
export function computeRoleDemand(
  role: RoleTopology,
  processes: readonly ProcessTopology[] = PROCESS_TOPOLOGY,
): RoleDemand {
  const parts: RoleDemandPart[] = [];
  for (const pool of role.pools) {
    const process = processByName(processes, pool.process);
    if (!process) {
      throw new Error(`unknown process ${pool.process} in role ${role.role}`);
    }
    parts.push({
      process: pool.process,
      replicas: process.replicas,
      perProcessMax: pool.perProcessMax,
      subtotal: process.replicas * pool.perProcessMax,
    });
  }

  const demand = parts.reduce((sum, part) => sum + part.subtotal, 0);
  const ratio =
    role.connectionLimit > 0 ? demand / role.connectionLimit : demand === 0 ? 0 : Infinity;

  return {
    role: role.role,
    canLogin: role.canLogin,
    hot: role.hot,
    connectionLimit: role.connectionLimit,
    documentedRatio: role.documentedRatio,
    ratioCap: ratioCapFor(role),
    demand,
    ratio,
    parts,
  };
}

/**
 * Computes every role and turns ratio drift into findings. A role is OK when:
 *   - its computed ratio is not above the exact documented SAD ratio, and
 *   - its computed ratio is not above the documented hot/non-hot cap.
 *
 * The documented-ratio check is what makes a change such as adding a third
 * `app_sample` api replica fail even though 3×2/3 = 2.0 would fit the generic
 * non-hot cap: the SAD row for that role is 1.0.
 */
export function evaluateTopology(
  topology: readonly RoleTopology[],
  processes: readonly ProcessTopology[] = PROCESS_TOPOLOGY,
): TopologyEvaluation {
  const issues = validateTopology(topology, processes);
  const roles: RoleEvaluation[] = [];

  if (issues.length === 0) {
    for (const role of topology) {
      const demand = computeRoleDemand(role, processes);
      const problems: string[] = [];

      if (!demand.canLogin && demand.demand > 0) {
        problems.push('NOLOGIN role has client demand');
      }
      if (demand.canLogin && demand.connectionLimit <= 0) {
        problems.push('LOGIN role has no positive CONNECTION LIMIT');
      }
      if (demand.ratio > demand.documentedRatio + EPSILON) {
        problems.push(
          `demand ${demand.demand} / limit ${demand.connectionLimit} = ${demand.ratio.toFixed(2)} exceeds the SAD documented ratio ${demand.documentedRatio.toFixed(2)}`,
        );
      }
      if (demand.ratio > demand.ratioCap + EPSILON) {
        problems.push(
          `demand ratio ${demand.ratio.toFixed(2)} exceeds the ${demand.hot ? 'hot' : 'non-hot'} cap ${demand.ratioCap.toFixed(2)}`,
        );
      }

      roles.push({ ...demand, ok: problems.length === 0, problems });
    }
  }

  return { roles, issues, ok: issues.length === 0 && roles.every((r) => r.ok) };
}

/** Compare the expected topology with the real `pg_roles` rows. */
export function compareWithDatabase(
  topology: readonly RoleTopology[],
  rows: readonly RoleRow[],
): RoleComparisonFinding[] {
  const findings: RoleComparisonFinding[] = [];
  const byName = new Map(rows.map((row) => [row.rolname, row]));

  for (const role of topology) {
    const row = byName.get(role.role);
    if (!row) {
      findings.push({ role: role.role, problem: 'role does not exist in PostgreSQL' });
      continue;
    }
    if (row.rolconnlimit !== role.connectionLimit) {
      findings.push({
        role: role.role,
        problem: `pg_roles.rolconnlimit is ${row.rolconnlimit}, expected ${role.connectionLimit}`,
      });
    }
    if (row.rolcanlogin !== role.canLogin) {
      findings.push({
        role: role.role,
        problem: `pg_roles.rolcanlogin is ${String(row.rolcanlogin)}, expected ${String(role.canLogin)}`,
      });
    }
  }

  return findings;
}

function pad(value: string, width: number): string {
  return value.length >= width ? value : value + ' '.repeat(width - value.length);
}

/** Readable per-role table used on both success and failure. */
export function formatRoleTable(roles: readonly RoleEvaluation[]): string {
  const header = [
    pad('role', 20),
    pad('login', 5),
    pad('limit', 6),
    pad('demand', 6),
    pad('ratio', 6),
    pad('SAD', 6),
    pad('cap', 5),
    'result',
  ].join(' ');
  const lines = [header, '-'.repeat(header.length)];
  for (const role of roles) {
    lines.push(
      [
        pad(role.role, 20),
        pad(role.canLogin ? 'yes' : 'no', 5),
        pad(String(role.connectionLimit), 6),
        pad(String(role.demand), 6),
        pad(role.ratio.toFixed(2), 6),
        pad(role.documentedRatio.toFixed(2), 6),
        pad(role.ratioCap.toFixed(2), 5),
        role.ok ? 'OK' : 'FAIL',
      ].join(' '),
    );
  }
  return lines.join('\n');
}

/**
 * Default connection: the maintenance database, never a tenant database.
 * `pg_roles` is cluster-wide, so `postgres` is enough and avoids touching the
 * `ucs` / `ucs_template` data during a CI gate.
 */
function createClient(): Client {
  const url = process.env.DATABASE_URL;
  if (url) {
    return new Client({ connectionString: url, connectionTimeoutMillis: 5_000 });
  }
  return new Client({
    host: process.env.PGHOST ?? '127.0.0.1',
    port: Number(process.env.PGPORT ?? '5432'),
    user: process.env.PGUSER ?? 'migrator',
    database: process.env.PGDATABASE ?? 'postgres',
    connectionTimeoutMillis: 5_000,
  });
}

async function main(): Promise<void> {
  const evaluation = evaluateTopology(POOL_TOPOLOGY, PROCESS_TOPOLOGY);

  if (evaluation.roles.length > 0) {
    console.log('check:pools topology (SAD §10.4)');
    console.log(formatRoleTable(evaluation.roles));
  }

  if (!evaluation.ok) {
    console.error('check:pools FAILED: topology validation');
    for (const issue of evaluation.issues) {
      console.error(
        `  [shape] ${issue.role ? `${issue.role}.` : ''}${issue.field}: ${issue.problem}`,
      );
    }
    for (const role of evaluation.roles) {
      for (const problem of role.problems) {
        console.error(`  [ratio] ${role.role}: ${problem}`);
      }
    }
    process.exitCode = 1;
    return;
  }

  const client = createClient();
  try {
    await client.connect();
    const { rows } = await client.query<RoleRow>(
      `SELECT rolname, rolconnlimit, rolcanlogin
         FROM pg_roles
        WHERE rolname = ANY($1::text[])
        ORDER BY rolname`,
      [POOL_TOPOLOGY.map((role) => role.role)],
    );
    const findings = compareWithDatabase(POOL_TOPOLOGY, rows);
    if (findings.length > 0) {
      console.error('check:pools FAILED: PostgreSQL catalog does not match SAD §10.4');
      for (const finding of findings) {
        console.error(`  [catalog] ${finding.role}: ${finding.problem}`);
      }
      process.exitCode = 1;
      return;
    }
  } catch (err) {
    console.error(
      'check:pools FAILED: cannot read pg_roles from PostgreSQL:',
      err instanceof Error ? err.message : err,
    );
    process.exitCode = 1;
    return;
  } finally {
    await client.end().catch(() => undefined);
  }

  console.log('check:pools OK');
}

if (typeof require !== 'undefined' && typeof module !== 'undefined' && require.main === module) {
  main().catch((err) => {
    console.error('check:pools error:', err instanceof Error ? err.message : err);
    process.exit(1);
  });
}

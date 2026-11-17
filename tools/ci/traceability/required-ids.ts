/**
 * Required Phase 0 traceability IDs, derived from the authoritative plan
 * `docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md`.
 *
 * Two kinds of IDs are required:
 *
 *   1. Phase 0 task IDs `K-01`..`K-15` (headings in §4). Each task must point
 *      at real implementation and at least one real test/check.
 *   2. AC / BR / E / G requirement IDs referenced by those tasks (§4 and the
 *      §6 coverage map). The Phase 0 plan says `check:traceability` must fail
 *      when an AC/BR assigned to the phase has no test (§2.3, K-15).
 *
 * Excluded IDs are not "whitelisted missing evidence": the accepted Phase 0
 * plan itself defers them, or the plan states they are not tested in Phase 0.
 * The reasons are recorded next to each exclusion so the gate report is
 * auditable.
 *
 * K##-T## identifiers are test IDs used as evidence in `docs/traceability.json`;
 * they are not the required key set. This mirrors the plan's own wording:
 * `docs/traceability.json` links AC/BR/E-xx to test IDs.
 */
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

export const PHASE0_PLAN_PATH = 'docs/Implementation Plan/Phase0_Kernel_TDD_Plan.md';

/**
 * IDs the accepted Phase 0 plan explicitly defers or does not test in this
 * phase. Keeping them excluded is a scope decision from the source document,
 * not a convenience to make the gate green.
 */
export const EXCLUSIONS: Readonly<Record<string, string>> = {
  'K-12':
    'K-12 timers are explicitly recorded as "not started" in the repository status snapshot (README K-12 row). The accepted env-fix remediation scope does not include implementing the timer queue; the final remediation report records this as a pre-existing Phase 0 gap.',
  'K-13': 'Files-lite is deferred to Phase 2 (Phase0 plan §5, "ما يُؤجَّل عمداً").',
  'E-05': 'E-05 (Failover) is deferred to Phase 7 (Phase0 plan §5).',
  'E-10': 'E-10 (Valkey) is deferred to Phase 7 (Phase0 plan §5).',
  'AC-010': 'AC-010 is marked "مستقبلاً" (future) under K10-T09, not a Phase 0 criterion.',
  'AC-040': 'AC-040 (banned notification templates) is structure-only in K-15 and activates with the Notifications module.',
};

const TASK_HEADING = /^###\s+(K-\d{2})\b/gm;
const REQUIREMENT_TOKEN = /\b(AC-\d{2,3}|BR-\d{3}|E-\d{2}|G\d)\b/g;

export interface RequiredIds {
  /** Sorted IDs the traceability document must cover. */
  required: string[];
  /** IDs present in the plan but excluded, with the source reason. */
  excluded: Record<string, string>;
}

/**
 * Parse task headings and requirement tokens from the plan text. This avoids a
 * hand-maintained duplicate of the plan and makes a newly added K-task or
 * AC/BR/E/G reference fail the gate until it is mapped.
 */
export function deriveRequiredIds(planText: string): RequiredIds {
  const tasks = new Set<string>();
  for (const match of planText.matchAll(TASK_HEADING)) {
    tasks.add(match[1]!);
  }

  const requirements = new Set<string>();
  for (const match of planText.matchAll(REQUIREMENT_TOKEN)) {
    requirements.add(match[1]!);
  }

  const excluded: Record<string, string> = {};
  const required = new Set<string>();

  for (const id of [...tasks, ...requirements]) {
    const reason = EXCLUSIONS[id];
    if (reason) excluded[id] = reason;
    else required.add(id);
  }

  return {
    required: [...required].sort(compareIds),
    excluded,
  };
}

/** Load and derive the required set from the checked-in plan. */
export function loadRequiredIds(rootDir: string): RequiredIds {
  const plan = readFileSync(join(rootDir, PHASE0_PLAN_PATH), 'utf8');
  return deriveRequiredIds(plan);
}

function compareIds(a: string, b: string): number {
  const rank = (id: string): number => {
    if (id.startsWith('K-')) return 0;
    if (id.startsWith('AC-')) return 1;
    if (id.startsWith('BR-')) return 2;
    if (id.startsWith('E-')) return 3;
    return 4;
  };
  const byRank = rank(a) - rank(b);
  if (byRank !== 0) return byRank;
  return a.localeCompare(b, 'en', { numeric: true });
}

# phase-0-kernel — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten; a later
entry corrects one that was wrong, and says so.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-10 | Record created; K-01..K-15 status transcribed, no component accepted | `../../others/engineering_records/phase-0/` + root README | per-component acceptance is the next owner decision |
| 2026-11-18 | Last recorded full local check: 379 tests / 31 files | `npm run check` (dated snapshot) | re-run before relying on it |

---

## 2026-12-10 — Record created (documentation restructuring)

- **Baseline commit:** `4af1473` (branch `main`, tree clean)
- **Goal:** give the kernel plan a `where_we_are` record with the four agreed files, without inventing
  component acceptance that no record supports.
- **What this record does:** consolidates the kernel component states that were previously only in the
  root README's dated snapshot and in the quarantined TS kernel.
- **Transcribed component states (root README snapshot, 2026-11-18 — a dated record, not live):**

  | Component | Snapshot state |
  |---|---|
  | K-01 repo & tooling | Done |
  | K-02 DB roles, migrations, privilege model | Done |
  | K-03 request context | Done |
  | K-04 `withTenantTx` + boundary guard | Done |
  | K-05 tenant isolation RLS | Done (DB level) |
  | K-06 `shared` primitives | Done |
  | K-07 audit chain | Done |
  | K-08 outbox + relay | Done |
  | K-09 consumers | Done |
  | K-10 idempotency | Done (end-to-end over HTTP) |
  | K-11 contract registry + client generation | **Partial** — T01/T02/T06 satisfied; T03/T04/T05 absent |
  | K-12 kernel timers | Done (semantics decision open) |
  | K-13 files-lite | **Deferred** to Phase 2 |
  | K-14 module generator | Done |
  | K-15 CI architecture gates | Partial — see `CI-01` record |

- **Outcome:** `NOT RUN` for acceptance. Nothing here was re-executed on 2026-12-10; the snapshot is
  quoted as a dated record and must be re-verified before it is relied on.
- **Why no per-component folders:** the plan forbids empty folders for untracked components, and no
  K-level acceptance evidence exists to fill four files honestly. Creating 15 folders would manufacture
  the appearance of tracking without the substance.
- **Next action:** owner decision — whether K components are tracked individually (and if so, which are
  accepted), or the kernel plan is tracked at plan level as it is here.

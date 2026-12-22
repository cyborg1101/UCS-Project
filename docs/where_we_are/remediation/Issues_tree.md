# Issues tree — unresolved issues

**Snapshot date:** 2026-12-10 · **Lane update:** 2026-12-20 · **Total indexed: 48 review issues** (all `OPEN`); Phase 0 exit criteria settled at `G0-EXIT` 2026-12-16 — see §5

This file is an **index, not a tracker**. It lists what is unresolved and links to the record that owns
each item. It does not restate a description, a cause or a resolution in full: if this file and the
owning record disagree, the owning record wins and this file is the defect.

**Sources:** `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` (issue status — the single central record, all phases),
`where_we_are/remediation/phase0/issues.md` (technical specifications ISSUE-001..028),
`properties.md` in each component record (exit criteria), and the plan's §4.5 (deliberate deferrals).

> **Prefix collision, declared.** `CI-01..CI-06` below are **review issues** from the 2026-11-18 audit.
> They are not the remediation-plan tasks `CI-01..CI-03` (the pipelines), which are recorded in
> `what_is_built/rising_up/phase-0-remediation/ci-01/`, `.../ci-02/` and `.../ci-03/`; the task
> reports moved on 2026-12-20 and now live under
> `what_is_built/rising_up/phase-0-remediation/ci-01/reports/`, `.../ci-02/reports/` and
> `.../ci-03/reports/`. Both schemes predate this
> tree and neither was renumbered; see `how_to_build/standards/identifier-conventions.md`.

## 1. Blockers — High severity, all `OPEN`

| ID | Title | Severity | State | Component | Owning record |
|---|---|---|---|---|---|
| `API-01` | Prototype keys في StaticAuthnProvider | High | `OPEN` | API application (`legacy/ts-kernel/apps/api`) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §API-01 |
| `API-02` | AuthnGuard ليس Global Guard | High | `OPEN` | API application (`legacy/ts-kernel/apps/api`) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §API-02 |
| `MSG-01` | undefined يلغي Consumer defaults | High | `OPEN` | messaging (outbox/relay/consumer) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §MSG-01 |
| `MSG-02` | Pool/Client error handling وإعادة الاتصال | High | `OPEN` | messaging (outbox/relay/consumer) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §MSG-02 |
| `MSG-03` | dlq_skip يترك Aggregate عالقاً | High | `OPEN` | messaging (outbox/relay/consumer) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §MSG-03 |
| `SEC-01` | صلاحيات Messaging العابرة للـ tenants | High | `OPEN` | kernel platform (tenant isolation / DB roles) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §SEC-01 |
| `SEC-02` | صلاحيات DLQ وConsumer التشغيلية لدور API | High | `OPEN` | kernel platform (tenant isolation / DB roles) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §SEC-02 |

## 2. Open — Medium

| ID | Title | Severity | State | Component | Owning record |
|---|---|---|---|---|---|
| `API-03` | Defaults وقوة أسرار API والدور المتوقع | Medium | `OPEN` | API application (`legacy/ts-kernel/apps/api`) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §API-03 |
| `API-04` | HTTP hardening وHealth endpoints | Medium | `OPEN` | API application (`legacy/ts-kernel/apps/api`) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §API-04 |
| `API-05` | Error Response وi18n | Medium | `OPEN` | API application (`legacy/ts-kernel/apps/api`) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §API-05 |
| `API-06` | تضخم Audit من Cross-Tenant attempts | Medium | `OPEN` | API application (`legacy/ts-kernel/apps/api`) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §API-06 |
| `API-09` | Connection Pool topology | Medium | `OPEN` | API application (`legacy/ts-kernel/apps/api`) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §API-09 |
| `AUD-01` | سلسلة Audit الخاصة بـ NULL tenant | Medium | `OPEN` | audit chain | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §AUD-01 |
| `CI-01` | RLS gate لا يغطي كل الجداول والسياسات | Medium | `OPEN` | gates & CI | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §CI-01 |
| `CI-02` | EXECUTE allowlist مكررة وSearch Path | Medium | `OPEN` | gates & CI | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §CI-02 |
| `CI-03` | ESLint وقواعد Promise/Money | Medium | `OPEN` | gates & CI | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §CI-03 |
| `CI-04` | GitHub Actions security وغياب CI evidence | Medium | `OPEN` | gates & CI | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §CI-04 |
| `CI-05` | Build/workspaces/production start | Medium | `OPEN` | gates & CI | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §CI-05 |
| `CI-06` | صلاحيات OpenCode واسعة | Medium | `OPEN` | gates & CI | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §CI-06 |
| `KRN-01` | إرجاع اتصال مكسور إلى Pool بعد فشل Rollback | Medium | `OPEN` | kernel core (context/pool/transactions) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §KRN-01 |
| `KRN-02` | Idempotency hash لا يميز method/route | Medium | `OPEN` | kernel core (context/pool/transactions) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §KRN-02 |
| `KRN-03` | Logger service name وRedaction | Medium | `OPEN` | kernel core (context/pool/transactions) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §KRN-03 |
| `MIG-01` | اسم قاعدة البيانات حرفي | Medium | `OPEN` | migrations / DB tooling | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §MIG-01 |
| `MIG-02` | Checksum لا يقارن ولا Advisory Lock | Medium | `OPEN` | migrations / DB tooling | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §MIG-02 |
| `MSG-04` | Backoff غير مستخدم/غير مكتمل | Medium | `OPEN` | messaging (outbox/relay/consumer) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §MSG-04 |
| `MSG-05` | max_log_seq وevent_log performance | Medium | `OPEN` | messaging (outbox/relay/consumer) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §MSG-05 |
| `MSG-06` | Outbox fetch starvation | Medium | `OPEN` | messaging (outbox/relay/consumer) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §MSG-06 |
| `MSG-07` | Relay Lease identity/release/backoff | Medium | `OPEN` | messaging (outbox/relay/consumer) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §MSG-07 |
| `MSG-08` | Platform Messaging مرتبط بـ Sample | Medium | `OPEN` | messaging (outbox/relay/consumer) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §MSG-08 |
| `MSG-09` | غياب Retention Policy | Medium | `OPEN` | messaging (outbox/relay/consumer) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §MSG-09 |
| `SEC-03` | DML واسع على جداول Messaging | Medium | `OPEN` | kernel platform (tenant isolation / DB roles) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §SEC-03 |
| `SEC-04` | ضعف قيود `audit.append` | Medium | `OPEN` | kernel platform (tenant isolation / DB roles) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §SEC-04 |
| `SEC-05` | GUC قابل للتغيير وحدود RLS | Medium | `OPEN` | kernel platform (tenant isolation / DB roles) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §SEC-05 |
| `SEC-06` | حماية Audit partitions من TRUNCATE وسباق الإنشاء | Medium | `OPEN` | kernel platform (tenant isolation / DB roles) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §SEC-06 |
| `SEC-08` | بيانات AA/BB التجريبية وقيد Tenant Code | Medium | `OPEN` | kernel platform (tenant isolation / DB roles) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §SEC-08 |
| `TST-01` | فجوات الاختبارات الحرجة | Medium | `OPEN` | test suite | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §TST-01 |

## 3. Open — Low

| ID | Title | Severity | State | Component | Owning record |
|---|---|---|---|---|---|
| `API-07` | معاملات واستعلامات زائدة وclient ثابت | Low | `OPEN` | API application (`legacy/ts-kernel/apps/api`) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §API-07 |
| `API-08` | Public ID key rotation وdead code | Low | `OPEN` | API application (`legacy/ts-kernel/apps/api`) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §API-08 |
| `AUD-02` | الفرق بين seq وchain_pos | Low | `OPEN` | audit chain | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §AUD-02 |
| `AUD-03` | Audit Break-Glass | Low | `OPEN` | audit chain | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §AUD-03 |
| `KRN-04` | ULID وUUIDv7 | Low | `OPEN` | kernel core (context/pool/transactions) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §KRN-04 |
| `KRN-05` | Money precision | Low | `OPEN` | kernel core (context/pool/transactions) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §KRN-05 |
| `MIG-03` | Test DB helper يعيد تنفيذ Tenant transaction logic | Low | `OPEN` | migrations / DB tooling | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §MIG-03 |
| `MIG-04` | Non-Transactional migrations | Low | `OPEN` | migrations / DB tooling | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §MIG-04 |
| `MSG-10` | Schema validation وبيانات DLQ الحساسة | Low | `OPEN` | messaging (outbox/relay/consumer) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §MSG-10 |
| `REPO-01` | ملفات مكررة ومؤقتة وتوثيق متضارب | Low | `OPEN` | repository hygiene | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §REPO-01 |
| `SEC-07` | SECURITY DEFINER search_path وpublic privileges | Low | `OPEN` | kernel platform (tenant isolation / DB roles) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §SEC-07 |
| `SEC-09` | Allowlist/validation لـ schema في `outbox_unpublished_age` | Low | `OPEN` | kernel platform (tenant isolation / DB roles) | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` §SEC-09 |

## 4. Deferred (owner-approved)

| ID | Title | Approved by | Accepted risk | Reopen when | Owning record |
|---|---|---|---|---|---|
| — | No review issue is recorded as `DEFERRED` | — | — | — | The tracker records all 48 as `OPEN` |

A deferral requires an approving owner, date, accepted risk and reopen condition in the tracker row.
None has all four, so none is presented here as deferred.

## 5. Exit criteria and carried-forward gaps

**Phase 0 exit criteria are closed.** `G0-EXIT` was opened 2026-12-16 with the full `EC-01..EC-26`
evidence matrix in `others/engineering_records/phase-0/g0-exit-report.md`; EC-11 (DEC-13),
EC-22 (mobile), EC-23, EC-25 (DOC-05) and EC-26 are all recorded **Met** there. The rows formerly
listed as open here were settled by that report, and the records were accepted and moved to
`what_is_built/` on 2026-12-20 (owner decision `others/decisions/component-acceptance-2026-12-20.md`).
K-11 is closed as superseded (plan §3.2 → `CON-02`/`CON-04`); K-12 is closed (ADR-0001 approved
2026-12-18, Option A replay-all).

Carried-forward gaps recorded in `g0-exit-report.md` — not open blockers of Phase 0:

| ID | Item | Kind | Owning record |
|---|---|---|---|
| `CON-01 (Dart)` | Dart leg of SP-08 never verified; gate defined but unrun | M6/MOB with SDK | `others/engineering_records/spikes/SP-08.md` §4, `remediation/reports/m5-exit-audit.md` §5 |
| `SAD IG-01..IG-11` | SAD information gaps remain owner/architecture inputs | architecture input | `what_to_build/SAD/SAD_v3.2.md` §9.6 |
| `DEC-11` | Resolved in writing 2026-12-18 (24 h); carried in PF scope | closed decision | `others/decisions/pf-decisions-log.md` |

The 48 review issues in §§1–3 remain `OPEN` in the Master Tracker — they are separate from the
Phase 0 exit gate and are not closed by this acceptance.

## 6. Declared, not defects (deliberately not implemented)

Scope statements from the accepted plan. They must never be counted as open issues, and never silently
implemented as if the plan had asked for them.

| ID | Not implemented | Planned for | Source |
|---|---|---|---|
| `NI-01` | No domain logic in the 16 module crates | Phase 1+ | plan §4.5 |
| `NI-02` | No business endpoint, BFF or sync | Phase 1+ | plan §4.5 |
| `NI-03` | No business tables in the schema | Phase 1+ | plan §4.5 |
| `NI-09` | No load-test seed data | Phase 1+ | plan §4.5 |
| `NI-15` | Release / mobile-release / load-tests pipelines fail fast as NOT IMPLEMENTED | later phase | plan §4.5, `what_is_built/rising_up/phase-0-remediation/ci-03/reports/ci-03.md` |

The complete list is `NI-01..NI-15` in the remediation plan §4.5; the five above are the ones a reader
of the current tree is most likely to trip over. `VER-02` scope check is recorded in
`g0-exit-report.md` (NI-01..NI-14 absent by scope; NI-15 placeholders fail with the exact message).

## 7. By component

| Component / area | Open review issues | Record |
|---|---|---|
| Kernel platform — tenant isolation, DB roles, audit, messaging | `SEC-01..09`, `AUD-01..03`, `KRN-01..05`, `MSG-03` (subset) | `remediation/MASTER_REMEDIATION_TRACKER.md` |
| Messaging (outbox / relay / consumer) | `MSG-01..10` | same |
| API application | `API-01..09` | same |
| Migrations / DB tooling | `MIG-01..04` | same |
| Gates & CI | `CI-01..06` (review issues) | same |
| Repository hygiene | `REPO-01` | same |
| Test suite | `TST-01` | same |
| Phase 0 kernel plan | none (K-11 superseded, K-12 resolved) | `what_is_built/rising_up/phase-0-kernel/Issues.md` |
| Phase 0 remediation plan | none (EC matrix met at `G0-EXIT` 2026-12-16) | `what_is_built/rising_up/phase-0-remediation/properties.md` |

## 8. How to update this file

1. Change the owning record first (`MASTER_REMEDIATION_TRACKER.md` row, or the component `Issues.md`).
2. Then change the row here. Never the reverse.
3. Remove a row only when the owning record no longer lists the issue as unresolved.
4. A new issue goes through `how_to_build/workflows/issue-handling.md` — new unique id, tracker row
   first, then this index.

The technical specifications behind `ISSUE-001..028` are in `remediation/phase0/issues.md`; the dated
2026-12-04 reconciliation of those 28 against the code then is `remediation/legacy-issue-register.md`
— history, not live status.

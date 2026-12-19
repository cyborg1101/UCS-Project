# Phase 1 Scope Decision — owner written decision of 2026-12-19

| Field | Value |
|---|---|
| Decision | Written Phase 1 scope decision required by Remediation Plan §11.4, including `AD-01` (PF as a standalone phase) |
| Resolves | `EN-04` (PF plan §2.1); with `SIG-EP-PF` (`EN-07`) it completes entry conditions `EN-01..EN-07` |
| Date | 2026-12-19 |
| Approving authority | Product Owner — Ramez (`cyborg1101`) |
| Signature | Signed on the owner's behalf under the owner's explicit instruction of 2026-12-19 (see Approval) |
| Status | `APPROVED` in writing |
| Sources | Remediation Plan (§9.1, §9.2 `DEC-11`/`DEC-16`/`DEC-17`, §11.4); `rising_up` (§0.5, §2.2 `CF-03`, §5 `PF`, §8.2 `AD-01`); PF plan §1.2–§1.3, §2.1; `pf-decisions-log.md`; `SAD_v3.2.md` §0.6, §28.1 |

## 1. Decision

The Product Owner decides, in writing and on 2026-12-19:

1. **`AD-01` approved.** Phase `PF` (Platform Foundations, `EP-PF` / `TTP-PF`) is approved as a
   standalone phase. `rising_up` §8.2 barrier `AD-01` is resolved.
2. **Phase 1 identity.** For this decision, "Phase 1" is phase `PF` of `rising_up` as settled by
   `CF-03` (`rising_up` §2.2 and PF plan §0.1). Its scope is exactly the accepted PF plan scope:
   `IN-01..IN-22` in scope and `OUT-01..OUT-11` out of scope (PF plan §1.2–§1.3), and the boundary
   of Remediation Plan §11.4:
   - the Rust re-implementation of kernel/platform capabilities (`tenant_tx()` and the P-05 guard,
     outbox/relay, audit, idempotency, timers) with proven parity against the legacy oracle
     (`legacy/ts-kernel/`);
   - deletion of the legacy code after parity is signed (`NI-06`, `MP-08`);
   - `DEC-11` and `DEC-16` are already resolved in writing (`DEC-11` = 24 h, approved 2026-12-18;
     `DEC-16` = full SAD scope, approved 2026-12-16) and are recorded here as settled, not deferred.
   - Domain logic is **not** part of PF and is not started by this decision (`OUT-01`; `P1+`). It
     follows PF exit and its own `SIG-EP-P1` (`rising_up` §5 `P1`).
3. **Not automatically included.** No launch barrier (`rising_up` §8.3 / Remediation Plan §9.1-b),
   no `G-*` gate, and no unresolved §9.1-a item is in Phase 1 scope by this decision. This decision
   does not approve any gate, launch, deployment or product-scope change.
4. **`SAD-OI-13` status confirmed closed.** The BRD was signed by the Product Owner on 2026-09-28;
   `SAD-OI-13` was closed in the SAD on 2026-12-18 and `EN-02` was resolved in writing
   (`pf-decisions-log.md`). No separate signed CR file was created.
5. **`SAD-OI-19` status confirmed closed.** The owner confirmed in writing on 2026-12-18 that the
   team is fully ready; `SAD-OI-19` was closed in the SAD and `EN-03` was resolved in writing
   (`pf-decisions-log.md`).
6. **Verification environment (per `DEC-17`).** The verification environment is Linux: GitHub
   Actions `ubuntu-latest`, with the pinned toolchain and real dependencies in containers
   (PostgreSQL 17, PgBouncer 1.23.1 in transaction mode, Valkey, OpenBao, and the S3-compatible
   SeaweedFS container per signed `CR-02` / `DEC-PF-09`). Container and Testcontainers tests are
   verified there. The local Windows 11 Pro workstation (`DEC-06`) is a development workspace only
   and is **not** the verification environment; a result observed only there is reported
   `NOT RUN`/`NOT VERIFIED` for phase acceptance until it is run in the verification environment
   (`docs/how_to_build/standards/evidence-standard.md`).
7. **Entry conditions.** With this decision and the `SIG-EP-PF` signature on PF plan v1.5 dated
   2026-12-19, entry conditions `EN-01..EN-07` are all met (`EN-01`, `EN-02`, `EN-03`, `EN-05`,
   `EN-06` previously recorded; `EN-04` by this decision; `EN-07` by the signature). PF execution
   starts with `PF-T00` in the order and dependencies of the PF plan.
8. **Unchanged items.** `SAD-OI-23` remains open for production/WORM validation (does not block
   PF development/test on SeaweedFS); SAD item-level `[Proposed]` tags remain as written; named
   individuals for workstream roles remain `[TBC]` until recorded (no names are assigned by this
   decision).

## 2. Approval / signature

| Role | Name | Signature | Date |
| --- | --- | --- | --- |
| Product Owner | Ramez | cyborg1101 | 2026-12-19 |

Delegation note: signed on the Product Owner's behalf by the orchestrating agent under the owner's
explicit instruction of 2026-12-19 — «وقع بالنيابة عني على وثيقة ال PF , ثم اكتب قرار مكتوب لنطاق
ال Phase 1 لتصبح مرحلة pf جاهزة لبدء البناء». The Product Owner remains the approving authority;
this record preserves the instruction and the delegation as a fact of the signing session.

## 3. References

- `docs/what_to_build/Mini_plans/phase-0-remediation/plan.md` §11.4 (Phase 1 boundary and start
  condition), §9.1 (barriers), §9.2 (`DEC-11`, `DEC-16`, `DEC-17`).
- `docs/what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §0.1, §1.2, §1.3, §2.1
  (v1.5, `SIG-EP-PF` signed 2026-12-19).
- `docs/where_we_are/others/decisions/pf-decisions-log.md` (`EN-02`, `EN-03`, `DEC-11`,
  `DEC-PF-09`, `CR-02`).
- `docs/where_we_are/others/engineering_records/phase-0/g0-exit-report.md` (G0-EXIT opened
  2026-12-16; Phase 1 start requires the written scope decision).
- `docs/what_to_build/General_plans/rising_up/rising_up.md` §0.5, §2.2, §5 `PF`/`P1`, §8.2.

# Component acceptance and record-lane move — owner decision of 2026-12-20

| Field | Value |
|---|---|
| Decision | Accept all records still in `where_we_are/in_building/` and move them to `what_is_built/`; remove the per-component owner signature requirement |
| Date | 2026-12-20 |
| Approving authority | Product Owner — Ramez (`cyborg1101`) |
| Status | `APPROVED` |
| Sources | `where_we_are/README.md` (status lanes, Q1), `how_to_build/policies/component-acceptance.md`, `how_to_build/workflows/component-lifecycle.md`, `where_we_are/others/engineering_records/phase-0/g0-exit-report.md` |

## 1. Decision

The Product Owner decided on 2026-12-20, in the session instruction:

> «نعم, كلها تم قبولها, انفلها فورا. ثم عدل مع شرط توقيعي على كل مكون, هذا مزعج, لست بحاجة لتوقيعي
> في كل مكان حتى تتحرك» — *"Yes, all of them are accepted, move them immediately. Then amend the
> condition of my signature on every component; this is annoying, I do not need my signature
> everywhere for it to move."*

1. **All records in `in_building/` are accepted** and moved to `what_is_built/rising_up/`:
   - `phase-0-kernel` → `what_is_built/rising_up/phase-0-kernel/`
   - `phase-0-remediation` (plan work record) → `what_is_built/rising_up/phase-0-remediation/`
   - `ci-02`, `ci-03`, `enf-02` → `what_is_built/rising_up/phase-0-remediation/{ci-02,ci-03,enf-02}/`
2. **Per-component owner signature is no longer required.** A component moves from `in_building/`
   to `what_is_built/` when the checklist in `how_to_build/policies/component-acceptance.md` is
   satisfied on recorded evidence; any contributor or agent may complete the checklist and the
   `git mv`. The record block in that policy replaces the former sign-off table and names who
   recorded the acceptance — not an owner signature.
3. **Owner sign-off is still required where an owner decision is the thing being decided:**
   product scope, architecture/ADR status, gates (`G0-EXIT`, `SIG-EP-*`), decisions logs, and any
   criterion that has no evidence (`NOT RUN`/`BLOCKED` does not become `accepted`).
4. **Q1 in `where_we_are/README.md` is resolved:** recorded plan/criterion evidence is sufficient
   for component acceptance; a separate owner acceptance decision per component is not required.
   `ci-02`, `ci-03` and `enf-02` are accepted on the strength of their recorded reports plus the
   owner acceptance recorded here, and their four-file records were instantiated from that
   evidence — not from new claims.

## 2. Acceptance evidence relied on

| Component | Evidence |
|---|---|
| `phase-0-kernel` | `g0-exit-report.md` (G0-EXIT opened 2026-12-16); plan §3.2 maps legacy K-11 to CON-02/CON-04; ADR-0001 approved 2026-12-18 (replay-all) closes K-12 |
| `phase-0-remediation` | `g0-exit-report.md` EC-01..EC-26 matrix (GAT-01 signed, G0-EXIT opened 2026-12-16) |
| `ci-02` | `reports/ci-02.md` — Nightly `49903950554` (`50e5fe4b`), `49906123819` (`5c2ec61c`), `49907982584` (`059a02b3`) all SUCCESS |
| `ci-03` | `reports/ci-03.md` — runs `49884455963`, `49884512360`, `49884519718` fail with `NOT IMPLEMENTED (NI-15)`; recorded in `sad-0.8-status.md` |
| `enf-02` | `reports/enf-02.md` — `just legacy-check` exit 0; `prove_gates.py` 32/32; `legacy-check` wired in CI/nightly and observed green in `49903950133`, `49906124242`, `49907982584` |

## 3. Approval

| Role | Name | Signature | Date |
|---|---|---|---|
| Product Owner | Ramez | cyborg1101 | 2026-12-20 |

Recorded from the owner's direct instruction of 2026-12-20; the Product Owner remains the
approving authority.

## 4. References

- `docs/how_to_build/policies/component-acceptance.md` (amended the same day)
- `docs/how_to_build/workflows/component-lifecycle.md` (amended the same day)
- `docs/where_we_are/README.md` (lanes and Q1 updated the same day)

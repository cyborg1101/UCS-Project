# Evidence standard

> **Class:** Standard (reference) · **Obligation:** Mandatory (**MUST**).
> **Canonical owner:** `docs/how_to_build/standards/evidence-standard.md` — how evidence is recorded. The four
> evidence labels (`PASS`, `FAIL`, `BLOCKED`, `NOT RUN`) and the five capability states (Specified, Implemented,
> Tested, Verified, Released) are defined once in `docs/how_to_build/standards/terminology.md` and are not redefined
> here. Components' acceptance evidence gate: `docs/how_to_build/policies/component-acceptance.md`.

Every claim about state in this repository MUST carry one of the evidence labels from
`docs/how_to_build/standards/terminology.md`, and the label MUST be earned.

**Never infer `PASS`.** Not from a document, not from reading the code, not from another agent's
summary, not from the fact that a file exists. A structural or empty file is not evidence (the
remediation plan states this as MP-03).

## What a usable evidence line looks like

```text
cargo xtask check-legacy   → exit 0, 0 violations      (2026-12-08, 625da43)
npm run check              → PASS, 379 tests / 31 files (2026-11-18, working tree)
cargo xtask check-doc      → exit 0, 15 recorded exceptions (2026-12-09, 4af1473)
```

Every line MUST carry: **the command**, **the observed result**, **the date**, and **the commit or tree
state**. A line missing any of the four is a note, not evidence. Capability state claims
(Specified / Implemented / Tested / Verified / Released) MUST NOT be rounded up — see
`docs/how_to_build/standards/terminology.md`.

## Evidence that a gate is *enforcing*

A gate is only enforcement if it **fails on a planted violation for the expected reason**. The
ENF-01 rule: a failure for a different reason does not count, and a gate that has never been shown to
fail is unproven. `tools/dev/prove_gates.py` is where these proofs are executed.

## Where evidence is recorded

| Kind of evidence | Record |
|---|---|
| A component's acceptance | `docs/where_we_are/<lane>/<component>/execution_log.md` |
| A remediation task | `docs/where_we_are/others/engineering_records/phase-0/<task>.md` |
| An independent finding | `docs/where_we_are/others/audits/<scope>-audit-YYYY-MM-DD.md` |
| An issue's closure | `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` row |

The four component records are defined in `docs/how_to_build/policies/component-records.md`; issue states and closure
evidence are in `docs/how_to_build/workflows/issue-handling.md` and `docs/how_to_build/policies/issue-closure.md`.

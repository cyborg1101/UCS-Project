# Evidence standard

Every claim about state in this repository is one of four labels, and the label must be earned.

## The four labels

| Label | Means | Requires |
|---|---|---|
| `PASS` | The check ran and succeeded | The exact command, the observed output, the date, the commit |
| `FAIL` | The check ran and failed | The exact command, the observed output — including the failure |
| `BLOCKED` | The check could not run | The specific blocker (missing tool, missing credential, missing environment) |
| `NOT RUN` | Nobody ran it | Nothing else. Do not dress it up as a weaker form of `PASS` |

**Never infer `PASS`.** Not from a document, not from reading the code, not from another agent's
summary, not from the fact that a file exists. A structural or empty file is not evidence (the
remediation plan states this as MP-03).

## Five states of a capability, kept separate

Most status confusion comes from collapsing these into "done":

| State | Question | Evidence |
|---|---|---|
| **Specified** | Does an authoritative document require it? | BRD / SAD / plan section |
| **Implemented** | Does the code/schema/config exist? | A path you can open |
| **Tested** | Does a meaningful test exercise it? | A test file that fails if broken |
| **Verified** | Was the check run, here, and did it pass? | Command + observed output + date + commit |
| **Released** | Is it deployed? | Deployment/release evidence |

A component may be Implemented but never Verified. Say so; do not round up.

## What a usable evidence line looks like

```text
cargo xtask check-legacy   → exit 0, 0 violations      (2026-12-08, 625da43)
npm run check              → PASS, 379 tests / 31 files (2026-11-18, working tree)
cargo xtask check-doc      → exit 0, 15 recorded exceptions (2026-12-09, 4af1473)
```

Every line carries: **the command**, **the observed result**, **the date**, and **the commit or tree
state**. A line missing any of the four is a note, not evidence.

## Evidence that a gate is *enforcing*

A gate is only enforcement if it **fails on a planted violation for the expected reason**. The
ENF-01 rule: a failure for a different reason does not count, and a gate that has never been shown to
fail is unproven. `${repo}/tools/dev/prove_gates.py` is where these proofs are executed.

## Where evidence is recorded

| Kind of evidence | Record |
|---|---|
| A component's acceptance | `where_we_are/<lane>/<component>/execution_log.md` |
| A remediation task | `where_we_are/others/engineering_records/phase-0/<task>.md` |
| An independent finding | `where_we_are/others/audits/<scope>-audit-YYYY-MM-DD.md` |
| An issue's closure | `where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` row |

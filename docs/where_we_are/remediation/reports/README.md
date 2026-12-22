# `remediation/reports/` — cross-component remediation reports

This folder holds reports a **remediation step** produced that are not owned by one tracked component.
Anything that belongs to exactly one component lives in that component's own
`reports/` folder instead:

```text
where_we_are/what_is_built/rising_up/phase-0-remediation/<component>/reports/
where_we_are/in_building/<component>/reports/      # when a component is active; directory absent as of 2026-12-22 (no active component)
```

## Organisation rule

| Report scope | Where it goes |
|---|---|
| One component (`CI-01`, `DB-01`, `ENF-02`, …) | that component's `reports/` |
| Several components / a milestone exit (`M5`, `EC-xx` gate) | **here**, once |
| An independent review at a date | `../../others/audits/`, never here |

A multi-component report is stored **once**, in this folder. It is never copied into every component
folder it mentions: duplication would make a later correction land in one copy only.

## Contents

| File | Scope | Origin |
|---|---|---|
| `m5-exit-audit.md` | `CON-01..CON-04` — the M5 milestone exit audit | was `engineering_records/phase-0/m5-exit-audit.md` |

Each component it covers links back to it from that component's `properties.md` or `reports/README.md`,
so the pointer runs one way only.

## Adding a report

1. Confirm no single component owns it. If one does, it goes in that component's `reports/`.
2. Keep the original filename and its date; do not rename a report to fit a scheme.
3. Do not rewrite findings. A correction is a new dated report, not an edit to an existing one.
4. Do not treat a report here as issue status. Issue status lives only in
   `../MASTER_REMEDIATION_TRACKER.md`.

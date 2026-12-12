# `audits/` — dated independent reviews

| File | Date | What it is |
|---|---|---|
| `review-2026-11-18.md` | 2026-11-18 | Independent review of the project: findings and repair guidance. Carries a 2026-11-19 relocation note from the earlier reorg; its **findings are unedited**. |
| `مراجعة-SSD.txt` | undated (pre-restructuring) | A review of the (now-deleted) SSD document: 8.9/10, section-by-section. Retained as received; its provenance date is not established in the repository. |

## Rules

- An audit is **immutable**. Do not rewrite a finding because the state later changed. Add a dated
  reconciliation record or update the tracker row instead.
- Findings that need tracking get a **tracker row** in `../../remediation/MASTER_REMEDIATION_TRACKER.md`;
  the audit keeps its own text.
- A review's date belongs in its filename (`<scope>-audit-YYYY-MM-DD.md` or `review-YYYY-MM-DD.md`).
- New audits are created from `../../../how_to_build/templates/audit-report.md`.

## Note on `مراجعة-SSD.txt`

It reviews the SSD document that commit `0a89d0b` deleted as superseded (see root `README.md`). It is
therefore a review of a document that no longer exists — which is exactly why it is kept: it is the
only remaining trace of what the SSD said and how it was judged. Its `.txt` format and Arabic filename
are preserved; neither is a defect to "fix".

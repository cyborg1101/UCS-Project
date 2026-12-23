# ums-public-id — Issues

## Open

None that blocks acceptance of `PID-01..PID-05`.

## Follow-ups outside acceptance

- HTTP/route layer mapping of decode failures (`CrossTenant` -> 403 and `SECURITY.CROSS_TENANT_ACCESS`)
  belongs to the consuming module/composition layer, not to this crate. The crate exposes
  `PublicIdError::CrossTenant`, `http_status() == 403` and
  `audit_code() == "SECURITY.CROSS_TENANT_ACCESS"`.
- Dart side of K-06 (`SP-03`, `CRY-06`, `XC-PF-05`) is separate and `NOT RUN`.
- The public-identifier key is non-rotatable (`TD-07`, SAD §15.10); loading it from OpenBao at startup
  belongs to the composition root.
- Legacy `ISSUE-014` (`docs/where_we_are/remediation/legacy-issue-register.md`) is classified `جزئية`
  (partial, padding check not run), not "carried"; the plan's conditional closure for `PF-T05` is
  therefore not triggered. `PID-04` verifies the new crate; the legacy register and Master Tracker
  row (none exists) were left unchanged rather than rewriting history.
- Review limitation: the read-only security/code-review subagent requests for PF-T05 failed with a
  provider error (`The last message must have role=user`), so no independent review result was
  recorded; Orchestrator inspection + local/CI checks are recorded in `execution_log.md`. Re-run
  independent review when tooling is available.

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| — | — | — | — | — | — |

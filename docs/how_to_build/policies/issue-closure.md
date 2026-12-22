# Checklist — issue closure

> **Class:** Policy (explanation + gate) · **Obligation:** Mixed — **MUST** = mandatory, **SHOULD** = recommended.
> This checklist is a gate: every box **MUST** be true before a Master Tracker row moves to closed.
> **Canonical owner:** `docs/how_to_build/policies/issue-closure.md` (closure gate) together with
> `docs/how_to_build/workflows/issue-handling.md` (registration) — together the canonical issue registration/closure
> policy. Issue states and severity labels are in `docs/how_to_build/standards/terminology.md`; evidence recording is
> `docs/how_to_build/standards/evidence-standard.md`; identifiers are in
> `docs/how_to_build/standards/identifier-conventions.md`.

Operated by a human before a `docs/where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` row moves to closed.
Lifted from the tracker's own "closing-record checklist" and the remediation recording rules; it adds nothing new.

- [ ] **Actual cause** is established and recorded — not "fixed" by symptom.
- [ ] **The fix** is in code, SQL, configuration or process, and the affected files are named.
- [ ] **A check exercises the fix**: a test or executable gate fails without it.
- [ ] **The check was run** and the result observed; the exact command is recorded.
- [ ] **Commit hash** of the fix is recorded.
- [ ] **Date and verifier** are recorded.
- [ ] **Ordering is right**: `OPEN` until all of the above exists. No premature `FIXED`.
- [ ] If `DEFERRED`: approving owner, date, accepted risk and reopen condition are all present.
- [ ] Documentation and traceability that reference the issue are updated.
- [ ] The evidence was **not** manufactured by weakening a test, editing an audit, or editing an applied migration.

## Anti-patterns that fail this checklist

| Pattern | Why it fails |
|---|---|
| "Code clearly handles it" | Read, not run. Not evidence. |
| Green CI badge | Proves the pipeline ran, not that this issue is covered. |
| Test marked `skip` to go green | The test no longer exercises anything. |
| Historical audit rewritten to match the new state | Destroys the record of what was found. |
| `PARTIAL` status that hides remaining work | Record what is done **and** what remains in the row instead. |

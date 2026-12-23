# ums-crypto — Issues

## Open

None that blocks acceptance of `CRY-01..CRY-05` and `CRY-07`.

## Follow-ups outside acceptance

- `CRY-06` (Dart CBOR/COSE match) is coordinated with `SP-03` and `M-15`; `PF-T04` lists it as
  out of this task's red-first set.
- CBOR untrusted-input size: the structural pre-scan bounds nesting depth at 256 (matching
  `ciborium`), but there is no arbitrary maximum byte length for `cbor_deterministic_reencode`;
  callers/transport must bound the message size (observed as security review LOW-2, accepted as a
  follow-up, not invented as a product limit). Reopen if a transport-specific limit is defined.
- `hmac`/`hkdf` library-internal key copies are not zeroized by those crates; recorded under
  `R-PF-15` in `secret-handling.md` (AES round keys and GHASH subkey are zeroized via the
  `aes`/`aes-gcm` `zeroize` features).
- Review limitation recorded for transparency: PF-T04 had an independent security review
  (pre-hardening, no BLOCKER/HIGH; LOW-1/LOW-3/LOW-4 fixed, LOW-2 recorded above); the final
  code-review and re-review subagent requests in this round failed with a provider error
  (`The last message must have role=user`), so no independent re-review result exists for the
  hardening commit. Re-run independent review when the tooling is available.
- `contracts/sync/sync-item.cddl` "paper_id or session_id" constraint is not enforced by the
  crypto verifier; enforcement belongs to the Sync Gateway (`SYN-...` code unassigned).

## Closed

| ID | Title | Closed by | Evidence | Commit | Date |
|---|---|---|---|---|---|
| — | — | — | — | — | — |

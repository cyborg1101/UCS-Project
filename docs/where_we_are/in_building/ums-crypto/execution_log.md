# ums-crypto — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-23 | Component claimed for `PF-M2`; implementation starts | starting commit `b5938a37` | generate vectors, add deps, red-first `CRY-01..05`/`CRY-07` |

---

## 2026-12-23 — Claim and start `PF-T04` `ums-crypto`

- **Commit at start:** `b5938a37218afb7ca04509dc0e1952e21120b2e8` (branch `main`, tree clean except pre-existing untracked `docs/how_to_build.7z`)
- **Goal:** implement `ums-crypto` per plan §5.4 / `PF-T04`: generate `cbor-deterministic/` and `cose-sign1/` vectors from the independent reference, implement deterministic CBOR, `COSE_Sign1` ES256 verification, AES-256-GCM, HKDF, HMAC (constant-time verify), and zeroizing key types; reconcile `blocked_by: SP-03` (`CF-PF-13`).
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — work has just started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-crypto/*`.
- **Next action:** generate the independent vectors, pin dependencies, and commit the failing `CRY-01..05`/`CRY-07` tests.

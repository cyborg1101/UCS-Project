# ums-public-id — public identifier codec

| Field | Value |
|---|---|
| Component ID | `ums-public-id` |
| Name | `ums-public-id` — `{tenantCode}{base32(UUIDv7)}{hmac8}` codec and K-06 vectors in Rust |
| Parent General plan | `what_to_build/General_plans/rising_up/MVP_Implementation_Plan.md` |
| Parent Mini plan | `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.5, §9.4 `PF-T05` |
| Status lane | `in_building` |
| Status | `active` |
| Owner | WS-1 / Platform lead |

## Purpose

Implement the public identifier of SAD v3.2 §12.3 rule 3 (AC-039) — `{tenantCode}{base32(UUIDv7)}{hmac8}`
where `hmac8` is the first 8 bytes of `HMAC-SHA256(platform key, tenant_id ‖ id)` (`DEC-08`) — and
connect the cross-language vector runner (`cargo xtask vectors`) to the real Rust crates and types
for `public-id/`, `money/`, `time/`, `bigint/` (K-06, SAD §6.5).

## Scope and boundaries

- **In scope:** `PublicIdCodec` with `encode`/`decode`; base32 26-character canonical UUIDv7 segment;
  base32 13-character `hmac8` (owner-approved wire format, 2026-12-23); rejection of foreign-tenant
  identifiers as `CrossTenant`; constant-time MAC comparison via `ums_crypto::hmac_sha256_verify`;
  `PID-01..05`; `public-id/` MAC vectors and `NOTES.md`; switching the xtask vector runner to call
  `ums-public-id`, `ums-crypto`, `rust_decimal` and real time/bigint types; `secret-handling.md`
  inventory for the public-id key.
- **Out of scope:** HTTP mapping of a decode failure to 403 + `SECURITY.CROSS_TENANT_ACCESS` in a
  route layer (`ums-server` composition, later task); key provisioning/OpenBao loading (`PF-T03`
  `SecretSource`, composition root); Dart side (`SP-03`); JOSE/COPE primitives (`PF-T04`).

## Dependencies

| Depends on | Kind | Evidence |
|---|---|---|
| `PF-T03` | plan dependency (`T05 -> T03` to start) | `pf-t03-completion-2026-12-22.md`; `ums-config::Secret` |
| `PF-T04` | plan dependency (`T05 -> T04` to finish) | plan §9.4; `hmac_sha256_verify` in `ums-crypto` |
| SAD v3.2 §6.5, §12.3 rule 3, §15.10 TD-07 | requirement | `docs/what_to_build/SAD/SAD_v3.2.md` |
| `DEC-08` + owner wire-format approval 2026-12-23 | decision (`hmac8` base32 13 chars; input raw 16+16 bytes) | `phase0-decisions-log.md`; decision record |

## Expected behaviour

- `encode(tenant, id)` returns `{tenantCode:2}{base32(uuid):26}{base32(hmac8):13}` (41 characters).
- `decode(tenant, s)` returns the UUID when the identifier is canonical and its MAC matches the
  supplied tenant; an identifier minted for another tenant returns `CrossTenant` (the upper layer maps
  it to 403 and records `SECURITY.CROSS_TENANT_ACCESS`).
- Non-canonical encodings (lowercase, padding, wrong length, non-zero tail bits) are rejected;
  `ISSUE-014` is closed if `BAS-05` classified it as carried.
- MAC comparison is constant time and uses `ums_crypto::hmac_sha256_verify`.
- The xtask vector runner evaluates all K-06 families through the real crates/types; all implemented
  K-06 vectors match in Rust; TypeScript money/time status is recorded (`XC-PF-05`).

## Acceptance criteria

From the plan §5.5 and the `PF-T05` card (quoted):

| # | Criterion (plan wording) | Evidence that settles it |
|---|---|---|
| AC-1 | `PID-01` `public-id/` vectors match when evaluated by this crate (the xtask runner is switched to call it, `PF-T05`) | pending |
| AC-2 | `PID-02` `decode(encode(x)) == x` | pending |
| AC-3 | `PID-03` An identifier of another tenant returns `CrossTenant`; the upper layer maps it to 403 and emits `SECURITY.CROSS_TENANT_ACCESS` | pending |
| AC-4 | `PID-04` Non-canonical encodings (case, padding, length) are rejected; closes `ISSUE-014` if `BAS-05` classified it as "carried" | pending |
| AC-5 | `PID-05` MAC comparison is constant time (uses `hmac_sha256_verify`) | pending |
| AC-6 | `PF-T05` done-when: "all K-06 vectors match in Rust; TypeScript money/time matching (from Phase 0) still green; Dart per `SP-03` (`XC-PF-05`)." | pending |

## Canonical plan link

- Plan: `what_to_build/Mini_plans/phase-pf-platform-foundations/plan.md` §5.5, §9.4 `PF-T05`
- Records: `execution_log.md`, `Issues.md`, `edit_log.md`

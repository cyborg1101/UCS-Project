# Public identifier wire format — owner decision of 2026-12-23

| Field | Value |
|---|---|
| Decision | Fix the remaining `DEC-08` wire-format details of `{tenantCode}{base32(UUIDv7)}{hmac8}` |
| Date | 2026-12-23 |
| Approving authority | Product Owner — Ramez (`cyborg1101`) |
| Status | `APPROVED` |
| Sources | SAD v3.2 §12.3 rule 3 (AC-039), §15.10 (TD-07); `phase0-decisions-log.md` `DEC-08` (approved 2026-12-16); PF plan §5.5 `PF-T05`; `contracts/test-vectors/public-id/NOTES.md` |

## 1. Decision

`DEC-08` approved the MAC width as `hmac8` (the first 8 bytes of `HMAC-SHA256(platform key,
tenant_id ‖ id)`). The two remaining wire-format details were put to the Product Owner during
`PF-T05` and answered on 2026-12-23:

1. **`hmac8` textual encoding is RFC 4648 base32, 13 characters**, uppercase `A–Z2–7`, no padding;
   the single unused tail bit (65 bits fit in 13 base32 characters) must be zero. The full
   identifier is therefore `2 + 26 + 13 = 41` characters.
2. **The HMAC-SHA256 input is raw bytes: the 16 tenant UUID bytes followed by the 16 entity UUID
   bytes** (`tenant_id ‖ id`), with no separators and no version prefix.

These values are `APPROVED`, not working values. They resolve the three-way disagreement recorded
in `contracts/test-vectors/public-id/NOTES.md` (MAC width, MAC encoding, MAC input): the legacy
`public-id.ts` shape stays the recorded intentional difference `D-02` (`IG-09`).

## 2. Consequences

- `ums-public-id` (`PF-T05`) implements one canonical encoding: `PublicIdCodec::encode` and
  `decode` are the only production path.
- `contracts/test-vectors/public-id/` gains full-identifier and MAC cases generated from an
  independent reference (not from `ums-public-id`), with the base32-only cases retained as the
  canonicality checks.
- The stale `blocked_by: DEC-08` text in `contracts/errors/error-codes.json` and
  `contracts/README.md` is reconciled when `PF-T05` lands.
- The key is not rotatable (`TD-07`); rotation is out of this decision.

## 3. Approval

| Role | Name | Signature | Date |
|---|---|---|---|
| Product Owner | Ramez | cyborg1101 | 2026-12-23 |

Recorded from the owner's direct answers in the `PF-M2` session of 2026-12-23; the Product Owner
remains the approving authority.

## 4. References

- `docs/where_we_are/others/decisions/phase0-decisions-log.md` (`DEC-08`)
- `contracts/test-vectors/public-id/NOTES.md`
- `docs/what_to_build/SAD/SAD_v3.2.md` §12.3 rule 3

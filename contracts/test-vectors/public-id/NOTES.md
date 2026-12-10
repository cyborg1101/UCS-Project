# public-id: what is asserted, and what DEC-08 still holds

## The conflict, stated plainly

SAD v3.2 §12.3 rule 3 (AC-039) says the public identifier is

```
{tenantCode}{base32(UUIDv7)}{hmac8}
```

where `hmac8` is the **first 8 bytes** of `HMAC-SHA256(platform key, tenant_id ‖ id)`.

The legacy implementation in `legacy/ts-kernel/libs/shared/src/public-id.ts`
implements a different shape:

```
{tenantCode:2}{base32(uuidv7):26}{base64url(hmac-sha256[:16]):22}
```

— a **16-byte** MAC rendered as base64url, over the input
`v2:{tenantCode}:{uuid}`, not over `tenant_id ‖ id`. Its header comment explains
that version 1 used a 48-bit MAC and a 36-character id, and that version 2
replaced the id with base32 and widened the MAC to 128 bits.

So the two sources disagree on **three** things: MAC width (8 vs 16 bytes),
MAC encoding (base32/hex vs base64url), and the MAC input (`tenant_id ‖ id` vs
`v2:tenantCode:uuid`). `docs/what_to_build/Mini_plans/phase-0-remediation/plan.md`
records this as IG-09 and routes it to DEC-08, whose status is
`PENDING-CONFIRM`.

## What this family therefore asserts

Only the segment both readings share: the **base32 encoding of the 16 UUID
bytes**. SAD names `base32(UUIDv7)` and the legacy code agrees (RFC 4648
alphabet, uppercase, no padding, 26 characters for 16 bytes = 130 bits with 2
pad bits that must be zero).

Four positive cases fix the encoding, and four negative cases fix its
canonicality — which is the part that actually breaks interoperability:

| Case | Catches |
|---|---|
| `public-id-b32-max` | An encoder that emits `77…75` instead of `77…74`; the last character carries 2 pad bits. |
| `public-id-reject-noncanonical-tail` | A decoder that accepts a second spelling of the same bytes (ISSUE-014). Without this, two public ids can name one row. |
| `public-id-reject-lowercase` | A decoder that folds case, which makes the id case-insensitive and collides in a case-insensitive index. |
| `public-id-reject-short` | A decoder that pads or truncates instead of rejecting. |

## What it does not assert, and why that is correct

No case contains a MAC, a full public id, or a verification result. Writing one
would require choosing the MAC width, the encoding and the input string — that is
DEC-08, and the plan forbids resolving it without owner approval. A vector that
picked 8 bytes would silently make AC-039 "true" while leaving the legacy 16-byte
implementation broken, or vice versa; either way the suite would go green on an
unmade decision.

## What unblocks the MAC vectors

1. The owner confirms DEC-08 (which width, which encoding, which input).
2. `ums-public-id` (currently a Phase 0 marker crate, plan NI-05) gains the codec.
3. A `public-id-mac-*` family is added here with cases generated from that codec
   and cross-checked by hand against the SAD formula.

Until then, `cargo xtask vectors` reports this family as passing **for the part it
covers**, and the M5 report states that the MAC is unpinned and why. It is not
counted as AC-039 verification.

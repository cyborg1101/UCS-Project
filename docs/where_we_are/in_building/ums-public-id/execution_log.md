# ums-public-id — Execution log

**Newest summary at the top; chronology underneath.** Earlier entries are not rewritten.

## Status summary

| Date | Summary | Evidence | Next action |
|---|---|---|---|
| 2026-12-23 | Component claimed for `PF-M2`; implementation starts | starting commit `b5938a37` | add MAC vectors and red-first `PID-01..05` |

---

## 2026-12-23 — Claim and start `PF-T05` `ums-public-id`

- **Commit at start:** `b5938a37218afb7ca04509dc0e1952e21120b2e8` (branch `main`, tree clean except pre-existing untracked `docs/how_to_build.7z`)
- **Goal:** implement `ums-public-id` per plan §5.5 / `PF-T05`: `PublicIdCodec`, owner-approved wire format (`hmac8` = 13 base32 chars, input raw 16+16 bytes), `PID-01..05`, MAC vectors generated from an independent reference, and switch `cargo xtask vectors` to real crates and types for K-06.
- **Commands run:** none yet.
- **Outcome:** `NOT RUN` — work has just started.
- **Not proven by this round:** every acceptance criterion.
- **Files touched:** `docs/where_we_are/in_building/ums-public-id/*`.
- **Next action:** add the public-id MAC vectors, pin dependencies, and commit the failing `PID-01..05` tests.

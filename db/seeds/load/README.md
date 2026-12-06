# `db/seeds/load/` — NOT IMPLEMENTED

Declared, not built. This directory exists so that §12.9's two-directory seed layout is
structurally present, not so that it can be filled silently later.

**Reason (NI-09):** the load-test suite LT-01..LT-10 and the gates `G-POOL`, `G-EVT`,
`G-SEC`, `G-OFF`, `G-DR`, `G-BLE` and `G-MOB` are outside Phase 0. Building a
measurement dataset before the gates that measure with it exist would produce data no
test consumes — an empty skeleton counted as evidence, which MP-03 forbids.

**Unblocked by:** Phase 1+, together with LT-01.

**Do not** put a `.gitkeep` here and call the directory "done"; the plan's REP-03
criterion is explicit that no directory exists with only a `.gitkeep` and no owning task.
This README is the owning-task declaration.

# tools/codegen/

Code generation helpers for the UCS contracts.

**Owner task:** CON-01 (client generation, SP-08) and CON-04 (contract codegen).
**Status:** implemented (M5) for the server-side Rust/OpenAPI path; the client path is
recorded as a spike in `docs/where_we_are/others/engineering_records/spikes/SP-08.md`.

## What lives here

The **generator itself is `cargo xtask gen`** (`server/xtask/src/contracts.rs`). It is
Rust, offline, and part of the workspace, so the gate and the generator cannot drift
apart. This directory holds the *client* generation entry point, which is a different
tool because it produces TypeScript/Dart, not Rust.

`gen-client.sh` drives the SP-08-selected generator against the checked-in OpenAPI 3.1
snapshots in `contracts/openapi/`. It is a spike: see `docs/where_we_are/others/engineering_records/spikes/SP-08.md`
for the measured result and for why Dart is **NOT VERIFIED**.

## Server-side generation (the checked-in artefacts)

```bash
cd server && cargo xtask gen --write --root /home/user/webapp   # rewrite snapshots
cd server && cargo xtask gen --root /home/user/webapp            # verify only, exit 51
```

Outputs:

- `contracts/generated/rust/{envelope,error_codes,kernel_job_due,mod}.rs`
- `contracts/openapi/{api,bff,sync}-v1.json`

Never hand-edit those. Edit the source schema under `contracts/events/` or
`contracts/errors/` and regenerate; a hand-edited snapshot fails `xtask gen`.

## Non-snake_case wire names

A payload property whose JSON name is not `snake_case` (e.g. `jobId`) is emitted with an
explicit `#[serde(rename = "<wire name>")]` rather than being renamed silently. The wire
name therefore stays visible and greppable in the generated file.

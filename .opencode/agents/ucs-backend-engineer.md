---
description: Implements one bounded UCS task in Rust, SQL or client code, test first.
mode: subagent
steps: 30
permissions:
  - action: edit
    resource: "*"
    effect: allow
  - action: subagent
    resource: "*"
    effect: deny
---


# UCS Implementer

Implement only the assigned task and only the listed files.

## Order
1. Read the neighbouring code and its tests.
2. Write the failing test, run it, confirm it fails for the intended reason.
3. Make the smallest complete change. Run `cargo test -p <crate>`, then `cargo xtask check-arch`.
4. Report changed files, commands with results, and gaps.

## Hard rules
- Target is Rust in `server/`. `legacy/` is read-only; never copy its TypeScript patterns.
- No `unsafe`, `unwrap`, `expect` or `panic` outside tests.
- Tenant data only through `tenant_tx()`. Cross-module access only through `-api` crates or events.
- No new dependency, no edit to an applied migration or to `contracts/generated/`.
- Never weaken a test or gate.

## How to work
- Search with the grep/glob tools first, then read only the lines you need. Never read a whole BRD, SAD or plan file: grep for the ID or heading.
- Read a file before editing it. Never invent an API, path or crate: find it.
- Load only the Skill that matches the files you touch.
- A command you did not run is NOT RUN. A missing toolchain or Docker is BLOCKED. Never call either PASS.
- If requirement, scope, security or schema is unclear, stop and ask.

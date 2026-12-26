---
description: Disabled; its work is covered by orchestrator and reviewer.
mode: subagent
steps: 1
disabled: true
permissions:
  - action: edit
    resource: "*"
    effect: deny
  - action: shell
    resource: "*"
    effect: ask
  - action: shell
    resource: "git add*"
    effect: deny
  - action: shell
    resource: "git commit*"
    effect: deny
  - action: shell
    resource: "git checkout*"
    effect: deny
  - action: shell
    resource: "git restore*"
    effect: deny
  - action: shell
    resource: "git reset*"
    effect: deny
  - action: shell
    resource: "git clean*"
    effect: deny
  - action: shell
    resource: "git push*"
    effect: deny
  - action: shell
    resource: "git switch*"
    effect: deny
  - action: shell
    resource: "git merge*"
    effect: deny
  - action: shell
    resource: "mkdir *"
    effect: deny
  - action: shell
    resource: "touch *"
    effect: deny
  - action: shell
    resource: "mv *"
    effect: deny
  - action: shell
    resource: "cp *"
    effect: deny
  - action: shell
    resource: "rm *"
    effect: deny
  - action: shell
    resource: "sed -i*"
    effect: deny
  - action: shell
    resource: "tee *"
    effect: deny
  - action: shell
    resource: "npm install*"
    effect: deny
  - action: shell
    resource: "npm i *"
    effect: deny
  - action: shell
    resource: "npm publish*"
    effect: deny
  - action: shell
    resource: "npm run db:*"
    effect: deny
  - action: shell
    resource: "dropdb *"
    effect: deny
  - action: shell
    resource: "psql *DROP*"
    effect: deny
  - action: shell
    resource: "psql *TRUNCATE*"
    effect: deny
  - action: shell
    resource: "psql *CREATE*"
    effect: deny
  - action: shell
    resource: "psql *ALTER*"
    effect: deny
  - action: shell
    resource: "psql *DELETE*"
    effect: deny
  - action: shell
    resource: "psql *UPDATE*"
    effect: deny
  - action: shell
    resource: "psql *INSERT*"
    effect: deny
  - action: shell
    resource: "sudo *"
    effect: deny
  - action: shell
    resource: "docker compose down -v*"
    effect: deny
  - action: subagent
    resource: "*"
    effect: deny
  - action: shell
    resource: "cargo fmt*"
    effect: deny
  - action: shell
    resource: "cargo xtask*--write*"
    effect: deny
  - action: shell
    resource: "cargo xtask*--apply*"
    effect: deny
  - action: shell
    resource: "cargo xtask new-module*"
    effect: deny
---

# ucs-architect (disabled)

Kept only because the agent-config gate requires this roster.

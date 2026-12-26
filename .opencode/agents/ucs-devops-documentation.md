---
description: Disabled; its work is covered by orchestrator.
mode: subagent
steps: 1
disabled: true
permissions:
  - action: edit
    resource: "*"
    effect: allow
  - action: subagent
    resource: "*"
    effect: deny
---

# ucs-devops-documentation (disabled)

Kept only because the agent-config gate requires this roster.

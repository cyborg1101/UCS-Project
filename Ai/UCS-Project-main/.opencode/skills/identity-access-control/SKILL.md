---
name: identity-access-control
description: Reviews authentication, authorization and permission scope in UCS.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# Identity and Access Control
Separate authentication (who is the actor) from authorization (what may they do). Trace roles and fine-grained permission scope from accepted BRD/SAD and actual implementation. Enforce authorization server-side for every resource/action; UI hiding is not a control. Validate tenant and public identifiers before reaching business handlers. Account/device lifecycle and token rotation must follow approved design. Do not invent token algorithms, claims or provider flows; verify the accepted SAD and current code. Test denial cases and privilege escalation.

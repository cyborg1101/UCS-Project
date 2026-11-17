---
name: ucs-project-context
description: UCS project source-of-truth, scope, status and terminology. Load before any non-trivial UCS task.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# UCS Project Context
- Start with `AGENTS.md`.
- Consult the project-level source-of-truth instructions and authoritative documents; this skill does not define product scope.
- `SAD Document/HLD/SAD_v3.md` is explicitly old/non-authoritative. Never use it to choose the target stack.
- Use the BRD for business requirements and the designated scope document for product-scope decisions.
- Treat secondary or older documents as non-authoritative where project instructions identify a newer approved source.
- Distinguish document intent from implementation reality. Inspect source, migrations, tests and package scripts.
- When sources disagree, produce a conflict note with exact paths/sections and ask for an owner decision if behavior/scope changes.
- Never infer that a requirement is implemented merely because it is documented.

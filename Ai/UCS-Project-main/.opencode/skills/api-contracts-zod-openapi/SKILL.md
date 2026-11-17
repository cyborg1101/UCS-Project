---
name: api-contracts-zod-openapi
description: Maintains API DTO validation and generated client contract consistency.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# API Contracts
Inspect current API and contract-generation implementation and approved architecture decisions before changing it. Treat API schemas as versioned public interfaces. Validate inputs at boundaries with existing project patterns. Avoid leaking internal DB models. Preserve stable error codes and pagination semantics. Do not assume a generator, client language, or contract workflow from this skill; verify the current approved decision and implementation. Breaking changes require compatibility analysis, versioning/ADR as appropriate and contract tests.

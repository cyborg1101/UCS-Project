---
name: files-lite-boundaries
description: Applies secure file-storage boundaries and follows the project's approved file-storage design.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# Files-lite Boundary
Read the authoritative requirements and architecture decisions to determine which file-storage capabilities are approved for the specific task. Do not infer product scope, storage provider, supported document categories or deferred capabilities from this skill. Apply tenant isolation, authorization, content-type/size validation, opaque object keys, short-lived access links and metadata ownership where required. Do not expose public bucket URLs. Flag missing security decisions rather than inventing them.

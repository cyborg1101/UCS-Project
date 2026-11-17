---
name: state-machines-domain
description: Models domain state transitions and lifecycle invariants.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# State Machines
Before implementation, derive states, allowed transitions, actors/permissions, preconditions, side effects, emitted events and terminal states from the approved requirements for the specific feature. Reject illegal transitions explicitly. Keep transition logic in the owning module; kernel must not own domain states. Make transitions transactional with audit/outbox where required. Use table-driven tests for allowed and forbidden transitions, retries and concurrency. Do not implement a state or workflow merely because it appears in a proposal or older document; verify its approval and scope.

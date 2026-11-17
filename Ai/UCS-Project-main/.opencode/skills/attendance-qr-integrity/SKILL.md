---
name: attendance-qr-integrity
description: Implements attendance session, QR and barcode workflows safely.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# Attendance and QR
First establish the approved attendance requirements and scope from the authoritative BRD and scope documents; do not assume who displays or scans a code, which code format is used, or which attendance modes are included. Verify acceptance criteria for token content, validity, session binding, duplicate prevention, exceptions and audit. Do not invent cryptographic formats, expiry rules or offline behavior. Apply server-side session, tenant and student-eligibility validation; test replay, idempotency, authorization and audit behavior as required by the approved specification. Do not implement proposed or deferred mechanisms unless explicitly approved.

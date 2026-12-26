---
name: domain-rules
description: Business features: academic structure, attendance/QR, payments, notifications, files, access control. Use before any domain behaviour.
---


# Domain work
1. Grep the BRD for the feature; list FR/BR/AC IDs. Confirm the phase in the general plan.
2. Name the owning module; other data only through its `-api` crate or events.
3. Do not invent fields, states, expiry times, formats, channels, providers or offline behaviour. Ask.
4. Authorize server-side per action and resource; test the denials.
5. Files: opaque keys, short-lived links, size/type validation. Attendance: server-side session and eligibility checks, replay test. Payments: approved confirmation flow only, no destructive edits.

# System Architecture Document (SAD)

Integrated University Management System (UMS)

Version 3.2, Approved


---

# Section 0: Document Control

## 0.1 Document Data

| Item | Value |
| --- | --- |
| Document type | System Architecture Document (SAD) |
| Version | 3.2 |
| Status | Approved |
| Supersedes | Version 3.1 |
| Approved file name | SAD_v3.2.md, stored in docs/what_to_build/SAD/ |
| Naming rule | SAD_v{major}.{minor}.md; the version number in the file name must match the version number in the body (automated check in 30.6) |
| Approving authority | Product Owner |
| Geographic scope | Republic of the Sudan |
| Language | English |
| Audience | Backend, web, and mobile engineers, the operator (ST-10), the security reviewer, and the Product Owner |

## 0.2 Version History

| Version | Previous name | Description |
| --- | --- | --- |
| 1.1 | SAD v3 | First integrated architecture, on Java and Spring Modulith |
| 2.0 | SAD.V2 | Move to NestJS and Rust under decision D-01. Its items V-01 to V-41: items V-01 to V-32 are merged, V-33 is corrupted, and the texts of V-34 to V-41 are missing (Appendix C) |
| 2.2 | — | Document cleanup, unified status table, and sizing corrections (W-01 to W-32) |
| 3.0 | SAD_V2-5R (withdrawn name) | Rust for the entire backend, React with TypeScript for web, and Flutter with Dart for mobile (D-02) |
| 3.1 | — | Security design corrections, restoration of what 3.0 removed from 2.2, and addition of missing sections (X-01 to X-42) |
| 3.2 | — | This version: full reorganization, the final repository layout, contract, migration, and CI/CD rules, closure of conflicts that remained in 3.1, and updates to technical facts that changed (0.7) |

The document is self-contained. Everything stated in previous versions about NestJS, Node.js, or Kotlin as an application framework, or about internal gRPC, is cancelled by decision D-02.

## 0.3 References and Their Official Status

| Code | Reference | Official status | Effect |
| --- | --- | --- | --- |
| ANX | The signed architectural annex | Signed by the Product Owner on 28/9/2026 | Binding, and takes precedence |
| D-02 | Technology decision: Rust for the backend, React with TypeScript for web, Flutter with Dart for mobile, and Kotlin or Java for native capabilities only | Binding. Approved with this document: Product Owner signature, 2026-12-12 (see Approval) | Supersedes D-01 |
| BRD | Business Requirements Document, version 1.0 | Approved; signed by the Product Owner on 2026-09-28 (SAD-OI-13 closed 2026-12-18) | Binding. Every item in it marked "assumption requiring ratification" remains so here |
| REF-A to REF-D | The four functional documents | Annexes to the BRD | Detailed reference |
| EXT | External references (Appendix F) | For information | Reviewed at every release |

## 0.4 Precedence Rule

In case of conflict, precedence applies in this order:

1. The signed annex (ANX).
2. Ratified Product Owner decisions (D-02, and ratified BRD decisions).
3. Other BRD items.
4. This document.

Any item that affects the annex or an item tagged [Approved] takes effect only through a signed change request (28.3). No change request is pending in this version; CR-02 was signed on 2026-12-19.

## 0.5 Status Tags

| Tag | Meaning |
| --- | --- |
| [Approved] | Derived from the annex or from a ratified decision, and not reopened except by a change request |
| [Proposed] | A decision of this document, which becomes [Approved] when it is signed |
| [CR] | Affects the annex or an [Approved] item, and takes effect only with the signature of the change request itself |
| [Gate] | An operating condition attached to an [Approved] or [Proposed] decision. It does not change the decision's status, but prevents its actual operation before the gate passes (22.2) |
| [Open] | An unresolved issue (28.1) |
| [Closed] | An issue resolved and recorded as closed; the identifier stays in the register for traceability |
| [To be completed] | Required information not available to the author of the document, and which must not be invented |

Combination rule: "[Approved], [Gate] G-x" means the principle is approved and its operation is conditional on the gate. Unmeasured numeric values never carry the [Approved] tag.

## 0.6 Unified Decision Status Table

The "Blocks" column has three values:

- Start of implementation: construction of the affected part must not begin before resolution.
- Launch: building is allowed, but actual operation is not.
- No: can be deferred.

An automated check in CI (30.6) verifies that every SAD-OI, every ADR, every gate, and every spike (SP) mentioned in sections 22, 26, and 28 exists in this table, and that every identifier is defined in exactly one place.

| # | Decision or issue | Status | Blocks | Blocked part | Resolver or evidence |
| --- | --- | --- | --- | --- | --- |
| 1 | Modular Monolith with sixteen modules | [Approved] | — | — | Annex |
| 2 | PostgreSQL, PgBouncer, and Nginx | [Approved] | — | — | Annex |
| 3 | Outbox on PostgreSQL, and no Broker in the first release | [Approved] | — | — | Annex §11 |
| 4 | Rust for the backend (D-02) | [Approved] | — | — | D-02 |
| 5 | React with TypeScript for web (D-02) | [Approved] | — | — | D-02 |
| 6 | Flutter with Dart, and native code for capabilities only (D-02) | [Approved] | — | — | D-02 |
| 7 | A single backend binary with run roles (ADR-20), and withdrawal of CR-01 | [Proposed] | — | — | Signature of the document |
| 8 | In-process communication between modules (ADR-28) | [Proposed] | — | — | Signature of the document |
| 9 | Signing of the BRD (SAD-OI-13) | [Closed] | — | — | BRD signed by the Product Owner on 2026-09-28; closed 2026-12-18 (owner written confirmation, `pf-decisions-log.md`) |
| 10 | The single event writer (ADR-05) | [Approved], [Gate] G-EVT | Launch | Actual operation | G-EVT |
| 11 | Audit and Messaging as platform components | [Approved] | — | — | Product Owner |
| 12a | Valkey, OpenBao, Patroni, and pgBackRest | [Approved] | — | — | Product Owner |
| 12b | Object storage through an S3 interface only in code (ADR-32) | [Proposed] | — | — | Signature of the document |
| 12c | Withdrawal of MinIO and KES from the approved item (CR-02) and selection of the storage alternative (SAD-OI-23) | [CR] Signed 2026-12-19; [Open] SAD-OI-23 | Launch | Storage product and WORM alternative | CR-02 signed 2026-12-19: MinIO and KES withdrawn; SeaweedFS chosen for PF development/test and as primary SAD-OI-23 candidate, with Ceph RGW as production WORM fallback and Garage not chosen. SAD-OI-23 remains open for production/WORM validation |
| 13 | Frameworks and libraries (3.4) | [Proposed] | — | — | Signature of the document |
| 14 | The sizing principle and method of calculation (13.4) | [Approved] | — | — | Annex |
| 14a | The numeric values in 13.4 | [Proposed], [Gate] G-POOL | Launch | Settings only | LT-01 to LT-06 and LT-09 on the actual server (SAD-OI-05) |
| 15 | Eligibility with three gates (ADR-22, SAD-OI-14) | [Proposed] | Start of implementation | Eligibility logic | Product Owner and the university |
| 16 | Exam with disconnection (ADR-10, SAD-OI-09, SAD-OI-15) | [Proposed], [Gate] G-OFF | Launch | Offline exam | Product Owner and the university, then G-OFF |
| 17 | Recovery plan (ADR-16) | [Proposed], [Gate] G-DR | Launch | Actual operation | Exercise 21.4 |
| 18 | Authentication, sessions, and failure guarantees (ADR-17) | [Proposed], [Gate] G-SEC | Launch | Actual operation | G-SEC |
| 19 | Attendance via Bluetooth | [Proposed], [Gate] G-BLE | Launch | BLE only, with QR fallback ready | LT-07 |
| 20 | Web architecture (ADR-30) | [Proposed] | — | — | Signature of the document |
| 21 | Flutter architecture and the native capabilities boundary (ADR-29) | [Proposed], [Gate] G-MOB | Start of implementation: features that depend on SP-03, SP-04, and SP-05. Launch: the whole app until G-MOB | Exam mode, BLE, key provisioning, and encrypted storage | SP-03, SP-04, and SP-05, then G-MOB on categories A, B, and C |
| 22 | Device key provisioning (ADR-31) | [Proposed], [Gate] G-MOB and G-SEC | Start of implementation until SP-04 passes, then Launch | Offline exam and Bluetooth | SP-04, then M-11 and S-10 |
| 23 | Real-time authentication with tickets (ADR-33) | [Proposed], [Gate] G-SEC | Launch | Live proctor gateway | S-06 |
| 24 | Institutional devices and lending (ADR-34) | [Proposed] | Launch | Institutional devices | Product Owner, SP-06, and M-14 |
| 25 | Hosting (SAD-OI-04) | [Open] | Launch | Availability | Product Owner |
| 26 | The actual measurement server (SAD-OI-05) | [Open] | Launch | Values of 13.4 | Product Owner |
| 27 | AI provider and its acceptance limits (SAD-OI-06, SAD-OI-21) | [Open] | Launch | AIGrading only | Product Owner |
| 28 | Minimum Android version and category C policy (SAD-OI-08) | [Open] | Start of implementation | Mobile app | Team and Product Owner |
| 29 | Grievance deadline and authority (SAD-OI-16) | [Open] | Launch | SAGA-04 | Product Owner |
| 30 | Team readiness (SAD-OI-19) | [Closed] | — | — | Owner written confirmation 2026-12-18: team fully ready (`pf-decisions-log.md`) |
| 31 | Match threshold in difficulty distribution (SAD-OI-22) | [Open] | Launch | Pack generation | Product Owner |
| 32 | App distribution channel and developer verification (SAD-OI-24) | [Open] | Launch | Mobile app | Product Owner |
| 33 | Interpretation of FR-EXM-042 (SAD-OI-25) | [Open] | Launch | Special-case path | Product Owner |
| 34 | The single-server pilot profile (ADR-25, DR-01, SAD-OI-18) | [Proposed] | Launch | Availability and recovery | Product Owner, then G-DR |
| 35 | Repository layout and dependency rules (ADR-36) | [Proposed] | — | — | Signature of the document |
| 36 | Contracts and code generation (ADR-37) | [Proposed] | — | — | Signature of the document |
| 37 | Migration strategy (ADR-38) | [Proposed] | — | — | Signature of the document |
| 38 | CI platform, deployment runners, and image registry (SAD-OI-26) | [Open] | Launch | Production deployment pipeline | Product Owner |
| 39 | Inventory of the actual implementation status of the repository (0.8) | [To be completed] | No | — | Team |
| 40 | Non-blocking issues: SAD-OI-07, SAD-OI-10, SAD-OI-11, SAD-OI-17, and SAD-OI-20 | [Open] | No | — | 28.1 |

## 0.7 Change Log of Version 3.2

| # | Change | Reason | Section |
| --- | --- | --- | --- |
| Y-01 | Reordering the document according to arc42, with a table mapping old numbers to new (Appendix E) | Logical sequence and sections with a single responsibility | Entire document |
| Y-02 | The final repository tree, dependency rules, naming, and the method of adding a module or feature | In 3.1, 6.6 was a brief table | 10 |
| Y-03 | The internal structure of the crates, the composition root, dependency injection, and error handling | Undocumented | 7.2 to 7.5 |
| Y-04 | Replacing SQLCipher with SQLite3MultipleCiphers on mobile. The Drift documentation states that SQLCipher has no longer been supported with a direct setup since version 2.32, and recommends SQLite3MultipleCiphers via build hooks in the sqlite3 package (Source) | The library was [Proposed], and the official recommendation changed | 9.2, 3.4, SP-05 |
| Y-05 | Updating developer identity verification: the app rollout begins globally in January 2027 with seven distributors including Google Play, and expands gradually to cover all installation sources on certified devices (Source) | Sudan will come into scope, and 3.1 said it did not block | 9.7, AR-16, SAD-OI-24 |
| Y-06 | Completing the payment state machine, which was truncated at FINAL_CONFIRMED | Incomplete text | 12.8 |
| Y-07 | Adding an app_platform row to the sizing table. Its value is derived from the two totals of 3.1 (69 and 101), and is to be confirmed | The role is defined in 12.2 and absent from 13.4 | 13.4 |
| Y-08 | Encrypting the exam key before placing it in Valkey | Enabling RDB (X-07) would have written K_release to disk in clear text | 14.2 |
| Y-09 | Clarifying the scope of the in-memory revocation list (access tokens), and verifying the refresh token in the database at every refresh | Confusion between a 24-hour retention period and refresh tokens valid for 30 days | 15.1, 12.5 |
| Y-10 | Deriving the DPoP Nonce key from a secret loaded at startup via HKDF, without needing OpenBao for the daily rotation | The rotation every 24 hours implicitly depended on OpenBao being available | 15.1, 15.10 |
| Y-11 | Determining the owner of signing_key_ref (Identity) | Confusion of "tenancy or identity" | 6.1, 15.1 |
| Y-12 | Numbered spikes (SP-01 to SP-08) replacing the scattered "to be resolved in a Spike", and separating the "start of implementation" block from G-MOB | A gate that tests a built app cannot block the start of building it | 0.6, 22.4 |
| Y-13 | Determining the reference of T_end in the grace period (T_end_personal) | Confusion after introducing Jitter | 16.2 |
| Y-14 | Migration strategy (ADR-38) | Expand/Contract was mentioned without a mechanism | 12.9 |
| Y-15 | Contracts and code generation (ADR-37) | The source of truth for each contract was not defined | 11.6 |
| Y-16 | Expanding CI/CD: affected-based builds, conditions for each stage, and the supply chain | Stages were mentioned without conditions | 23 |
| Y-17 | Deployment diagram, internal component diagram, and sequence diagrams for authentication, key provisioning, and tickets | Incomplete visual coverage | 7.2, 15, 19 |
| Y-18 | Reserving the number ADR-35 and not using it | Version 3.1 reserved it in case ADR-31 was renumbered | 26 |
| Y-19 | Adding ClamAV, external channels, and monitoring to the container diagram | Published components absent from the diagram | 5.1 |
| Y-20 | Separating the verified implementation status from the design (0.8) | The requirement that a component not be assumed to exist merely because it appears in the document | 0.8 |

The change log of version 3.1 (X-01 to X-42) is summarized in Appendix B.

## 0.8 Implementation Status and Verification Scope

| Item | Status |
| --- | --- |
| What the document describes | A target design. A component's appearance here does not mean it is implemented |
| Inspection of the current repository | [To be completed] The author of this version could not inspect the repository contents. The table below is filled in before signing |
| Filling rule | Filled in for each component: nonexistent, initial skeleton, partially implemented, or implemented and tested, with a link to the path in the repository |

| Component | Actual status | Path |
| --- | --- | --- |
| Rust workspace and the sixteen modules | [To be completed] | server/ |
| Platform crates | [To be completed] | server/crates/platform/ |
| The two web apps | [To be completed] | web/apps/ |
| Flutter app and ums_native | [To be completed] | mobile/ |
| Migrations | [To be completed] | db/migrations/ |
| Contracts and vectors | [To be completed] | contracts/ |
| Deployment | [To be completed] | deploy/ |
| CI | [To be completed] | .github/workflows/ |

As long as the repository does not match Section 10, it is moved toward it gradually by a separate decision, and restructuring is not imposed all at once.


---

# Section 1: Purpose and Scope

## 1.1 Purpose

This document describes the architecture of a SaaS system serving multiple universities, with data isolation for each university (tenant), and hosting exclusively inside Sudan. The system serves the Owner, the Main Admin, the Sub Admin, the lecturer, the student, and serves the proctor through temporary access.

## 1.2 Interfaces

| Interface | Users | Technology |
| --- | --- | --- |
| Admin app (admin) | The Owner and admins | Web with React and TypeScript |
| Proctor portal (proctor) | The proctor | Responsive web with the same technology |
| Mobile app | The lecturer and student | Android with Flutter and Dart, and Kotlin inside ums_native only |
| Backend | — | Rust |

## 1.3 What the Document Covers and What It Does Not

The document covers: modules and their boundaries, data ownership, communication, database connection management, events, security, clients, offline work, repository organization, deployment, recovery, testing, CI/CD, monitoring, privacy, and operations.

It does not cover: visual interface design, detailed table schemas except what is needed for correctness and security, and the project plan and its scheduling.

## 1.4 Functional Scope

All BRD functions are within scope and in the first release, including: FR-AUTH, FR-OWN, FR-ADM, FR-FAC, FR-ATT, FR-EXM, FR-CHT, FR-PRC, FR-PAY, FR-CHA, FR-FIL, FR-LEC, FR-DSH, FR-NOT, and FR-SET (Section 29).

Out-of-scope matches Section 3.2 of the BRD: no integration with payment gateways, no iOS, no video, and no camera proctoring. Choosing Flutter does not bring iOS into scope, and SC-OUT-09 and NFR-PLT-006 remain as they are.


---

# Section 2: Architectural Drivers and Quality Attributes

## 2.1 Governing Quality Attributes

| Code | Attribute | Measurable target | Source |
| --- | --- | --- | --- |
| QA-01 | Peak performance | 2,000 concurrent examinees, p95 under 2s, and zero loss in answers | NFR-PERF-003/004, AC-051 |
| QA-02 | Availability | 99.9% within exam windows, and 99.5% monthly | NFR-AVL-001/002 |
| QA-03 | Resilience | The failure of a single component does not stop a running exam or lose committed data | NFR-AVL-006, CN-04, CN-05 |
| QA-04 | Security and isolation | No cross-tenant access, and non-modifiable audit | NFR-SEC-001 to 012, AC-039, AC-054 |
| QA-05 | Separability | Separating any module without changing data ownership or contracts | Annex §9 and §11 |
| QA-06 | Data integrity | Zero loss and zero duplication in delivery, money, and events under a single failure, with PostgreSQL as the sole source of truth. This differs from the disaster RPO (21.2) | AC-007, BR-044 |

## 2.2 Quality Scenarios

| # | Attribute | Source | Stimulus | Environment | Response | Measure |
| --- | --- | --- | --- | --- | --- | --- |
| QS-01 | QA-01 | 2,000 students | Request for the unlock key at T0 | Peak | Key delivery | p95 under 2s with Jitter from 0 to 10 seconds (LT-01) |
| QS-02 | QA-03 | Failure | Valkey stops | Exam in progress | Sync continues without cache | p95 does not exceed 3s, and S-01 and S-08 pass (LT-05) |
| QS-03 | QA-03 | Failure | The Primary stops | Exam in progress | Automatic promotion of the synchronous replica | Zero loss in confirmed transactions, and write stoppage under 60s (LT-06) |
| QS-04 | QA-04 | Authenticated attacker | Requests an identifier from another tenant | Normal operation | Rejection | 403 and a SECURITY.CROSS_TENANT_ACCESS event at 100% of points (S-02) |
| QS-05 | QA-06 | The network | Resending a delivery 5 times | Intermittent disconnection | Processed once | DUPLICATE, and zero duplication (M-06, LT-03) |
| QS-06 | QA-03 | Failure | OpenBao stops | Exam window | Token issuance continues | Zero forced user logouts within 4 hours (S-07) |
| QS-07 | QA-05 | The developer | Separating a module | Evolution | Replacing the adapter only | Zero change in the calling code (10.8) |


---

# Section 3: Constraints, Principles, and Solution Strategy

## 3.1 Constraints

| Constraint | Architectural effect | Section |
| --- | --- | --- |
| CN-01: Hosting inside Sudan | Self-hosting, open-source components, and no managed cloud services | 19, 3.4 |
| CN-02 and CN-03: Anti-cheating limits | Heuristic monitoring, human judgment, and declaring the limits to the student (FR-PRC-020) | 9.4 |
| CN-04 and CN-05: Unstable connectivity and electricity | Offline-First, pre-delivered packs, and batched sync | 16 |
| CN-06: Dependence on Google | Cached JWKS, and an emergency path (SAD-OI-07) | 15.1 |
| CN-07: No integration with payment gateways | Two-stage human review | 18.5 |
| CN-08: BLE does not measure distance | A rotating code, two scanning assistants, and lecturer arbitration | 16.3 |
| CN-09: Device binding | SAGA-03, and institutional devices | 15.1, 9.5 |
| CN-10: AI correction of Arabic is unstable | Mandatory human review | 18.4 |
| CN-11: Exam peak | Sizing for the peak | 13, 20 |
| CN-12: Android only | Flutter for Android alone | 9 |
| D-02: Technologies | Rust, React with TypeScript, and Flutter with Dart | 7, 8, 9 |
| Annex §9: A single Deployable | A single binary in a single image | 7.1 |
| Annex §12: Kubernetes or Compose | Architectural boundaries are independent of the deployment tool | 19.2 |
| Google Play policies | targetSdk 36 or later for new apps and updates from 31/8/2026, and developer verification | 9.7 |

## 3.2 Principles

| Code | Principle | Enforcement mechanism |
| --- | --- | --- |
| P-01 | Module boundaries are enforced automatically | An interface crate and an implementation crate for each module, cargo xtask check-arch in CI, and Lint rules in web and mobile (10.5) |
| P-02 | Each module has a Schema and a role, and no cross-module GRANT | Automated GRANT test (12.2) |
| P-03 | PostgreSQL is the sole source of truth, and Valkey is for acceleration only, including for security: revocation and critical limits | Explicit prohibition (14.1), and test S-08 |
| P-04 | Writing is in the owning module only | RLS and permissions |
| P-05 | No call to another module or an external service during an open transaction | Transaction guard (11.3) |
| P-06 | The two-hop rule | Contract review (11.4) |
| P-07 | Every write is Idempotent with a key that is persisted inside the transaction | The mandatory template (10.9) |
| P-08 | Isolation in the database (RLS) | FORCE RLS, and AC-039 |
| P-09 | Offline-First for attendance and exams | 16 |
| P-10 | The punitive decision is issued by a human | SAGA-04, and 6.3 |
| P-11 | Sovereignty, and everything that crosses the border is documented | 15.6 |
| P-12 | A single backend binary and a single release unit | 7.1 |
| P-13 | Identical behavior across Rust, TypeScript, and Dart | Shared vectors (6.5, 11.6) |
| P-14 | Native code for platform capabilities only | 9.3 |
| P-15 | No dependence on a specific product where a standard interface exists (S3, OIDC, OpenTelemetry) | ADR-32, and dependency review (Appendix D) |

## 3.3 Solution Strategy

| Driver | Deciding decision | ADR |
| --- | --- | --- |
| QA-01, CN-11 | Pre-delivered packs, batched sync, a Pool per module, and Jitter at opening | ADR-10, ADR-20 |
| QA-03, CN-04 | Offline-First, the closing code, synchronous Patroni, and in-memory signing keys | ADR-10, ADR-16, ADR-17 |
| QA-04 | RLS with FORCE, the signed public identifier, DPoP, and WS tickets | ADR-17, ADR-33 |
| QA-05 | Public interfaces as traits, events with a fixed Envelope, and automated dependency rules | ADR-28, ADR-05, ADR-36 |
| QA-06 | Outbox and Inbox, Idempotency, and the single writer | ADR-05 |
| CN-01, P-15 | Replaceable open-source components, and an S3 interface | ADR-32 |
| CN-02, CN-03 | The native capabilities boundary, and human judgment | ADR-29, ADR-34 |
| P-13 | Generated contracts and shared test vectors | ADR-21, ADR-37 |

## 3.4 Technology Stack [D-02 Approved; libraries Proposed]

| Layer | Technologies |
| --- | --- |
| Backend | Rust (stable, with the version pinned in rust-toolchain.toml), Tokio, axum, sqlx, serde, thiserror, ciborium (CBOR), coset (COSE), utoipa (OpenAPI), tracing with OpenTelemetry, rust_decimal, and aws-sdk-s3 or object_store (S3 interface) |
| Web | React, TypeScript (strict), Vite, React Router, TanStack Query, Zustand, i18next, Vitest, Playwright, axe, and pnpm workspaces |
| Mobile | Flutter, Dart, Riverpod, Drift with SQLite3MultipleCiphers (Y-04), Dio, Pigeon, WorkManager, and Dart pub workspaces |
| Native | Kotlin inside ums_native only |
| Data | PostgreSQL 16 or later, PgBouncer 1.23 or later, Patroni, etcd, and pgBackRest |
| Infrastructure | Nginx, Valkey, S3 storage (SeaweedFS for PF development/test and as primary SAD-OI-23 candidate; production and WORM product in SAD-OI-23), OpenBao, ClamAV, Typst, libvips, and 7zz |
| Deployment | Docker (OCI), Helm or Compose, cosign, and SBOM in CycloneDX format |
| Monitoring | Prometheus, Alertmanager, Grafana, Loki, Tempo, and a client crash tool (SP-07) |
| Testing | cargo-nextest, Testcontainers, proptest, k6, Playwright, and Flutter integration_test |
| Code generation | utoipa (OpenAPI from Rust), a TypeScript client generator and a Dart client generator from OpenAPI, and a Rust types generator from JSON Schema for events. The generator names are resolved in SP-08 |
| Cancelled by D-02 | Node.js, NestJS, Kysely, napi-rs, gRPC over UDS, and Kotlin with Jetpack Compose |
| Withdrawn by CR-02 (signed 2026-12-19) | MinIO and KES |

Licenses and component health are in Appendix D.


---

# Section 4: Context (C4 – Level 1)

```mermaid
flowchart LR
    subgraph Users["Users"]
      Owner["Owner - Web"]
      Admin["Main or Sub Admin - Web"]
      Lect["Lecturer - Android Flutter"]
      Stud["Student - Android Flutter"]
      Proc["Proctor - temporary web portal"]
      Inst["Institutional loan device - no Google account"]
    end
    UMS["UMS - hosted in Sudan"]
    Google["Google Identity - ID Token"]
    FCM["FCM - opaque wake-up"]
    AI["AI grading provider - scrubbed - SAD-OI-06"]
    SMTP["Local SMTP - SPF DKIM DMARC"]
    PI["Play Integrity - SAD-OI-10"]
    Dist["App distribution - Google Play or MDM - SAD-OI-24"]
    Bank["Payment gateways - NO integration"]
    Owner -->|"HTTPS"| UMS
    Admin -->|"HTTPS"| UMS
    Lect -->|"HTTPS"| UMS
    Stud -->|"HTTPS"| UMS
    Proc -->|"HTTPS"| UMS
    Inst -->|"HTTPS + loan code - ADR-34"| UMS
    Owner -.->|"Google sign-in"| Google
    Admin -.->|"Google sign-in"| Google
    Lect -.->|"Google sign-in"| Google
    Stud -.->|"Google sign-in"| Google
    UMS -->|"verify ID token - cached JWKS"| Google
    UMS -->|"device token + opaque wake-up"| FCM
    UMS -->|"scrubbed answer + opaque id"| AI
    UMS -->|"email"| SMTP
    UMS -.->|"device attestation if approved"| PI
    Dist -.->|"app binary"| Lect
    Dist -.->|"app binary"| Stud
    Stud -.->|"transfer outside system"| Bank
```

No external connection carries data that identifies the student, except authentication, which takes place directly between the user's device and Google. The proctor and the institutional device do not pass through Google. Details are in 15.6.


---

# Section 5: Containers (C4 – Level 2) and Request Path

## 5.1 Container Diagram

```mermaid
flowchart TB
    subgraph Clients["Clients"]
      W["Admin and Owner Web - React TS - DPoP"]
      P["Proctor Portal - React TS - cookie session"]
      M["Android App - Flutter + ums_native Kotlin - DPoP"]
    end
    N["Nginx active-standby VIP - TLS, routing, body limits, unauth rate-limit, WS upgrade"]
    WEB["ums-web x2 - static React bundles"]
    subgraph API["ums-server role=api x3"]
      K["Kernel - /api/v1 /bff/v1 /sync/v1, AuthN, DPoP nonce, rate-limit, WS ticket issuer, saga starter"]
      MODS["16 module crates behind in-process facades"]
      K -->|"in-process trait call"| MODS
    end
    subgraph BG["Same binary - background roles"]
      JOBS["role=jobs x2 - consumers, sagas, exam packages, heavy CPU, outbound adapters"]
      SCHED["role=scheduler x2 - timers, audit chaining"]
      RELAY["role=relay x2 - single event writer"]
      WS["role=realtime x2 - no DB, verifies WS tickets"]
    end
    R[("Valkey + 3 Sentinel - RDB on")]
    PGB["PgBouncer active-standby VIP"]
    PG[("PostgreSQL Primary + Sync Replica - Patroni + etcd")]
    PGRO[("Async Reporting Replica - read-only")]
    S3[("S3-compatible object storage - SAD-OI-23")]
    KMS[("OpenBao - Transit - 3x Raft")]
    AV["ClamAV x2"]
    OBS["Prometheus, Loki, Tempo, Grafana, Alertmanager"]
    EXT["FCM, SMTP, AI provider"]
    W --> N
    P --> N
    M --> N
    N -->|"/ and /proctor"| WEB
    N -->|"/api /bff /sync"| K
    N -->|"/ws with ticket"| WS
    N -->|"files presigned"| S3
    API --> PGB
    JOBS --> PGB
    SCHED --> PGB
    RELAY --> PGB
    PGB -->|"alias ums RW"| PG
    PGB -->|"alias ums_ro RO"| PGRO
    PG -.->|"async WAL streaming"| PGRO
    API --> R
    JOBS --> R
    RELAY --> R
    WS --> R
    API --> S3
    JOBS -->|"incl. exam-pkg"| S3
    JOBS --> AV
    JOBS --> EXT
    API -->|"startup: unwrap keys"| KMS
    JOBS --> KMS
    WS -->|"startup: ticket verify key"| KMS
    API -.->|"metrics, logs, traces"| OBS
    BG -.->|"metrics, logs, traces"| OBS
```

External calls (FCM, SMTP, and AI) leave from the jobs role only, and from outside any transaction (P-05).

## 5.2 Request Path

| Step | Layer | What happens | What does not happen |
| --- | --- | --- | --- |
| 1 | Client | HTTPS/JSON, an access token with DPoP and Nonce, a Correlation-ID, and an Idempotency-Key for every write | The mobile app does not call /api/v1 |
| 2 | Nginx | TLS, routing, body limits (1MB for /api and /sync, 256KB for /bff, and 25MB for upload), a per-IP limit on unauthenticated paths with an allowlist for NAT addresses (11.2), and WS upgrade | No IP limits on authenticated paths |
| 3 | The Kernel | Verifying the token and DPoP, checking revocation from memory, identifying the tenant, decoding the public identifier, the rate limit, the concurrency quota (7.1), then calling the module's public interface | No reading of any module's Schema |
| 4 | The module | Resource authorization, domain logic, and Idempotency inside the transaction | No writing to another module's data |
| 5 | Valkey | Cache-aside, Pub/Sub, and rate limits | Not a source of truth |
| 6 | The module Pool then PgBouncer | Borrowing a connection, then set_config(..., true) | No new connection per request |
| 7 | PostgreSQL | The work, the Outbox, the Idempotency key, and the audit, in a single transaction with RLS | — |
| 8 | The Relay | The single writer to messaging.event_log | — |
| 9 | Consumers | The offset and the Inbox in the consumer's Schema | — |


---

# Section 6: Modules, Their Boundaries, and Data Ownership

## 6.1 The Sixteen Modules [Approved – names]

All modules are written in Rust. Each module has an interface crate ums-{module}-api and an implementation crate ums-{module} (10.6).

| # | Module | Schema | Responsibility | Owned data (examples) |
| --- | --- | --- | --- | --- |
| 1 | Identity | identity | Accounts, Google verification, token issuance, roles, Sub Admin permissions, devices and their keys, loans, sessions, revocation, the proctor, the directory, and token signing keys | user, account_directory, device, device_key_ref, device_loan, refresh_token, token_revocation, dpop_jti_used, signing_key_ref, proctor_access, permission_matrix, consent_record |
| 2 | Tenancy | tenancy | Universities, subscription, counters, settings, flags, and NAT addresses | tenant, subscription, billing_counter, ai_usage_counter, tenant_settings, feature_flag, tenant_key_ref |
| 3 | Academic | academic | Programs, courses, and the grading scale | program, course, grading_scale |
| 4 | Cohorts | cohort | Cohorts, students, documents, the semester, assignment, and import | cohort, student_profile, student_document_meta, semester_instance, lecturer_assignment, import_job |
| 5 | Facilities | facilities | Facilities, bookings, and the schedule | facility, booking, schedule_event |
| 6 | Attendance | attendance | BLE, QR, and barcode, lists, and violations | attendance_session, attendance_record, violation_log |
| 7 | QuestionBank | qbank | The six types, tags, and model answers | question, model_answer, ai_rubric |
| 8 | ExamSessions | exam | Weightings, sessions, packs, papers, delivery, deprivation, exceptions, the addendum, results, eligibility, and hall codes | weighting, exam, bank_snapshot, exam_package, exam_key, hall_code, exam_paper, answer, submission, close_anchor, deprivation_request, eligibility_projection, eligibility_exception, result, deadline_task |
| 9 | AIGrading | aigrading | Jobs, suggestions, the adapter, and scrubbing | grading_job, grading_suggestion, provider_call_log |
| 10 | Integrity | integrity | Events, scores, warnings, review, verdict, and grievance | integrity_event, session_score, review_case, verdict, appeal |
| 11 | Payment | payment | Gateways, notifications, confirmation, transactions, balances, and suspicion | gateway, transaction, ledger_balance, suspicion_flag, receipt_fingerprint |
| 12 | Conversations | conversation | Chats, support, channels, and announcements | thread, message, channel, announcement |
| 13 | Files | files | Metadata, quarantine, scanning, links, and archive | file_object, archive_package, archive_key_ref |
| 14 | Notifications | notification | The map, templates, channels, and the center | notification, template, user_preference, delivery_attempt |
| 15 | Reporting | reporting | Read copies, the dashboard, export, and owner indicators | dashboard_projection, finance_stats, exam_stats, platform_metrics |
| 16 | Kernel | kernel | Routing, the BFF, the Sync, verification, the Saga, contracts, leases, timers, and WS ticket issuance | saga_instance, saga_step, contract_registry, leader_lease, job_schedule |

## 6.2 Platform Components [Approved – placement]

| Component | Placement |
| --- | --- |
| Audit | Schema audit. Writing through audit.append(), chaining through audit.chain_pending(), and reading from the asynchronous replica |
| Messaging | Schema messaging. Appending through messaging.relay_batch() from the Relay leader, reading through messaging.read_subscribed(), and the lease in messaging.writer_lease |
| Sync Gateway | An edge with the path /sync/v1 within the Kernel's boundaries, separable (Annex §16) |
| Realtime Gateway | A run role without a database on top of Valkey Pub/Sub, accepting a connection only with a signed ticket (ADR-33) |
| Settings | Each module owns its settings, and a unified screen aggregates them. Numeric values are configurable per university without deployment (NFR-SCL-002) |
| Platform crates | Tenant context in the transaction, module Pools, the Outbox and Inbox, Idempotency, audit, cache, the public identifier, monitoring, and storage abstraction (10.6) |

## 6.3 Decisive Ownership Decisions

Ownership of student data is distributed:

- The account, the device, and its keys: Identity.
- The profile, status, and documents: Cohorts.
- The binary file: Files.

Other ownership decisions:

- Weightings are in ExamSessions, and are linked to the assignment owned by Cohorts.
- The cheating event is linked to the paper, and is owned by Integrity.
- Final failure is recorded in ExamSessions after integrity.verdict_final.
- Exam packs are a technical ownership of ExamSessions in a private Bucket named exam-pkg, with no record in files.file_object.
- The question bank snapshot is copied to exam.bank_snapshot when it is confirmed.

### 6.3.1 Eligibility to Enter the Exam [Proposed – ADR-22, SAD-OI-14]

| Gate | Source | Nature | What is shown to the student |
| --- | --- | --- | --- |
| financial_ok | payment.balance_changed | Deprivation (BR-031) | "Barred: incomplete fees" |
| attendance_ok | attendance.ratio_updated | Deprivation (BR-031) | "Barred: attendance ratio" |
| documents_verified | cohort.document_verified and identity.account_status_changed | An access restriction, not a deprivation (FR-AUTH-015, AC-003) | "Missing document: …" |

| Case | Behavior |
| --- | --- |
| The local copy says "eligible" | Accepted without an additional hop |
| The local copy says "not eligible" | One confirmation read from the source module's public interface (hop 2) before rejection |
| The confirmation proves the negative | Rejection with a specific reason, and a "Request lifting of deprivation" button (FR-EXM-034/035). And no conditional sitting at all |
| Confirmation fails for technical reasons only | An eligibility_exception is created and a critical notification is sent to the authorized admin. If no decision is issued before T0 and conditional_sitting is enabled, the student sits with the status ELIGIBILITY_PENDING |
| The admin's later decision | Approval lifts the status, and rejection voids the paper by a decision documented in Audit |

The proctor sees the status and does not decide (BR-032). Conditional sitting applies only when the deprivation status is technically unknown. Eligibility is rechecked at three moments: when the pack is downloaded, when its link is renewed, and when the unlock key or the hall code is requested.

### 6.3.2 Enforcing ELIGIBILITY_PENDING in the Database

1. exam_paper carries the column eligibility_state with the values CLEAR, PENDING, and REJECTED. The value changes only through exam.resolve_eligibility(), which writes an Audit entry in the same transaction.
2. exam.publish_grades() and exam.publish_semester_results() refuse to execute as long as a PENDING paper is within their scope, and return a list of these papers (FR-ADM-034). And a CHECK constraint on exam.result prevents publishing a result for a paper that is not CLEAR.
3. A pending paper may be graded, but its score does not enter the total.
4. The status is shown in the "Needs your action" panel and in the proctor portal, with a daily reminder, and an alert to the operator for every exception open for more than 72 hours.

This is verified by an integration test that attempts publishing through all paths: general publishing, custom publishing, summing semester results, export, and archive.

## 6.4 Data Ownership Matrix

| Entity | Owner | Readers | Read pattern |
| --- | --- | --- | --- |
| User / Device | Identity | Kernel, Cohorts, Notifications, ExamSessions | Public interface + user_display |
| Tenant | Tenancy | Kernel, Reporting | Public interface + tenancy.tenant_status_changed |
| Course | Academic | Cohorts, Facilities, ExamSessions, QBank, Reporting | course_ref |
| Student Profile | Cohorts | ExamSessions, Attendance, Payment, Reporting, Tenancy | student_ref without sensitive data |
| Lecturer Assignment | Cohorts | ExamSessions, QBank, Facilities, Conversations | Projection |
| Schedule / Booking | Facilities | Attendance, ExamSessions, Notifications | Public interface + Projection |
| Attendance | Attendance | ExamSessions, Reporting | attendance.ratio_updated |
| Question | QBank | ExamSessions (snapshot), and AIGrading (inside the command) | Public interface |
| Exam / Paper / Result | ExamSessions | Reporting, Files, Notifications | Events |
| Integrity Event / Verdict | Integrity | ExamSessions, Reporting, Realtime | Events + Pub/Sub |
| Grading Suggestion | AIGrading | ExamSessions | aigrading.suggestion_ready |
| Transaction / Balance | Payment | ExamSessions, Cohorts, Reporting | Events |
| File Object | Files | Everyone | Signed links |
| Audit Entry | Audit | The Main Admin only | Read and export interface |

## 6.5 Cross-Language Data Correctness Rules [Proposed – ADR-21]

| Data | Rust | TypeScript | Dart |
| --- | --- | --- | --- |
| Money numeric(14,2) | rust_decimal, sent as a string | A string then decimal.js, and Number is prohibited by a Lint rule | A string then Decimal, and double is prohibited |
| bigint | i64, sent as a string | BigInt or a string | A 64-bit int, parsed from a string |
| UUID | UUIDv7 | A string | UUIDv7 |
| Timestamps | timestamptz UTC in ISO-8601 format with microsecond precision | A string, and conversion for display only | DateTime UTC |
| Audit hashing | Inside PostgreSQL only | — | — |
| Sync items | Verifying COSE_Sign1 (ES256) over deterministic CBOR (RFC 8949 §4.2) | — | COSE_Sign1 with the K_dpop key and deterministic encoding (SP-03) |
| Public identifier | The ums-public-id crate | Opaque | Opaque |

The format of the signed sync item: the payload is deterministic CBOR containing op_id, op_type, op_version, tenant_id, paper_id or session_id, client_monotonic_ms, boot_count, and prev_hash. The protected header contains alg = ES256 and kid = jkt.

Verification: the vectors in contracts/test-vectors/ run in CI on Rust and Dart, and on TypeScript for the money and timestamp rules. Any difference in the result fails the build (11.6).


---

# Section 7: Backend Architecture

## 7.1 The Unified Runtime and the Release Unit [D-02 Approved; details Proposed – ADR-20]

| Concept | Definition | Count |
| --- | --- | --- |
| Modular Monolith | 16 modules with boundaries enforced in a single Cargo workspace, and a database with a Schema and a role for each module | 1 |
| Release Unit | The ums-server image, the ums-web image, the migrations, and the deployment manifest, under a single version number | 1 per release |
| Container Image | ums-server: the binary with Typst, libvips, and 7zz. And ums-web: the static bundles on an unprivileged web server | Two images |
| Runtime Process | An instance of ums-server whose role is determined by the variable UMS_ROLE: api, jobs, scheduler, relay, and realtime, in addition to a one-time migrate task | 5 permanent roles |
| Deployment Unit | A single Helm chart or Compose project | 1 |

The Android app is outside the release unit, and has an independent version number and a compatibility contract (9.7).

| Item | Decision |
| --- | --- |
| Release | A single repository and a single number for ums-server, ums-web, and the migrations |
| Roles | The code is identical, and the role determines only three things: the paths, the consumers and tasks, and the Pools (13.4) |
| Communication between modules | An in-process function call through a trait (11.3) |
| Concurrency quota [Proposed, G-POOL] | Each api instance has a limit of 512 in-flight requests. Of these, 256 are reserved exclusively for the "exam" group (/sync/v1, /bff/v1/exam/*, the unlock key, and delivery), and the remaining paths share 256. When full, a 503 is returned with Retry-After. The values are tuned with LT-01, LT-02, and LT-06 |
| Fault isolation | A Pool per module, the concurrency quota, and catching panics per request to return 500 and record it as a metric, which requires panic = "unwind" in the release build profile (checked in CI). In addition to memory and CPU limits for each container, and a readiness check that includes the Pools and the loaded signing keys. Out-of-memory cannot be caught, and is handled by running multiple instances |
| Heavy work | In the jobs role only, through spawn_blocking, a dedicated thread Pool, or external processes |
| Relation to Annex §9 | A single binary and a single image fulfill "a single Deployable", and CR-01 is withdrawn (28.3) |

A future scaling option, not enabled: deploying a second api group with the same image for the exam's /sync/v1 traffic, with a recalculation of 13.4.

## 7.2 The Internal Structure of the Module [Proposed – ADR-36]

Each module is a pair of crates. The interface crate is the module's public contract, and the implementation crate carries everything else and its types are pub(crate).

```mermaid
flowchart LR
    subgraph API["ums-exam-api - public"]
      T["trait ExamFacade"]
      D["DTOs - no tx, no pool"]
      EV["event payload types - generated from contracts"]
    end
    subgraph IMPL["ums-exam - pub(crate)"]
      H["http - axum handlers and routes"]
      APP["application - commands and queries"]
      DOM["domain - pure rules, no IO"]
      INF["infra - sqlx repositories, outbox writes"]
      CON["consumers - event handlers"]
      JOB["jobs - background tasks"]
      FAC["facade - impl ExamFacade"]
    end
    H --> APP
    CON --> APP
    JOB --> APP
    FAC --> APP
    APP --> DOM
    APP --> INF
    FAC -.->|"implements"| T
    APP -->|"calls other modules via"| OTHER["ums-identity-api, ums-payment-api, ..."]
```

| Layer inside the implementation crate | Responsibility | Allowed to use | Prohibited from using |
| --- | --- | --- | --- |
| domain/ | Pure domain rules, types, and state machines | Nothing outside std and the pure platform crates (ums-problem) | sqlx, axum, and Tokio IO |
| application/ | Commands and queries, and opening the transaction through tenant_tx() | domain, infra, and the traits of other modules outside the transaction | Calling another module or an external service inside the transaction (P-05) |
| infra/ | sqlx repositories, Outbox writing, and audit | The platform crates | Business logic |
| http/ | axum handlers, conversion to DTOs, and utoipa documentation | application | Business logic, and reading tables directly |
| consumers/ | Event consumers using the Inbox template | application | — |
| jobs/ | Background tasks for each tenant | application | Long transactions (more than one second) |
| facade.rs | Implementation of the interface trait | application | Passing a transaction or a connection |
| module.rs | The registration function called by the composition root (7.3) | Everything above | — |

## 7.3 The Composition Root and Dependency Injection [Proposed – ADR-36]

- The only composition root is server/bin/ums-server, and it is the only place that depends on the implementation crates.
- No dependency injection framework is used. Constructor injection with Arc is used: the root builds each module in order, and passes each module only the interfaces of the modules it needs.
- Each module exposes a single registration function that returns a ModuleRegistration struct containing: the public interface, the HTTP routes (Router), the consumers, the tasks, and the name of the module's Pool.
- The root composes by role: api takes the routes, jobs takes the consumers and tasks, scheduler takes the timers, relay does not load the modules, and realtime loads neither the modules nor the database.
- The Kernel places the Middleware (authentication, DPoP, tenant, rate limit, and quota) above the module routes. The Kernel crate does not depend on the implementation crates, and the root is the one that merges the Router.
- Circular dependencies between modules are prohibited at the level of the interface crates. If two modules need each other in both directions, this is resolved with an event instead of a synchronous call.

## 7.4 The Kernel

### 7.4.1 Components

| Component | Function | Boundaries |
| --- | --- | --- |
| API Router | /api/v1/{module} for the web and the portal | No business rules |
| Mobile BFF | Aggregated endpoints such as GET /bff/v1/student/home, with parallel calls and one hop per module | No module calls another module through it |
| Sync Gateway | Verifies the token, DPoP, and COSE for each item with the key cnf.jkt, handles clock skew with server_time_offset, splits the batch across modules, and returns a signed receipt for each item | The Idempotency key is the arbiter |
| AuthN Context | Verifies ES256, DPoP, and Nonce, checks revocation from local memory (15.1), builds the RequestContext, and reads permission_scope from Valkey, then from a local LRU (60s), then from Identity | Does not verify Google and does not issue access tokens |
| WS Ticket Issuer | POST /api/v1/realtime/ticket, POST /bff/v1/realtime/ticket, and POST /api/v1/proctor/realtime/ticket by cookie (ADR-33) | Owns no tables |
| Saga Orchestrator | State in kernel.saga_*, and each command with the key saga_id:step | Does not write to module data |
| Timers | kernel.job_schedule, and the event kernel.job_due | Does not execute module work |
| Contract Registry | Generated OpenAPI (utoipa), JSON Schema, and consumer documentation | Compatibility check (11.6) |
| Ops view | Consumer lag, suspended events, and the DLQ | No access to the DLQ tables |

### 7.4.2 Prohibitions

The Kernel is prohibited from: owning business tables, accessing any module's Schema, computing a grade, balance, or eligibility, business authentication logic, and storing anything beyond the Saga identifiers and their states.

### 7.4.3 The Request Context

{
  "correlation_id": "01J9Z...ULID", "tenant_id": "uuid", "user_id": "uuid",
  "roles": ["SUB_ADMIN"], "permission_scope": {"finance": "READ_WRITE", "exams": "NONE"},
  "device_id": "uuid", "device_kind": "PERSONAL|INSTITUTIONAL", "loan_session_id": null,
  "client": "android|web|proctor", "app_version": "1.4.2", "idempotency_key": "uuid",
  "request_time_server": "2026-10-11T10:00:00Z"
}

permission_scope is invalidated by the event identity.permissions_changed within seconds (14.3).

## 7.5 Errors and Asynchronous Concurrency [Proposed]

| Item | Rule |
| --- | --- |
| Module errors | Each module has an errors enum using thiserror in domain/ or application/, and each value has a fixed code (such as EXAM-012) |
| Conversion to HTTP | The ums-problem crate converts errors to application/problem+json (RFC 9457) with an Arabic message (11.1). Internal messages and SQL errors are not leaked |
| anyhow | Allowed in the composition root and tools only |
| Tokio | A multi-threaded runtime. No blocking operations in async, checked by a Clippy rule and review, and heavy work in jobs only |
| Cancellation | Every handler respects the request timeout. A transaction that is cancelled rolls back entirely |
| Graceful shutdown | On SIGTERM: stop accepting requests, complete in-flight ones within 25 seconds, release the leadership leases, and zeroize the keys |

## 7.6 Background Processing

| Component | Role | Mechanism |
| --- | --- | --- |
| Consumers | jobs | Polling messaging.read_subscribed(sub, after) with optional wake-up through Valkey (relay:wake), and processing with the Inbox template (10.9) |
| Sagas | jobs | Idempotent steps with the key saga_id:step (17.8) |
| Timers | scheduler | kernel.job_schedule, a single leader with a lease and an epoch, and the event kernel.job_due for each (task, tenant) |
| Audit chaining | scheduler | audit.chain_pending() every two seconds |
| The Relay | relay | The single writer with a fenced lease (17.2) |
| External adapters | jobs | AI, SMTP, FCM, and ClamAV, outside any transaction |


---

# Section 8: Web Architecture [Proposed – ADR-30]

## 8.1 The Two Apps

The two apps are admin (administration and the Owner) and proctor (the proctor portal), and they use shared packages in web/packages. They are served together from the ums-web image.

## 8.2 The Structure

| Layer | Decision |
| --- | --- |
| Build | Vite, TypeScript in strict mode, and pnpm workspaces |
| Organization | By feature (Feature-based): each feature is in src/features/{feature}/ with the folders api/, components/, hooks/, routes/, and types/. No feature imports from another feature, and composition happens in src/app/ (10.3) |
| Routing | React Router |
| Server data | TanStack Query, without automatic refresh of the dashboard (AC-043) |
| Local state | Zustand, for UI state only |
| API client | Generated from OpenAPI in @ums/api-client, wrapped by @ums/http, which adds DPoP, the Nonce, the Correlation-ID, and the Idempotency-Key and handles problem+json |
| Internationalization | i18next with RTL (NFR-USE-001/002) in @ums/i18n |
| UI components | @ums/ui: an RTL component library and a design system, without business logic |
| Real time | WebSocket to /ws with tickets (15.3), and polling every 5 seconds on disconnection, in @ums/realtime |
| Errors | React error boundaries, and sending crashes to the monitoring server inside Sudan (24.1) |

## 8.3 Security in the Web

- The DPoP key is in WebCrypto as non-extractable, and stored in IndexedDB.
- The access token is in memory only, and the refresh token is in an HttpOnly cookie.
- No business data in localStorage.
- A strict CSP: no inline script, and connect-src restricted to the domain.
- Trusted Types where the browser supports them.
- No offline work in the admin app. The only exception is saving the closing-code scans in the proctor portal when it disconnects (16.2).

Losing the DPoP key because of browser data clearing is equivalent to a new device on the web, and is handled as follows:

- The app requests navigator.storage.persist() to reduce the likelihood of clearing.
- The new binding goes through SAGA-03 with a fast approval path: the Main Admin approves the Sub Admin, and the Owner approves the Main Admin.
- Self re-binding is excluded because it violates AC-004.

## 8.4 Build and Deployment

- Static bundles with names that carry the content fingerprint, served from ums-web with security headers (HSTS, CSP, and X-Content-Type-Options).
- No secrets inside the bundle.
- The front-end version number matches the server version (7.1).

## 8.5 Testing

- Vitest for units and components, next to the code under test.
- Playwright for critical flows: login, financial confirmation, publishing, the portal, and scanning closing codes (22.1).
- Visual snapshots to check RTL.
- A basic accessibility check with axe (NFR-USE-004).


---

# Section 9: Mobile Architecture [Proposed – ADR-29, [Gate] G-MOB]

## 9.1 The Layers

The app follows the official Flutter recommendation: a UI layer (Views and ViewModels), a data layer (Repositories and Services), and an optional domain layer (Use Cases) added only when needed (Source). In this system, Use Cases are mandatory for critical logic (the exam, sync, and attendance), and optional for the rest.

| Layer | Decision |
| --- | --- |
| View | Flutter with RTL and internationalization, dark and light modes, and a changeable font size (NFR-USE-003) |
| ViewModel and state | Riverpod. One ViewModel per View |
| Domain | Use Cases in pure Dart |
| Repositories | The source of truth for feature data, and writing through local_outbox |
| Services | The generated /bff/v1 and /sync/v1 client (ums_api), the native capabilities (ums_native), and the local database |
| Local data | Drift on SQLite3MultipleCiphers (9.2) |
| Sync | ums_core: local_outbox, deterministic CBOR, and COSE |
| Network | Dio with DPoP, Backoff, and TLS Pinning |
| Allowed endpoints | /bff/v1 and /sync/v1 only |
| Native capabilities | ums_native through Pigeon (9.3) |
| Background | WorkManager, and FCM for wake-up only |

TLS Pinning plan:

| Item | Decision |
| --- | --- |
| What is pinned | The SPKI fingerprint of the current intermediate certificate key, of a backup key kept offline, and of the replacement intermediate's key |
| Number of fingerprints | At least three in each release |
| Rotation | The new key is added in an app release at least 90 days before it is used |
| Failure | The connection is rejected (Fail closed). And because old versions are forced to update (9.7), the risk remains confined to the compatibility window |
| Emergency | The backup key allows issuing a new certificate without interruption |

## 9.2 Local Storage

- The local database is encrypted with SQLite3MultipleCiphers, integrated through build hooks in the sqlite3 package with Drift 2.32 or later (Source). The presence of encryption is checked at startup with PRAGMA cipher, and the app refuses to work on an unencrypted database. The integration is proven in SP-05.
- The database key is random, wrapped with an AES key in the Android Keystore (StrongBox if available, SAD-OI-08).
- The access token is not stored outside memory.
- The refresh token is encrypted with a Keystore key.
- Updating the app does not erase local_outbox (M-09).
- Uninstalling loses whatever was not synced, so the interface shows a warning as long as local_outbox has items.

## 9.3 The Native Capabilities Boundary (P-14)

Kotlin or Java is allowed inside ums_native only, and through Pigeon, for these capabilities:

| Capability | Detail |
| --- | --- |
| BLE | Broadcasting and scanning, at a rate of 10 students per second per scanner |
| Exam mode | Screen pinning or Lock Task (below), and FLAG_SECURE (FR-PRC-001 to 003) |
| Platform monitoring | Platform events (FR-PRC-004) |
| Keys | Keystore, StrongBox, HMAC, wrapped import, and attestation (15.10) |
| Time | elapsedRealtime and boot_count |
| Device integrity | Play Integrity (SAD-OI-10) |
| Institutional device management | DPC interfaces if a simple DPC is chosen (SP-06) |

And prohibited inside ums_native: business logic, score calculation, and network connection.

Screen pinning and Lock Task: in true Lock Task mode, the device is restricted to a single app or a list of allowed apps, which requires that the app be allowed by a DPC that has Device Owner privilege. As for calling startLockTask() without this permission, it triggers screen pinning, and the user can exit it (Source).

| Device type | What actually happens | Effect |
| --- | --- | --- |
| Personal (no Device Owner) | Screen pinning: a confirmation prompt appears to the user, and they can exit | Exit is not prevented. It is monitored and an EXIT_RETURN event with weight 20 is recorded (9.4), and the proctor is notified in real time |
| Institutional (Device Owner) | True Lock Task with an allowlist of the app alone, and no exit except by calling stopLockTask() from the app | An actual lock (9.5) |

The permissions screen shows this difference to the student before the exam (FR-PRC-019, FR-PRC-020, and NFR-SEC-012).

## 9.4 Anti-Cheating

| Item | Decision |
| --- | --- |
| Weights (FR-PRC-006) | A voice assistant 30, the clipboard 20, return after exit (EXIT_RETURN) 20, the notification shade 5, and the gyroscope 5 |
| Thresholds | A warning at 40% (FR-PRC-009), and a referral at 70% (FR-PRC-010) |
| Cap | 100 per session, with no decay, and no transfer between sessions (AC-019/020, BR-034) |
| Alert | Silent and visible to the student (BR-036), and audio disabled by default (FR-PRC-012) |
| Authoritative calculation | On the server. The client sends events only |
| Not cheating | Restarts and clock anomalies (BR-039, AC-016) |
| Disclosure | A permissions screen before the exam explaining the limits, including that exit is possible on a personal device but is monitored (FR-PRC-019/020, NFR-SEC-012) |

## 9.5 Institutional Devices [Proposed – ADR-34]

| Item | Decision |
| --- | --- |
| Management | The device is Device Owner, and is provisioned via QR at factory reset, with an MDM tool hosted inside Sudan. The candidate is Headwind MDM (open source) or a simple DPC inside ums_native, resolved in SP-06 |
| Exam mode | A Dedicated Device with true Lock Task (9.3) |
| Authentication | 1. The proctor scans the student's card barcode in the portal. 2. The portal issues an 8-character loan code, valid for 5 minutes and one use. 3. The student enters it on the device. 4. Identity binds the device to a device_loan record (the student and the session), and issues an access token scoped to the session only, without a refresh token. There is no Google account on the device |
| Keys | K_dpop is generated per loan, and K_dev is provisioned per loan by wrapped import (15.10) |
| After handover | The local database and keys are wiped, and device_loan_ended is issued (M-10) |
| Bluetooth attendance | Not available on the loaned device, and QR or the barcode is used |
| Funding | SAD-OI-17 |

## 9.6 Notifications and Background

- FCM for opaque wake-up only, then the app fetches the content from /bff/v1.
- When FCM is absent, the server is polled when the app is opened, and through WorkManager every 15 minutes at the minimum.
- Manufacturers' battery-saving restrictions are tested in M-04, and the user is shown guidance for exempting the app from them.

## 9.7 Release, Distribution, and Compatibility

| Item | Decision |
| --- | --- |
| targetSdk | 36 or later. From 31 August 2026, new apps and their updates must target Android 16 (API 36) or later to be accepted for publishing on Google Play (Source). The limit is reviewed annually |
| minSdk | According to SAD-OI-08. Secure key import into the Keystore is available from Android 9 (API 28) (Source) |
| Developer verification | Protection began on 30 September 2026 for participating stores in Brazil, Indonesia, Singapore, and Thailand, and the global rollout begins in January 2027 with seven distributors including Google Play, then expands gradually over months to all countries and all installation sources on certified devices (Source). The decision: register the developer identity and the app package before the first production release, including an APK or MDM copy if chosen, otherwise installation on certified devices in Sudan will fail once the global rollout reaches it |
| Distribution channel | Google Play, or MDM for institutional devices, or a signed APK. The decision is in SAD-OI-24, and includes verifying the ability to open a developer account and distribute to users in Sudan |
| Server compatibility | An X-App-Version header on every request. The server rejects versions older than the minimum with code 426 and an update message |
| Forced update | Not imposed inside an exam window, and announced at least 7 days in advance |
| Signing | The signing key is in the developer account, and a backup copy is held by two custodians (such as the OpenBao custodians) |


---

# Section 10: Repository Organization [Proposed – ADR-36]

## 10.1 Principles

1. A single repository (Monorepo) containing the backend, web, mobile, contracts, migrations, deployment, and documentation, because the release unit is one (7.1) and the contracts are shared across three languages.
2. Each build system owns its subtree: Cargo in server/, pnpm in web/, and Dart pub in mobile/. There is no overarching build tool that combines them, and coordination is through a justfile at the root and CI by affected paths (23.2).
3. No general common, shared, or utils folders. Every shared package has a name that describes a single responsibility (such as ums-public-id and @ums/i18n).
4. Unit tests next to the code, integration tests inside each crate or package in tests/, and cross-system tests only in tests/ at the root.
5. Generated files are generated in CI and not edited by hand. What is kept of them in the repository (OpenAPI snapshots) is checked by automated comparison.

### 10.2 The Final Tree

```text
/
├── README.md                         # Overview, getting-started commands, and links to documents
├── CONTRIBUTING.md                   # Workflow, review, and commit rules
├── SECURITY.md                       # Reporting vulnerabilities
├── LICENSE                           # [To be completed: project license]
├── justfile                          # Unified entry point: just check / test / gen / dev-up
├── .editorconfig
├── .gitattributes                    # LF encoding, and marking generated files linguist-generated
├── .gitignore
├── .github/
│   ├── CODEOWNERS                    # An owner for each module and critical folder
│   ├── pull_request_template.md      # Includes: affected requirements, the ADR, and migrations
│   └── workflows/
│       ├── ci.yml                    # Stages 1 to 9 of 23.1, by affected paths
│       ├── nightly.yml               # The full suite, the vectors, and the supply chain
│       ├── release.yml               # Building and signing images, SBOM, and deployment (SAD-OI-26)
│       ├── mobile-release.yml        # Building, signing, and publishing the app to the internal channel
│       └── load-tests.yml            # Manual: LT-01 to LT-10 on the measurement environment
│
├── docs/
│   ├── README.md                     # Documentation ownership and navigation
│   ├── traceability.json             # Machine-readable requirement traceability
│   ├── what_to_build/                # Authoritative requirements, architecture, and plans
│   │   ├── BRD/
│   │   │   └── BRD.md
│   │   ├── SAD/
│   │   │   ├── SAD_v3.2.md           # This document
│   │   │   └── historical/
│   │   ├── General_plans/
│   │   │   └── rising_up/
│   │   └── Mini_plans/
│   │       ├── phase-0-kernel/
│   │       └── phase-0-remediation/
│   ├── how_to_build/                 # Reusable method, templates, standards, and policies
│   │   ├── workflows/
│   │   ├── templates/
│   │   ├── standards/
│   │   └── policies/
│   └── where_we_are/                 # Current state, evidence, and decisions
│       ├── what_is_built/
│       ├── in_building/
│       ├── remediation/
│       └── others/
│
├── contracts/                        # Source of truth for cross-language contracts (11.6)
│   ├── openapi/
│   │   ├── api-v1.json               # A snapshot generated from utoipa, and checked by comparison
│   │   ├── bff-v1.json
│   │   └── sync-v1.json
│   ├── events/
│   │   ├── envelope.schema.json      # The Envelope (17.3)
│   │   └── {module}/                 # identity/ tenancy/ ... reporting/
│   │       └── {event_name}.v{n}.schema.json
│   ├── sync/
│   │   ├── sync-item.cddl            # The structure of the CBOR sync item (6.5)
│   │   └── receipt.cddl
│   ├── realtime/
│   │   └── ws-messages.schema.json   # /ws messages and the ticket (15.3)
│   ├── errors/
│   │   └── error-codes.json          # Fixed error codes and Arabic messages
│   └── test-vectors/
│       ├── money/  time/  bigint/
│       ├── cbor-deterministic/  cose-sign1/
│       ├── public-id/
│       ├── ble-rotating-token/       # Trunc16(HMAC(K_ble, nonce‖slot))
│       ├── kek-off/  close-code/
│       └── README.md                 # The vector format and how to run it in each language
│
├── server/                           # Rust workspace
│   ├── Cargo.toml                    # [workspace], [workspace.dependencies], and [profile.release] panic="unwind"
│   ├── Cargo.lock
│   ├── rust-toolchain.toml
│   ├── deny.toml                     # cargo-deny: licenses, sources, and vulnerabilities
│   ├── clippy.toml
│   ├── rustfmt.toml
│   ├── .config/nextest.toml
│   ├── bin/
│   │   └── ums-server/               # The only composition root
│   │       ├── Cargo.toml
│   │       ├── src/
│   │       │   ├── main.rs           # Reads UMS_ROLE and the configuration, then runs the role
│   │       │   ├── compose.rs        # Building the modules and injecting interfaces
│   │       │   └── roles/
│   │       │       ├── api.rs  jobs.rs  scheduler.rs
│   │       │       ├── relay.rs  realtime.rs  migrate.rs
│   │       └── pools/                # The role Pools files, read by the ceiling check (13.4)
│   │           ├── api.toml  jobs.toml  scheduler.toml  relay.toml
│   ├── crates/
│   │   ├── platform/                 # None of them depends on any module
│   │   │   ├── config/               # ums-config: loading the configuration and OpenBao secrets at startup
│   │   │   ├── problem/              # ums-problem: problem+json errors and their codes
│   │   │   ├── db/                   # ums-db: tenant_tx(), the transaction guard, and the module Pools
│   │   │   ├── idempotency/          # ums-idempotency
│   │   │   ├── messaging/            # ums-messaging: Outbox, Inbox, Envelope, the Relay, and the DLQ
│   │   │   ├── audit/                # ums-audit: audit.append() and chaining
│   │   │   ├── cache/                # ums-cache: Valkey, the local LRU, and the revocation pulse
│   │   │   ├── authn/                # ums-authn: JWT, DPoP, Nonce, and the in-memory revocation list
│   │   │   ├── crypto/               # ums-crypto: deterministic CBOR, COSE, DEK/KEK, and HMAC
│   │   │   ├── public-id/            # ums-public-id
│   │   │   ├── object-store/         # ums-object-store: S3 interface and end-to-end encryption (ADR-32)
│   │   │   ├── observability/        # ums-observability: tracing, OTel, and metrics
│   │   │   ├── realtime/             # ums-realtime: WS gateway, tickets, and Pub/Sub (no database)
│   │   │   └── test-kit/             # ums-test-kit: Testcontainers and test data (dev-dependency only)
│   │   └── modules/
│   │       ├── identity-api/   identity/
│   │       ├── tenancy-api/    tenancy/
│   │       ├── academic-api/   academic/
│   │       ├── cohorts-api/    cohorts/
│   │       ├── facilities-api/ facilities/
│   │       ├── attendance-api/ attendance/
│   │       ├── qbank-api/      qbank/
│   │       ├── exam-api/       exam/
│   │       ├── aigrading-api/  aigrading/
│   │       ├── integrity-api/  integrity/
│   │       ├── payment-api/    payment/
│   │       ├── conversations-api/ conversations/
│   │       ├── files-api/      files/
│   │       ├── notifications-api/ notifications/
│   │       ├── reporting-api/  reporting/
│   │       └── kernel-api/     kernel/
│   ├── tests/                        # A cross-module test crate (not published)
│   │   ├── Cargo.toml
│   │   ├── integration/              # Flows across several modules (SAGA-01 to SAGA-06)
│   │   ├── contract/                 # Matching OpenAPI and JSON Schema with the code
│   │   ├── security/                 # S-02, S-03, S-04, S-06, S-09, and S-10
│   │   ├── events/                   # E-01 to E-11 that can be automated locally
│   │   └── vectors/                  # Running contracts/test-vectors on Rust
│   └── xtask/                        # Repository tools: cargo xtask 
│       └── src/
│           ├── check_arch.rs         # Dependency rules (10.5)
│           ├── check_pools.rs        # The ceiling and the sum of pool_size (13.4)
│           ├── check_sql.rs          # SET/LISTEN, SECURITY DEFINER, search_path, and FORCE RLS
│           ├── check_doc.rs          # Document consistency (30.6)
│           ├── check_trace.rs        # The traceability matrix from tags (29)
│           ├── gen.rs                # Generating OpenAPI, types, and clients
│           └── migrate.rs            # Ordering and running migrations (12.9)
│
├── db/
│   ├── migrations/
│   │   ├── _platform/                # Roles, the messaging and audit Schemas, and extensions
│   │   ├── identity/  tenancy/  academic/  cohort/  facilities/  attendance/
│   │   ├── qbank/  exam/  aigrading/  integrity/  payment/  conversation/
│   │   ├── files/  notification/  reporting/  kernel/
│   │   │   └── V{yyyymmddHHMM}_{phase}{desc}.sql   # phase = expand or contract
│   ├── seeds/
│   │   ├── dev/                      # At least two test tenants for testing isolation
│   │   └── load/                     # 2,000 students and sessions for measurement
│   └── README.md                     # Rules for writing migrations (12.9)
│
├── web/                              # pnpm workspace
│   ├── package.json  pnpm-workspace.yaml  pnpm-lock.yaml
│   ├── tsconfig.base.json
│   ├── eslint.config.js              # Boundary rules, and prohibiting Number for money
│   ├── apps/
│   │   ├── admin/
│   │   │   ├── index.html  vite.config.ts  package.json
│   │   │   └── src/
│   │   │       ├── app/              # Routing, providers, layout, and route protection
│   │   │       ├── features/
│   │   │       │   ├── auth/  owner-console/  tenants/  permissions/  devices/
│   │   │       │   ├── academic/  cohorts/  students/  documents/  imports/
│   │   │       │   ├── facilities/  attendance/  question-bank/  exams/
│   │   │       │   ├── eligibility/  grading/  integrity/  payments/
│   │   │       │   ├── conversations/  files-archive/  notifications/
│   │   │       │   ├── dashboard/  reports/  audit/  settings/
│   │   │       │   └── {feature}/{api,components,hooks,routes,types}/
│   │   │       └── testing/          # App testing utilities
│   │   └── proctor/
│   │       └── src/
│   │           ├── app/
│   │           └── features/
│   │               ├── access/  live-integrity/  hall-code/  special-otp/
│   │               ├── barcode-attendance/  close-codes/  device-loans/
│   │               └── eligibility-view/
│   ├── packages/
│   │   ├── api-client/               # @ums/api-client: generated from contracts/openapi
│   │   ├── http/                     # @ums/http: DPoP, Nonce, Idempotency, and problem+json
│   │   ├── ui/                       # @ums/ui: RTL components and the design system
│   │   ├── i18n/                     # @ums/i18n: Arabic messages and RTL configuration
│   │   ├── realtime/                 # @ums/realtime: WS tickets and fallback polling
│   │   ├── money-time/               # @ums/money-time: money and timestamps per 6.5
│   │   └── tooling/                  # Shared ESLint, TS, and Vitest configurations
│   └── e2e/                          # Playwright for both apps on a full environment
│
├── mobile/                           # Dart pub workspace
│   ├── pubspec.yaml                  # The workspace root, and hooks for sqlite3mc
│   ├── analysis_options.yaml         # Lint rules, and prohibiting double for money
│   ├── app/                          # ums_app
│   │   ├── pubspec.yaml
│   │   ├── android/                  # Gradle and signing configuration (no business code)
│   │   ├── lib/
│   │   │   ├── main.dart
│   │   │   ├── app/                  # bootstrap, routing, and Riverpod providers
│   │   │   ├── ui/core/              # General app UI components, and the RTL theme
│   │   │   └── features/
│   │   │       ├── auth/  device/  home/  schedule/
│   │   │       ├── attendance/       # BLE, broadcasting, and QR
│   │   │       ├── exam/             # Online, offline, and the closing code
│   │   │       ├── results/  payments/  documents/
│   │   │       ├── conversations/  notifications/  settings/
│   │   │       ├── lecturer/         # FR-LEC-001 to 010
│   │   │       └── {feature}/
│   │   │           ├── ui/           # {x}_view.dart and {x}_view_model.dart
│   │   │           ├── domain/       # Use Cases when needed
│   │   │           └── data/         # Repositories
│   │   ├── test/                     # Unit and Widget tests
│   │   └── integration_test/         # On-device flows (M-01 to M-15)
│   └── packages/
│       ├── ums_core/                 # local_outbox, CBOR, COSE, time, and the local database (Drift)
│       ├── ums_api/                  # The /bff and /sync client generated from contracts/openapi
│       └── ums_native/               # Pigeon and Kotlin (android/) for the capabilities in 9.3 only
│           ├── pigeons/              # Pigeon definitions
│           ├── lib/
│           └── android/src/main/kotlin/
│
├── tests/                            # Cross-system tests only
│   ├── load/                         # k6
│   │   ├── scenarios/                # lt01_open_t0.js ... lt10_offline_hall.js
│   │   └── lib/                      # DPoP and data generation
│   ├── resilience/                   # E-05, E-10, LT-05, LT-06, S-01, S-07, and S-08
│   └── dr/                           # G-DR exercise scripts (21.4)
│
├── deploy/
│   ├── images/
│   │   ├── ums-server.Dockerfile     # Multi-stage, non-root, with Typst, libvips, and 7zz
│   │   └── ums-web.Dockerfile
│   ├── helm/ums/
│   │   ├── Chart.yaml  values.yaml
│   │   ├── values-staging.yaml  values-prod.yaml
│   │   └── templates/                # A Deployment per role, a migration Job, a PDB, and a NetworkPolicy
│   ├── compose/
│   │   ├── compose.dev.yaml          # Local development environment
│   │   └── compose.pilot.yaml        # The single-server pilot profile (19.3)
│   ├── config/                       # Component configuration templates (no secrets)
│   │   ├── ums-server/  nginx/  pgbouncer/  patroni/  valkey/
│   │   ├── openbao/  clamav/
│   │   └── env.example
│   └── observability/
│       ├── prometheus/rules/         # Alerts of 13.6 and 24.1
│       ├── alertmanager/
│       ├── grafana/dashboards/
│       ├── loki/  tempo/
│
└── tools/
    ├── dev/                          # bootstrap.sh, local certificate generation, and seed data
    └── codegen/                      # Generator configurations (TS, Dart, and Rust), invoked by just gen
```

## 10.3 The Structure of the Backend Crates

| Path | Package | Contents | Depends on |
| --- | --- | --- | --- |
| crates/platform/* | ums-{name} | Technical capabilities with no domain knowledge | External crates, and lower platform crates only |
| crates/modules/{m}-api | ums-{m}-api | The interface trait, the DTOs, and the generated event payload types | ums-problem, ums-public-id, and the public types of ums-messaging only |
| crates/modules/{m} | ums-{m} | The implementation (7.2) | The platform crates, ums-{m}-api, and the interface crates of other modules |
| bin/ums-server | ums-server | The composition root | Everything |
| tests | ums-system-tests | Cross-cutting tests | Everything (dev only) |
| xtask | xtask | Tools | cargo_metadata and analysis tools, and does not depend on the module crates |

The layering order of the platform crates (a lower one does not depend on a higher one): problem, config, and observability, then crypto and public-id, then db, cache, and object-store, then idempotency, audit, messaging, and authn, then realtime. And test-kit is used as a dev-dependency only.

Shared versions are defined once in [workspace.dependencies] and inherited by every crate, so the workspace shares a single Cargo.lock and a single output folder (Source).

## 10.4 The Structure of Web and Mobile

Web:

- apps/ are deployable applications, and packages/ are libraries named @ums/*.
- Inside an app: app/ for composition, and features/ for features. A feature does not import from another feature, and what is shared between them is lifted into a @ums/* package named after its responsibility, a well-known pattern for organizing large React projects (Source).
- Packages do not import from apps, and the two apps do not import from each other.

Mobile:

- app/ is the application, and packages/ holds three packages with defined responsibilities.
- Inside a feature: ui/ (View and ViewModel), data/ (Repositories), and domain/ when needed.
- A ViewModel does not call ums_api or ums_native directly, but only through a repository or a Use Case.
- Repositories do not know each other, and combining two repositories happens in a ViewModel or a Use Case.

## 10.5 Dependency Rules and How They Are Enforced

| # | Rule | Enforcement mechanism |
| --- | --- | --- |
| DR-A1 | An implementation crate does not depend on another module's implementation crate | cargo xtask check-arch on cargo metadata |
| DR-A2 | No crate other than ums-server and ums-system-tests depends on the implementation crates | Likewise |
| DR-A3 | Platform crates do not depend on any module crate | Likewise |
| DR-A4 | Interface crates do not depend on sqlx, axum, or Tokio IO, nor on other interface crates except by an ADR decision | Likewise, with an allowlist |
| DR-A5 | No cycles between interface crates | Cargo prevents cycles, and the check prevents reverse dependency through events |
| DR-A6 | No raw PgPool in modules, and transactions go through tenant_tx() only | check-sql and pub(crate) types |
| DR-A7 | No tokio::spawn inside a transaction | A custom Clippy rule (11.3) |
| DR-W1 | No imports between web features or between the two apps | ESLint (import boundaries) |
| DR-W2 | Money does not pass through Number | ESLint |
| DR-W3 | The API client is called through @ums/http only | ESLint |
| DR-M1 | Kotlin or Java code outside ums_native is prohibited | Path check in CI |
| DR-M2 | A feature does not import from another feature | A custom Lint rule |
| DR-M3 | The allowed endpoints are /bff and /sync only | The generated client contains nothing else |

## 10.6 Naming Rules

| Element | Rule | Example |
| --- | --- | --- |
| Module crate | ums-{module} and ums-{module}-api, with fixed English names | ums-exam, ums-exam-api |
| Platform crate | ums-{capability} | ums-object-store |
| Schema | A short singular name (6.1) | exam, cohort |
| Database role | app_{schema}, and owner_{schema} | app_exam |
| Event | {module}.{entity}_{past_verb} | exam.paper_finalized |
| Migration file | V{yyyymmddHHMM}_{expand | contract}{desc}.sql | V202611011200__expand_add_close_anchor.sql |
| HTTP path | /api/v1/{module}/{resource}, and /bff/v1/{role}/{view} | /bff/v1/student/home |
| Web package | @ums/{name} | @ums/http |
| Dart package | ums_{name} | ums_core |
| Mobile files | {feature}_view.dart, {feature}_view_model.dart, and {entity}_repository.dart | exam_view_model.dart |
| Valkey key | {env}:{module}:{tenant_id}:{entity}:{id}:v{n} | 14.2 |
| Test identifiers | LT, S, M, E, and T, with the number in the test file name | lt01_open_t0.js |
| Error code | {MODULE}-{nnn} | EXAM-012 |

Note: the Schema of the Cohorts module is named cohort, the Schema of the Conversations module is named conversation, and the Schema of the Notifications module is named notification. As for the crates of these modules, they carry the module name: ums-cohorts, ums-conversations, and ums-notifications.

## 10.7 Adding a New Backend Module

Adding a seventeenth module affects an [Approved] decision (sixteen modules), so it happens only through a change request. After it is signed, the following steps are followed:

1. Writing an ADR that defines the responsibility, the owned data, and the events.
2. Creating crates/modules/{m}-api and crates/modules/{m} from the template (just new-module {m}), and registering the module in bin/ums-server/src/compose.rs.
3. Creating db/migrations/{schema}/ with a migration that creates the Schema and the two roles owner_{schema} and app_{schema}, and enabling FORCE RLS.
4. Adding a row to the role Pools files and to the 13.4 table, then running check-pools.
5. Adding the event schemas in contracts/events/{m}/.
6. Adding the module to 6.1, 6.4, and 17.4 in this document, and to CODEOWNERS.

## 10.8 Adding a Feature, and Separating a Module in the Future

A backend feature: a command or query in application/, a handler in http/ with utoipa documentation, updating the interface trait if another module needs it, applying the mandatory template (10.9), adding the path to the authorization matrix and test S-02, then just gen to update the snapshots and clients.

A web or mobile feature: a new feature folder with the structure described in 10.4, relying on the generated client, and a Playwright or integration_test test for the critical flow.

Separating a module into an independent service (not planned now):

1. The implementation crate becomes an independent binary.
2. The implementation in the composition root is replaced with a remote adapter that implements the same trait.
3. The Schema and the role remain as they are.
4. The events and the Envelope remain as they are.
5. A new ADR is written to justify the separation.

## 10.9 Mandatory Implementation Templates [Proposed – ADR-24]

| Template | What it enforces |
| --- | --- |
| Write command | tenant_tx(), then Idempotency, the work, the Outbox, and the audit in a single transaction, and no external call |
| Event consumer | inbox(event_id) and the offset in the processing transaction, the sequencing rule, and the DLQ |
| Background task | kernel.job_due per tenant, short transactions, and spawn_blocking for heavy work |
| Public interface | A trait in {m}-api, DTOs, and no transaction |
| Role Pools file | The allowed module Pools, and the automated ceiling check (13.4) |
| Web feature | The generated client, problem+json, RTL, and a Playwright test for the critical flow |
| Mobile feature | A pure Use Case for critical logic, local_outbox for writing, COSE, and no native code outside ums_native |
| New authenticated path | Authorization with the four layers, a rate limit, and adding it to S-02 |
| Migration | expand or contract only, and compatible with the previous version (12.9) |


---

# Section 11: Interfaces and Communication Patterns

## 11.1 API Guidelines [Proposed – ADR-15]

| Item | Rule |
| --- | --- |
| Style | REST/JSON with OpenAPI 3.1 generated from the code (Source). No internal gRPC |
| Versioning | In the path: /api/v1, /bff/v1, and /sync/v1. A breaking change requires v2 |
| Deprecation | The Deprecation and Sunset headers (RFC 8594), and a grace period of at least 6 months. And no deprecation within a running semester |
| Errors | application/problem+json (RFC 9457) with the fields type, title, status, detail, instance, code, and correlation_id, and specific Arabic messages (NFR-USE-005) |
| Pagination | By cursor: ?limit=50&cursor=…, with a maximum of 200, and next_cursor is returned. And no offset for large tables |
| Idempotency | An Idempotency-Key is mandatory for every POST, PATCH, and DELETE, and it is retained for 24 hours, and a retry with the same key returns the same response |
| Headers | Correlation-ID, DPoP, DPoP-Nonce (in the response), Retry-After with 429 and 503, and X-App-Version from mobile |
| Sizes | 1MB for /api and /sync, 256KB for /bff, and 25MB for upload |

## 11.2 Rate Limits [Proposed, configurable per university]

| Path | Key | Default limit |
| --- | --- | --- |
| Login and the proctor portal (unauthenticated) | IP at Nginx, with an allowlist for declared NAT addresses | 600 per minute for an allowed address, and 30 per minute for others |
| /sync/v1 | (tenant, device) | 12 per minute, and delivery and the return event are always allowed |
| /bff and /api | (tenant, user) | 120 per minute |
| Uploading payment notifications | (tenant, user) | 10 per hour |
| WS tickets | (tenant, user or proctor access) | 30 per minute |
| Hall codes and closing codes in the portal | Proctor access | 600 per minute |

When Valkey fails, a local per-instance limit is applied, strict for login and the portal. And LT-09 is tested with 2,000 examinees behind a single NAT address.

## 11.3 Communication Between Modules [Proposed – ADR-28]

- Synchronous reads go through a trait in {m}-api injected from the composition root. The inputs and outputs are DTOs that accept neither a transaction nor a connection.
- Writing is in the owning module only, and multi-module operations go through a Saga or events.

P-05 is enforced with four mechanisms:

1. Interface signatures do not accept the transaction type.
2. tenant_tx() sets a task-local flag, which is checked by the adapters and the storage, AI, SMTP, and FCM clients. The result is a panic in development and testing, and a metric and alert in production. And tasks generated with spawn inside the transaction are prohibited by a Clippy rule.
3. The check-arch check and pub(crate) types.
4. Code review.

## 11.4 The Two-Hop Rule

Hop 1 to the module, and hop 2 is a single optional read. And an in-process call counts as a hop.

| Scenario | Pattern |
| --- | --- |
| Eligibility | A local copy, and the negative is confirmed with hop 2 |
| The student's home window | Parallel aggregation in the BFF |
| Publishing grades | A command in ExamSessions, then events |
| Scheduling an exam | SAGA-02 |

## 11.5 Latency Budget (p95) [Proposed]

| Segment | Budget |
| --- | --- |
| Network with TLS | 600ms |
| Nginx and the Kernel | 30ms |
| Module logic | 100ms |
| Waiting for a connection from the module Pool | 50ms or less |
| Queries (5 indexed or fewer) | 150ms |
| Hop 2 (an in-process call with one or two queries) | 50ms |
| Serialization and response | 70ms |
| Total | 1,050ms or less, with a margin up to 2s |

This is a design budget, and it is verified in LT-01 to LT-03.

## 11.6 Contracts and Code Generation [Proposed – ADR-37]

| Contract | Source of truth | Generated | Compatibility check |
| --- | --- | --- | --- |
| HTTP (/api, /bff, and /sync) | Rust code with utoipa annotations | The snapshots contracts/openapi/*.json, then @ums/api-client (TS) and ums_api (Dart) | CI regenerates and fails if the snapshot differs and was not updated. And comparison with the previous release's snapshot fails when a field or path is removed or its type changed without v2 |
| Events | contracts/events/*/.schema.json | Rust types in {m}-api | A breaking change requires a new schema_version, and the consumer remains able to read the previous version until the log is drained (90 days) |
| Sync item and receipt | contracts/sync/*.cddl | Hand-written encoding in Rust and Dart, guarded by the vectors | The server accepts the current op_version and the two previous versions (16.1) |
| WS messages | contracts/realtime/ws-messages.schema.json | TS and Rust types | Likewise |
| Error codes | contracts/errors/error-codes.json | Constants in Rust, TS, and Dart | A removed code is not reused |
| Cross-language behavior | contracts/test-vectors/ | — | Running the vectors on Rust and Dart, and TS for money and time |

The generator names are resolved in SP-08, on condition that they support OpenAPI 3.1.


---

# Section 12: Data Architecture

## 12.1 The Structure

PostgreSQL 16 or later, with three replicas inside Sudan: Primary, Sync Replica, and Async Reporting Replica.

- Module Schemas: identity, tenancy, academic, cohort, facilities, attendance, qbank, exam, aigrading, integrity, payment, conversation, files, notification, reporting, and kernel.
- Platform Schemas: messaging and audit.

## 12.2 Roles and Permissions [Proposed]

| Role | Type | Permissions |
| --- | --- | --- |
| owner_{schema} | NOLOGIN | Owns the tables and functions, and is used by the migration tool only |
| app_{schema} (16 roles) | LOGIN through PgBouncer | DML on the module Schema, and EXECUTE on audit.append() and messaging.read_subscribed(). And in identity, no permission on account_directory |
| app_relay | LOGIN | EXECUTE on {schema}.outbox_fetch(), {schema}.outbox_ack(), messaging.relay_batch(), and messaging.writer_lease_*(), and no permission on any table |
| app_audit_chainer | LOGIN | EXECUTE on audit.chain_pending() |
| app_platform | LOGIN | tenancy and reporting.platform_* with a special RLS policy (FR-OWN-003) |
| reporting_reader | LOGIN on ums_ro only | SELECT on reporting with the tenant policy |
| audit_reader | LOGIN on ums_ro only | SELECT on audit, and an independent policy for the owner chain |
| ops_operator | LOGIN outside PgBouncer | EXECUTE on {schema}.dlq_*() only |
| migrator | LOGIN (CI/CD) | Impersonates owner_* |

General rules:

- REVOKE ALL ... FROM PUBLIC.
- No BYPASSRLS for any application role.
- ENABLE together with FORCE RLS on all business tables.
- Every SECURITY DEFINER function is defined with SET search_path = pg_catalog, {schema}, and EXECUTE is revoked from PUBLIC. And this is checked automatically (check-sql).
- Credentials are read from OpenBao when the process starts.

## 12.3 Tenant Isolation with RLS

ALTER TABLE exam.exam_paper ENABLE ROW LEVEL SECURITY;
ALTER TABLE exam.exam_paper FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON exam.exam_paper
  USING      (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));

BEGIN;
SELECT set_config('app.tenant_id', $1, true);
SELECT set_config('app.user_id', $2, true);
SELECT set_config('app.correlation_id', $3, true);
-- ...
COMMIT;

1. Session-level SET is prohibited. Transactions go exclusively through tenant_tx(), and there is no raw PgPool for modules. And SET and LISTEN are checked in CI.
2. NULLIF(...,'') is mandatory, and (SELECT …) is evaluated once. And every index begins with tenant_id.
3. AC-039: the public identifier has the format {tenantCode}{base32(UUIDv7)}{hmac8}, where hmac8 is the first 8 bytes of HMAC-SHA256(platform key, tenant_id ‖ id). A decoding failure returns 403 and records SECURITY.CROSS_TENANT_ACCESS.
4. Events carry tenant_id, and the consumer sets the context from it.
5. Cross-tenant operations are performed with the event kernel.job_due for each (task, tenant).
6. The backup is encrypted, and export per tenant is by an application tool that runs in its context, and is tested quarterly (NFR-SEC-008).

## 12.4 Identifiers and Types

The internal key is UUIDv7, money is numeric(14,2) in Sudanese pounds, timestamps are timestamptz UTC, and the Correlation-ID is in ULID format.

## 12.5 Deletion and Retention

| Data | Policy | Source |
| --- | --- | --- |
| The academic and financial record | No deletion, and correction through corrective entries | BR-044, BR-053 |
| payment.transaction | No DELETE for any role | FR-PAY-026 |
| Sensitive documents | Deletion or anonymization 5 years after graduation or the end of the relationship, with prior notice | NFR-SEC-010/011, AC-038 |
| Notifications | Informational 90 days, and critical one year | FR-NOT-008 |
| {schema}.outbox | Deleting what was sent after 7 days | [Proposed] |
| messaging.event_log | 90 days, then a compressed archive for a year | [Proposed] |
| messaging.event_dedup | 30 days | [Proposed] |
| {schema}.dead_letter | Not deleted before resolution, then 90 days | [Proposed] |
| identity.token_revocation | 24 hours after revoked_at. This is sufficient because the list concerns access tokens (15 minutes), while the status of refresh tokens is checked in identity.refresh_token at every refresh (Y-09) | [Proposed] |
| identity.dpop_jti_used | 10 minutes | [Proposed] |
| Audit | Permanent. And the entry carries identifiers and operation metadata only, and carries no document content or sensitive field value (checked by a review rule and a test) | [Proposed], 25 |

Monthly partitioning covers integrity.integrity_event, exam.answer, messaging.event_log, and audit.audit_entry. Future partitions are created in advance by a scheduled task, and failure to create them raises an alert.

## 12.6 Read and Write Routing [Proposed – ADR-23]

| Access category | Destination | Guarantee mechanism |
| --- | --- | --- |
| Every write | Primary (ums) | The app_* roles on ums only |
| A read that requires the latest state, or precedes a write, or is inside a transaction | Primary | Inside tenant_tx() |
| The dashboard, statistics, export, and audit | ums_ro | reporting_reader and audit_reader do not exist on ums |
| Preventing writes on the replica | — | Hot Standby, default_transaction_read_only = on on ums_ro, and SELECT permissions only. And in the pilot profile (19.3) the first guarantee falls away and the other two remain |
| Read-your-writes | Primary | No automatic routing to the replica |

The dashboard shows the time of the last update (pg_last_xact_replay_timestamp), and a "may be delayed" mark appears with an alert if the lag exceeds 60 seconds.

## 12.7 The Logical Data Ownership Diagram

```mermaid
flowchart LR
    subgraph identity
      U["user"] --- DV["device"] --- DK["device_key_ref"]
    end
    subgraph cohort
      SP["student_profile"] --- LA["lecturer_assignment"]
    end
    subgraph exam
      EX["exam"] --- PA["exam_paper"] --- AN["answer"]
      PA --- CA["close_anchor"]
    end
    subgraph payment
      TX["transaction"] --- LB["ledger_balance"]
    end
    subgraph messaging
      EL["event_log"]
    end
    U -.->|"user_id reference, no FK across schemas"| SP
    SP -.->|"student_ref"| PA
    LB -.->|"payment.balance_changed"| EL
    EL -.->|"eligibility_projection"| PA
```

There are no foreign keys (FK) across Schemas. References between modules are by identifier only, and consistency is through events.

## 12.8 Critical State Machines [Proposed]

The exam paper:

```mermaid
stateDiagram-v2
    [*] --> ISSUED: package generated
    ISSUED --> IN_PROGRESS: key or hall code at T0
    IN_PROGRESS --> SUBMITTED: online submit single tx
    IN_PROGRESS --> AUTO_SUBMITTED: T_end_personal online
    IN_PROGRESS --> PROVISIONALLY_CLOSED: T_end_personal plus 120s offline
    PROVISIONALLY_CLOSED --> LATE_REPLACED: chain and close code and signature valid within 24h
    PROVISIONALLY_CLOSED --> REFERRED: any check fails or after 24h
    SUBMITTED --> FINALIZED
    AUTO_SUBMITTED --> FINALIZED
    LATE_REPLACED --> FINALIZED
    REFERRED --> FINALIZED: admin decision with Audit
    REFERRED --> VOIDED: admin decision with Audit
    FINALIZED --> [*]
    VOIDED --> [*]
```

eligibility_state (CLEAR, PENDING, and REJECTED) is an independent dimension that intersects with these states, and publishing requires FINALIZED with CLEAR.

The financial transaction (completed in Y-06):

```mermaid
stateDiagram-v2
    [*] --> SUBMITTED: receipt uploaded
    SUBMITTED --> PRELIMINARY_CONFIRMED: sub-admin
    SUBMITTED --> REJECTED: reason required
    PRELIMINARY_CONFIRMED --> FINAL_CONFIRMED: main admin, ACID with balance
    PRELIMINARY_CONFIRMED --> REJECTED: reason required
    [*] --> FINAL_CONFIRMED: cash BR-043
    FINAL_CONFIRMED --> [*]
    REJECTED --> [*]
```

FINAL_CONFIRMED is a final state that is neither modified nor deleted (FR-PAY-026). Correction is done with a new corrective transaction that refers to the original and goes through the same state cycle, so the balance changes by the difference (BR-044, SAGA-06).

## 12.9 Migration Strategy [Proposed – ADR-38]

| Item | Rule |
| --- | --- |
| Organization | db/migrations/{schema}/, and a _platform/ folder for roles and the messaging and audit Schemas |
| Ordering | A global order by the timestamp in the file name across all folders. And cargo xtask migrate rejects a duplicated timestamp or an insertion between two applied migrations |
| Execution | A one-time migrate task with the migrator role before the roles are updated (a Helm pre-upgrade Job or a Compose step). Each migration is recorded in a tracking table with a checksum, and changing an applied file fails the execution |
| Expand/Contract | An expand migration adds without breaking (nullable columns or with a default value, tables, and indexes). And a contract migration deletes or restricts, and is merged only after at least one release of the expand deployment, and after the code stops using the old one |
| Compatibility | The current and previous versions work on the same schema during a rolling update, and this allows rollback by redeploying the previous version (23.3) |
| Safety | A short lock_timeout for DDL. And indexes on large tables with CREATE INDEX CONCURRENTLY in a separate migration outside a transaction. And large data backfills by a background task in batches, not inside the migration |
| Permissions | Each migration in a Schema reapplies GRANT/REVOKE for its role, and check-sql verifies FORCE RLS on every new business table |
| Testing | CI applies all migrations to an empty database, then applies the branch's migrations to the previous release's schema snapshot, then runs the previous release's tests on the new schema to verify compatibility |
| Seeds | db/seeds/dev for development with at least two tenants, and db/seeds/load for measurement. And no seeds in production other than the first tenant and the Owner account through the creation tool (25.4) |


---

# Section 13: Database Connection Management [Explicit Priority]

## 13.1 The Layers

| Layer | Role | Implementation |
| --- | --- | --- |
| The module Pool in each process | Limits concurrency and isolates modules (Bulkhead) | sqlx::PgPool per module, with a minimum of 0 and idle_timeout 30s, and created only for the modules listed in the role's Pools file |
| PgBouncer 1.23 or later | Aggregates connections and defines the backend connections per role | pool_mode = transaction, pool_size per user in the [users] section, reserve_pool_size = 0, and an active instance and a standby behind a VIP |
| PostgreSQL | The final limit | CONNECTION LIMIT per role equal to pool_size, and max_connections = 100 |

| The number | Meaning | Where it is defined |
| --- | --- | --- |
| Client connections | What the processes' Pools open to PgBouncer | The ΣClients column in 13.4 |
| Backend connections | What PgBouncer opens to PostgreSQL | pool_size per role |
| The hard limit | What PostgreSQL accepts | CONNECTION LIMIT |

reserve_pool_size applies to each Pool individually, so it is set to 0. And the PgBouncer documentation supports setting pool_size and the connection limit per user in the [users] section (Source). SP-01 verifies the behavior in the pinned version, otherwise an alias per module is used in [databases].

## 13.2 Transaction Pooling Constraints

| Constraint | Handling |
| --- | --- |
| SET does not persist between transactions | set_config(..., true) only |
| Prepared Statements | max_prepared_statements = 200 in PgBouncer, and sqlx with the extended protocol |
| LISTEN/NOTIFY and session locks | Prohibited. Leaders use leases with an epoch, and locks use pg_advisory_xact_lock |
| An external call during a transaction | Prohibited (P-05) |
| Long transactions | Split into transactions not exceeding one second, and heavy scans go to ums_ro |

## 13.3 Timeouts

| Setting | Interactive (api) | Background (jobs, relay, and scheduler) |
| --- | --- | --- |
| Timeout for borrowing from the module Pool | 1,000ms | 30s |
| Maximum connection lifetime | 30 minutes | 30 minutes |
| statement_timeout | 5s (default, configurable per query up to 30s) | 300s |
| idle_in_transaction_session_timeout | 10s | 60s |
| lock_timeout | 2s | 10s |

## 13.4 Sizing [Principle Approved; values Proposed, [Gate] G-POOL]

The calculation method: for each database role app_{schema}:

- ΣClients = the sum of the module Pool sizes across all instances of all roles.
- The ratio = ΣClients ÷ pool_size in PgBouncer.
- The ceiling: 1.25 for the modules critical in exams (exam, integrity, and identity), and 2.0 for the remaining modules.
- The sum of pool_size for all roles together with the administration and replication connections must remain below max_connections = 100.

cargo xtask check-pools fails in CI in two cases: if the ratio exceeds the ceiling, or if the sum exceeds the limit.

| Role | pool_size | api ×3 | jobs ×2 | scheduler ×2 | relay ×2 | ΣClients | Ratio | Ceiling |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| app_exam | 14 | 4×3 = 12 | 2×2 = 4 | — | — | 16 | 1.14 | 1.25 |
| app_integrity | 7 | 2×3 = 6 | 1×2 = 2 | — | — | 8 | 1.14 | 1.25 |
| app_identity | 7 | 2×3 = 6 | 1×2 = 2 | — | — | 8 | 1.14 | 1.25 |
| app_attendance | 3 | 1×3 = 3 | 1×2 = 2 | — | — | 5 | 1.67 | 2.0 |
| app_payment | 3 | 3 | 2 | — | — | 5 | 1.67 | 2.0 |
| app_cohort | 3 | 3 | 2 | — | — | 5 | 1.67 | 2.0 |
| app_notification | 3 | 3 | 2 | — | — | 5 | 1.67 | 2.0 |
| app_tenancy | 3 | 3 | 2 | — | — | 5 | 1.67 | 2.0 |
| app_facilities | 3 | 3 | 2 | — | — | 5 | 1.67 | 2.0 |
| app_qbank | 3 | 3 | 2 | — | — | 5 | 1.67 | 2.0 |
| app_conversation | 3 | 3 | 2 | — | — | 5 | 1.67 | 2.0 |
| app_aigrading | 3 | 3 | 2 | — | — | 5 | 1.67 | 2.0 |
| app_files | 3 | 3 | 2 | — | — | 5 | 1.67 | 2.0 |
| app_kernel | 4 | 3 | 2 | 1×2 = 2 | — | 7 | 1.75 | 2.0 |
| app_academic | 2 | 3 | — | — | — | 3 | 1.50 | 2.0 |
| app_reporting | 1 | — | 1×2 = 2 | — | — | 2 | 2.00 | 2.0 |
| app_platform | 2 | 3 | — | — | — | 3 | 1.50 | 2.0 |
| app_relay | 1 | — | — | — | 1×2 = 2 | 2 | 2.00 | 2.0 |
| app_audit_chainer | 1 | — | — | 1×2 = 2 | — | 2 | 2.00 | 2.0 |
| reporting_reader, audit_reader, ops_operator | 6 connections in total in the pilot profile; the detailed distribution per role is fixed in the deployment settings | — | — | — | — | 6 | — | — |
| **Total on the Primary for the core roles** | **69** |  |  |  |  | **101** |  |  |

The realtime role opens no database connection.

The `max_connections = 100` budget on the Primary:

| Item | Count |
| --- | --- |
| Core application roles | 69 |
| `superuser_reserved_connections` | 3 |
| Patroni and monitoring (`postgres_exporter`) | 4 |
| pgBackRest and maintenance | 4 |
| `ops_operator` and emergency | 3 |
| Unallocated | 17 |

Restored sizing notes:
- PgBouncer values: `max_client_conn = 400`, and `max_db_connections = 75` for the alias `ums`, and 10 for the name `ums_ro`.
- `max_wal_senders = 10`, and they are not counted within `max_connections` in PostgreSQL 12 and later.
- The table is recalculated automatically when the number of instances changes.
- In the pilot profile (19.3), `reporting_reader` and `audit_reader` (6 connections) are added to the same server: 69 + 6 = 75, within the item "Unallocated".

The numeric values are proposed and are fixed after LT-01 to LT-06 and LT-09 succeed on the actual server (SAD-OI-05).

## 13.5 Peak Mitigation

Peak mitigation relies on six mechanisms:

1. Exam packs are downloaded sixty minutes before T0.
2. Random Jitter from 0 to 10 seconds at opening.
3. Sync is batched every 30 seconds.
4. A concurrency quota reserved for the exam group (7.1).
5. Responding with 503 and Retry-After instead of waiting in a queue.
6. Moving reports to ums_ro.

## 13.6 Monitoring and Alerting

The following metrics are monitored: cl_waiting, sv_active, and maxwait from PgBouncer, the borrowing time for each module Pool, and the connections per role compared with CONNECTION LIMIT.

Alert rules:

- Sustained waiting in cl_waiting for more than 30 seconds.
- maxwait greater than one second.
- Usage above 80% of the limit.


---

# Section 14: Valkey and the Cache

## 14.1 Allowed and Prohibited Uses

| Allowed | Prohibited (P-03) |
| --- | --- |
| Cache-aside for reads, Pub/Sub for real time and wake-up, non-critical rate limits, single-use WS tickets (SET NX), dpop_jti as a first layer, and the revocation pulse | A source of truth for any data. The revocation list's source is identity.token_revocation (X-08). And Valkey is not relied on for any security limit without a local fallback |

## 14.2 Keys and Timeouts

- Key format: {env}:{module}:{tenant_id}:{entity}:{id}:v{n}.
- Every key has a mandatory TTL.
- Invalidation happens through the domain event.

The exam unlock key (X-28, Y-08): K_release is written to Valkey only five minutes before T0, with the following constraints:

- It is written encrypted with a wrapping key that exists in the memory of the api instances, because enabling RDB writes Valkey's content to disk.
- The key's TTL ends when the window ends.
- It is not served before T0 according to the server clock.
- When the key is absent from Valkey, it is read from exam.exam_key in PostgreSQL.

## 14.3 Immediate Invalidation

The events identity.permissions_changed and identity.tokens_revoked follow this path: Pub/Sub, then the local LRU, then Valkey. This is complemented by a periodic sync from PostgreSQL every 5 seconds that guarantees consistency if a Pub/Sub message is lost.

## 14.4 Resilience (X-07)

- Valkey with a primary instance and three Sentinels, with RDB enabled.
- Restarting the primary is delayed until promotion completes, to prevent an empty primary from returning and wiping the replicas.
- When Valkey fails: work continues without a cache, local rate limits are applied, and the jti in PostgreSQL is used. This is verified by LT-05, S-01, and S-08.


---

# Section 15: Security Architecture

## 15.1 Authentication and Sessions [Proposed – ADR-17, [Gate] G-SEC]

```mermaid
sequenceDiagram
    participant App as Client
    participant G as Google
    participant K as Kernel
    participant I as Identity
    App->>G: sign-in
    G-->>App: ID token
    App->>K: POST /auth/token with ID token and DPoP proof
    K->>I: verify via facade
    I->>I: verify JWKS cached, map account, bind jkt
    I-->>App: access ES256 15m + refresh
    App->>K: request + DPoP + nonce
    K->>K: verify sig, DPoP, in-memory revocation
```

| Item | Decision |
| --- | --- |
| Login | Google ID Token with DPoP (RFC 9449). A non-extractable P-256 key on the device |
| Response cases | 403 for an unregistered account. tenant_selection_required for two minutes for someone with more than one university (SAD-OI-11). 409 for an unbound device, and it is directed to SAGA-03. And the Google outage path is in SAD-OI-07 |
| Access token | ES256, valid for 15 minutes, and bound to cnf.jkt |
| Refresh on mobile | Valid for 30 days, and 7 days of inactivity |
| Refresh on web | Valid for 12 hours, and 30 minutes of inactivity, in an HttpOnly cookie with SameSite=Strict |
| Proctor session | Ends thirty minutes after the session ends |
| Loan token | Ends sixty minutes after the session ends, and has no refresh token |
| Refresh rotation | Each refresh issues a new token. Reusing a previous token revokes the entire chain and issues identity.tokens_revoked (S-04) |
| Refresh verification | From identity.refresh_token in PostgreSQL at every refresh (Y-09) |
| Signing keys (X-02, Y-11) | ES256, owned by Identity in signing_key_ref. They are stored wrapped with OpenBao Transit, unwrapped at startup and kept in memory. Rotated every 90 days, and the previous key remains valid for verification for 24 hours |
| DPoP Nonce (Y-10) | Derived with HKDF from a secret loaded at startup, then an HMAC for a 5-minute window. And iat is accepted with a ±300 second difference |
| jti | Stored in Valkey and in identity.dpop_jti_used, and cleaned up after 10 minutes |
| Revocation | Its source is identity.token_revocation. The memory is synced every 5 seconds, with a Pub/Sub pulse |

## 15.2 Authorization

Authorization passes through four layers:

1. The Kernel: the role and the permission scope.
2. The module: resource authorization.
3. RLS: the tenant.
4. The interface: hiding only, and not relied upon for security.

Sub Admin permissions are in permission_matrix.

The proctor portal:

- A link with 128 bits of entropy with a 10-character word hashed with Argon2id.
- A lock for 15 minutes after 5 failed attempts.
- The interpretation of FR-EXM-042 (a one-time word for the special case) is in SAD-OI-25.

## 15.3 WebSocket Tickets [Proposed – ADR-33]

```mermaid
sequenceDiagram
    participant C as Client
    participant K as Kernel
    participant WS as Realtime
    participant V as Valkey
    C->>K: POST realtime/ticket
    K-->>C: JWS ES256, exp 30s
    C->>WS: /ws?ticket=...
    WS->>WS: verify sig with key loaded at startup
    WS->>V: SET NX jti
    WS-->>C: open, subscribe to authorized channels
```

Connection rules:

- A ticket is for single use.
- The connection is closed with code 4001 after 15 minutes, and the client reconnects with a new ticket.
- Requesting an unauthorized channel is closed with code 4003.
- Nginx settings: proxy_read_timeout 75s, and a ping every 25 seconds.
- Test: S-06.

## 15.4 Encryption

| Level | Decision |
| --- | --- |
| Transport | TLS 1.3 |
| Disk | LUKS |
| Objects | AES-256-GCM in a DEK/KEK pattern, with a KEK per tenant in OpenBao (ADR-32, CR-02) |
| Mobile | SQLite3MultipleCiphers (9.2) |
| OpenBao | Three Raft nodes, and unsealing with Shamir using three shares out of five |

## 15.5 Audit

- Writing through audit.append() in the same operation's transaction.
- chain_pending every two seconds links the entries into a hash chain.
- A WORM anchor every hour in the audit-anchor bucket.
- The entry carries no personal data (X-29).

## 15.6 What Crosses the Border

| Destination | What is sent |
| --- | --- |
| FCM | The device token and an opaque wake-up |
| AI provider | A scrubbed answer with an opaque identifier |
| SMTP | Email |
| Google | Authentication from the user's device |
| Play Integrity | If adopted (SAD-OI-10) |

Every new destination requires updating this table.

## 15.7 Supply Chain

- cargo-deny, pnpm audit, and a Dart dependency check.
- SBOM in CycloneDX format.
- Signing images with cosign and verifying them at deployment.
- Base images pinned by digest.
- No dependencies from undeclared sources.

## 15.8 Device Limits

The weights and constraints are in 9.3 and 9.4.

## 15.9 Failure Guarantees

| Failure | Behavior |
| --- | --- |
| OpenBao | Tokens continue because the keys are in memory. No startup for new instances and no rotation, and zero forced logouts within 4 hours (S-07) |
| Valkey | 14.4 |
| Google | No new logins, and existing sessions continue for up to 30 days (SAD-OI-07) |
| Primary | 21.1 |

## 15.10 Key Lifecycle [Proposed – ADR-31, X-01]

| Key | Generation | Storage | Use | Rotation and destruction |
| --- | --- | --- | --- | --- |
| K_dpop | On the device | Keystore, non-extractable | DPoP and COSE signing | A new device or a new loan |
| K_dev | On the server | Wrapped import (WrappedKeyEntry, API 28 or later) into the Keystore, and an encrypted copy on the server | KEK_off for the offline exam | Revoked with the device |
| K_ble | On the server | Wrapped import | The rotating code | Per semester [To be completed] |
| Token signing keys | OpenBao | Wrapped, and in memory | ES256 | Every 90 days |
| Tenant KEK | OpenBao | Transit | DEK | Destruction when the tenant is terminated |
| Public identifier key | The platform | OpenBao | hmac8 | Non-rotatable (TD-07) |

```mermaid
sequenceDiagram
    participant D as Device
    participant I as Identity
    participant B as OpenBao
    D->>I: device attestation + wrapping public key
    I->>B: unwrap tenant KEK
    I->>I: generate K_dev, wrap for device
    I-->>D: wrapped K_dev
    D->>D: import into Keystore
```

It is tested by SP-04, M-11, and S-10. And category C is handled in SAD-OI-08.

## 15.11 Threat Model (STRIDE)

| Category | Main threat | Mitigation |
| --- | --- | --- |
| Spoofing | Token theft | DPoP |
| Tampering | Modifying offline answers | The COSE chain and the closing code |
| Repudiation | Denying a decision | Audit with a hash chain |
| Information disclosure | Leakage between tenants | RLS and the public identifier |
| DoS | The T0 peak | The quota and Jitter |
| Elevation | A SECURITY DEFINER function | Pinning search_path |

## 15.12 Security Tests

| Identifier | Test |
| --- | --- |
| S-01 | Revocation stays in effect when Valkey is lost |
| S-02 | Cross-tenant access is rejected at all points |
| S-03 | DPoP replay is rejected |
| S-04 | Reusing a refresh token revokes the chain |
| S-05 | Rate limits |
| S-06 | WS tickets |
| S-07 | OpenBao outage |
| S-08 | Critical limits without Valkey |
| S-09 | No leakage of internal messages in problem+json |
| S-10 | Key provisioning |
| S-11 | Upload and scanning |

Security tests S-01 to S-11

| # | Test | Success criterion |
| --- | --- | --- |
| S-01 | Stopping Valkey under load | Authentication, authorization, and revocation are 100% correct, and no revoked token is accepted |
| S-02 | Requesting another tenant's identifiers at all points | 403 and a SECURITY.CROSS_TENANT_ACCESS event in 100% of cases (AC-039) |
| S-03 | Replaying a DPoP proof, a proof without a Nonce, and a proof with a wrong ath | Rejection of all, and acceptance of the automatic retry with the new Nonce |
| S-04 | Reusing a used refresh token | Revocation of the entire chain within 5 seconds |
| S-05 | Guessing the proctor portal | A lock after 5 attempts, and the IP limit enabled |
| S-06 | A WS ticket that is expired, duplicated, for another exam, or for another tenant | Rejection of all, and closing the connection when the session is revoked within 5 seconds |
| S-07 | Stopping OpenBao for 4 hours inside an exam window | Zero forced logouts, and refresh and delivery continue |
| S-08 | Revoking a device during a Valkey outage | Rejecting the token within 5 seconds in all instances |
| S-09 | Attempts to bypass RLS, hijack search_path, and session-level SET | Rejection of all, and CI checks pass |
| S-10 | Key provisioning: a forged attestation, replaying a wrapped bundle on another device, or a wrong challenge | Rejection of all, and the key is not imported on any device other than its own |
| S-11 | Deploying an unsigned image, or a dependency with a prohibited license | Deployment or the build is rejected |


---

# Section 16: Offline Work [Proposed – ADR-10, [Gate] G-OFF]

## 16.1 Sync

- local_outbox on the device.
- Items are signed with COSE (6.5).
- POST /sync/v1/batch every 30 seconds.
- A signed receipt for each item.
- The server accepts the current op_version and the two previous versions.
- Time is computed with the monotonic clock, boot_count, and server_time_offset.

## 16.2 The Exam with Disconnection

Opening:

- A hall code presented by the proctor.
- KEK_off = HMAC_keystore(K_dev, hall_code ‖ paper_id).
- Jitter from 0 to 10 seconds at opening, and the personal student's time starts from the moment of opening, so T_end_personal = the opening moment + the exam duration (Y-13, X-11).

Answers: a CBOR chain with hashing and a COSE signature.

Closing:

- At T_end_personal the app displays a closing code in QR format.
- The proctor scans it from the portal, and the portal saves the scans locally if it disconnects.
- exam.close_anchor is issued.
- The grace period is 120 seconds.

Verification within 24 hours: if everything is valid the paper moves to LATE_REPLACED then FINALIZED, otherwise it is referred (REFERRED).

The associated values (24 hours, 120 seconds, the 20% limit, the Jitter, and a hall code or a code per student) are in SAD-OI-09. And the proctor quorum is in SAD-OI-15. And they are tested by T-01 to T-12 and LT-10. Offline exam threat tests (restored from 3.1):

| Identifier | Threat or case | Handling and verification criterion |
| --- | --- | --- |
| T-01 | Changing the clock | Relying on the monotonic clock, not the system clock alone |
| T-02 | Restart | Verifying `boot_count` and resuming from the checkpoint (M-07) |
| T-03 | Restoring an old copy | Rejecting any state that precedes the last recorded anchor |
| T-04 | Answering after `T_end` | Verifying the closing code and the answer chain |
| T-05 | Disconnection at the end | Applying the 120-second grace period |
| T-06 | Delivery after the grace period | Referring the paper for review, and not accepting it automatically |
| T-07 | Duplication | `op_id` and `DUPLICATE` handling without a double effect |
| T-08 | Two different deliveries | Resolving the conflict with the closing code and verifying the chain |
| T-09 | A rooted device | Attestation, signatures, and Play Integrity if adopted, while keeping the final judgment human |
| T-10 | Battery depletion | Proctor confirmation and referral when closing cannot be proven independently |
| T-11 | Leaking the hall code outside the hall | Requiring a barcode attendance record in the same hall |
| T-12 | Guessing the hall code | At least 50 bits, a lock after 5 attempts, and the HMAC key inside the Keystore |

## 16.3 Attendance via Bluetooth [[Gate] G-BLE]

- The code: Trunc16(HMAC(K_ble, nonce‖slot)) changes every 30 seconds. Trunc16 means 16 bytes (N-07).
- Scanning for at least 30 minutes (BR-014).
- Unifying lists with a single-list mark (BR-015).
- Every manual modification is recorded in violation_log (BR-019).
- The fallback: QR or the barcode.


---

# Section 17: Events and Integration [Approved – ADR-05, [Gate] G-EVT]

## 17.1 The Pattern

```mermaid
flowchart LR
    TX["module tx: work + outbox"] --> RL["relay leader"] --> EL["messaging.event_log"] --> C["consumer: inbox + offset"]
```

## 17.2 The Single Writer

- A single leader with a messaging.writer_lease lease and a fencing epoch.
- It writes with relay_batch, which rejects any old epoch.
- Event ordering is by log_seq.

## 17.3 The Envelope

The Envelope carries the fields: event_id, event_type, schema_version, tenant_id, occurred_at, correlation_id, producer, and payload.

## 17.4 Guarantees and the Event Catalog

| Guarantee | Meaning |
| --- | --- |
| G1 | No loss |
| G2 | No duplication in effect (Inbox) |
| G3 | Ordering per aggregate |
| G4 | DLQ with manual reprocessing |

The main events: payment.balance_changed, attendance.ratio_updated, cohort.document_verified, identity.*, exam.paper_finalized, integrity.verdict_final, aigrading.suggestion_ready, kernel.job_due, and tenancy.tenant_status_changed. And the complete list is in contracts/events/.

## 17.5 Event Tests

The tests are executed on the target topology in the staging environment. And in the pilot profile E-05 is executed by restarting PostgreSQL instead of a Failover; because Patroni does not exist in that topology.

| Identifier | Case | Required result |
| --- | --- | --- |
| E-01 | The Relay crashes before appending | The rows are moved in the next cycle without loss |
| E-02 | A crash after appending and before committing | Full rollback, then re-transfer, and zero duplication |
| E-03 | Losing the lease during the batch | Rejection because of `epoch`, a rollback, and the new leader completes |
| E-04 | A frozen old leader (`SIGSTOP` then `SIGCONT`) | All its writes are rejected |
| E-05 | Database outage and Failover | No partial batch, and resumption |
| E-06 | Concurrent commit from 16 modules at a rate of 500 events per second | G1 and G2 achieved by automated comparison |
| E-07 | The consumer crashes before committing | Retry without a double effect |
| E-08 | Two consumer instances | Processing from one instance in each batch |
| E-09 | `aggregate_seq` ahead | Halting until the missing one arrives |
| E-10 | Valkey down throughout the test | No effect on correctness, and the lag within 5 seconds |
| E-11 | A poison event | The DLQ after 10 attempts, halting the Aggregate alone, and a successful retry after the fix |

## 17.6 The Sagas

| Saga | Steps | Compensation |
| --- | --- | --- |
| SAGA-01 Creating a student or import | (1) Dry-run and a report per row (AC-050). (2) Admin confirmation. (3) Identity: creating the account and the directory entry. (4) Cohorts: creating the profile. (5) Notifications: the notification | Failure of step 4 deactivates the account and the directory entry. The deduplication key: `import_job_id:row` |
| SAGA-02 Scheduling an exam | (1) Accepting the request. (2) Reserving resources. (3) Granting proctor permissions. (4) Moving to `SCHEDULED` with a `deadline_task` to generate packs and the hall code. (5) The notification | Failure of step 3 releases the reservation, and failure of step 2 offers an alternative |
| SAGA-03 Changing a device | The change request, then approval (the admin, or the Owner for the Main Admin), then revoking the old device and its keys with `revoked_at` and the reason, then provisioning the new device's keys (15.10), then the notification | When provisioning fails, the new device stays without an offline exam or BLE until retry, and the admin is notified |
| SAGA-04 Cheating verdict | Recording the verdict with justification, then the grievance period (SAD-OI-16), then `verdict_final`, then failure | Accepting the grievance leads to `cleared`, and no failure without the first step (AC-022) |
| SAGA-05 Closing and archiving (BR-048, SY-32/33) | (1) Publishing results, and it is refused as long as there is a `PENDING` paper (6.3). (2) Changing the stage in Cohorts. (3) Building the archive in Files. (4) Main Admin confirmation. (5) Locking to read-only | Failure of step 3 retries and does not lock the semester. And no lock before step 3 succeeds |
| SAGA-06 Financial confirmation (BR-044) | (1) Preliminary confirmation by the Sub Admin. (2) Final confirmation by the Main Admin in a single ACID transaction with the balance. (3) Issuing `payment.balance_changed` and `payment.final_confirmed`. (4) Updating eligibility | No compensation by deletion. Correction is by a new corrective transaction only (12.8) |

Every step is an Idempotent command with the key `saga_id:step`. And the state is stored in `kernel.saga_instance` and `kernel.saga_step`. And a Saga stalled beyond its timeout raises an alert to the operator.

ACID boundaries: what must be atomic stays inside a single module.


---

# Section 18: Critical Flows and Supporting Services

## 18.1 Attendance

16.3, and FR-ATT-023.

## 18.2 The Online Exam

| Step | Detail |
| --- | --- |
| Before the exam | Weightings 100% (BR-021), bank confirmation (BR-023), and SAGA-02 |
| Packs | Sixty minutes before T0 (BR-033) |
| Eligibility | A check (6.3.1) |
| Opening | POST /bff/v1/exam/{id}/key after Jitter |
| During the exam | Sync every 30 seconds |
| Delivery | With an Idempotency-Key, and the response ACCEPTED or DUPLICATE |

## 18.3 The Offline Exam

16.2.

## 18.4 Grading

- AIGrading after paper_finalized.
- Human review is mandatory (CN-10).
- Objective questions are graded automatically.
- The target: under 3 minutes per paper, and under two hours for 300 papers, without exceeding 8 parallel tasks (NFR-PERF-008).
- The acceptance limits are in SAD-OI-21.

## 18.5 Finance

- The payment notification is checked with a perceptual fingerprint to detect suspicion.
- SAGA-06.
- Cash payment is final immediately (BR-043).
- No integration with payment gateways (CN-07).

## 18.6 Scheduling, Chat, and Lecturer Work

- Import through SAGA-01.
- Preventing booking conflicts with an exclusion constraint (BR-055/056).
- Capacity alert (BR-057).
- Student-to-student chat is behind a feature flag until SAD-OI-20 is resolved.
- Lecturer work FR-LEC-001 to 010 through /bff/v1/lecturer/*.

## 18.7 Files [ADR-32]

- An S3 interface, and the product is in SAD-OI-23. SeaweedFS is the development/test container and primary SAD-OI-23 candidate; Ceph RGW is the production WORM fallback if the SeaweedFS Object Lock test fails; Garage is not chosen (no bucket versioning or Object Lock). MinIO remains withdrawn (CR-02 signed 2026-12-19) after its repository was archived on 25 April 2026 (Source).
- Buckets: quarantine, t-{tenant}, exam-pkg, archive, and audit-anchor (WORM).
- Upload with a Presigned POST valid for 5 minutes.
- Magic Bytes and ClamAV checks, and a 25MB limit.
- Rejecting video (BR-054).

## 18.8 Notifications and Reports

- Notifications through Notifications with its channels (FCM, email, and the in-app center).
- Reports are read from ums_ro, and their files are generated with Typst.


---

# Section 19: Deployment

## 19.1 Deployment Diagram

```mermaid
flowchart TB
    subgraph SiteA["Site A - Sudan"]
      LB["Nginx x2 VIP"] --> APP["ums-server roles + ums-web"]
      APP --> PGB["PgBouncer x2"] --> PG["PG primary + sync replica + async replica"]
      APP --> VK["Valkey + Sentinel"]
      APP --> OB["OpenBao x3"]
      APP --> OS["Object storage"]
    end
    subgraph SiteB["Site B - SAD-OI-04"]
      BK["pgBackRest repo + object replica"]
    end
    PG -->|"WAL archive"| BK
```

## 19.2 The Deployment Tool

Helm or Compose. The migration is executed as a pre-task, and a PDB and a NetworkPolicy are added for each role.

## 19.3 The Pilot Profile [ADR-25, DR-01, SAD-OI-18]

| Item | Decision |
| --- | --- |
| Scope | The topology as containers on a single server at Site A, with a mandatory second server at Site B for backups and restore |
| Initial specifications | 16 cores at 2.8GHz or higher, 64GB DDR5 ECC, two NVMe drives with PLP in RAID1, storage for backups, and a UPS and a generator. These are initial unmeasured values, and are fixed by LT tests on the actual server |
| PostgreSQL | A single instance without Patroni. WAL is archived to Site B. There is no Hot Standby; so the zero-loss guarantee under a single failure falls away, and QA-06 in this profile becomes an RPO tied to `archive_timeout` |
| Connections | 69 connections for the core application roles, in addition to 6 connections for `reporting_reader` and `audit_reader`; that is, 75 connections out of 100. The budget is reviewed in 13.4 |
| Valkey and OpenBao | A single instance of each. OpenBao requires manual unsealing on restart, and therefore restarting the server is a planned procedure that requires the custodians to be present |
| Availability | 99.9% is not guaranteed. The risk is documented and the Product Owner accepts or rejects it through DR-01. The non-negotiable conditions: archiving WAL to Site B, G-DR succeeding, PLP, RAID1, and a UPS, and the availability of the OpenBao custodians |
| Upgrade indicators | Exceeding 5,000 students, or CPU busy above 50% at peak, or failure of any LT test; at that point PostgreSQL is moved to an independent server and then the target topology is completed |

This pilot profile does not achieve the guarantees of the target topology and must not be described as equivalent to it; and its operation remains conditional on the DR-01 decision and the G-DR gate.

## 19.4 Configuration and Secrets

- Templates in deploy/config contain no secrets.
- Secrets are read from OpenBao at startup.
- Each module and each tenant has its own settings and flags.


---

# Section 20: Scaling and Performance

- The targets: QA-01 and 11.5.
- The mechanisms: 13.4, 13.5, and 7.1.
- Horizontal scaling is done by increasing api instances after recalculating 13.4.
- The cost drivers are in 24.4.


---

# Section 21: Resilience and Recovery [ADR-16, [Gate] G-DR]

## 21.1 Patroni

The proposed settings restored from 3.1, and fixed by a G-DR test on the staging environment before launch:

```yaml
synchronous_mode: true
synchronous_mode_strict: false
synchronous_node_count: 1
maximum_lag_on_failover: 1048576 # 1 MB
ttl: 30
loop_wait: 10
retry_timeout: 10
postgresql:
  use_pg_rewind: true
  parameters:
    synchronous_commit: "on"
```

The asynchronous reporting replica is tagged `nofailover: true`, while allowing reports to be loaded onto it according to the read settings.

The operational semantics:

- With `synchronous_mode`, Patroni does not promote a replica unless it confirms that it contains every transaction reported as successful; therefore automatic promotion to the synchronous replica does not lose confirmed transactions.
- `synchronous_mode_strict: false` means the Primary continues writing if the synchronous replica is absent, preferring availability. In that case there is no candidate qualified for automatic promotion because the asynchronous replica is tagged `nofailover`. And if the Primary also fails, promotion becomes manual by a documented decision accepting a possible loss confined to the solo period.
- `maximum_lag_on_failover` governs the replicas' eligibility for promotion outside synchronous mode, and it is a safety net for manual promotion, not a "zero loss" mechanism.
- Enabling `synchronous_mode_strict` is always rejected within exam windows; because the absence of the synchronous replica would stop writes. It is reconsidered after LT-06.
- An immediate alert is raised when the synchronous replica exits, and the target is to restore it within 30 minutes inside exam windows.

Manual promotion to Site B is subject to the approved RPO (21.2).

## 21.2 Backup and Restore

- pgBackRest with full and differential backups, with continuous WAL archiving to Site B, and encrypted backups.
- An RTO not exceeding 4 hours (NFR-AVL-004).
- An RPO commitment not exceeding 24 hours (NFR-AVL-003). This is the limit for disasters that lose Site A, and not a zero guarantee when a Primary within the site fails.

The backup policy restored from 3.1:

| Item | Policy |
| --- | --- |
| PostgreSQL | pgBackRest: a full backup weekly, a differential backup daily, and continuous WAL archiving to Site B with `archive_timeout = 60s` |
| Object storage | Continuous copying to Site B |
| OpenBao | Snapshots every 15 minutes to Site B |
| Audit anchor | Hourly to WORM |
| Encryption | All backups are encrypted, and the keys to decrypt them are held by the custodians |

This policy is reviewed after SAD-OI-04 is resolved, and is tested in practice in the G-DR exercise; and the expected restore times are not considered a substitute for measurement.

## 21.3 Storage

Copying objects to Site B. And the WORM alternative is determined within SAD-OI-23; Ceph RGW is the production fallback if the SeaweedFS Object Lock test fails (owner decision 2026-12-19).

## 21.4 The Exercise

A full restore exercise at Site B before launch and periodically, and its guide is runbooks/dr-exercise.md. The RTO is measured in it, and the audit chain and isolation are verified.


---

# Section 22: Testing

## 22.1 Types

| Type | Location |
| --- | --- |
| Unit | Next to the code |
| Boundaries | xtask and Lint |
| Database | RLS and functions |
| Integration | Testcontainers |
| Vectors | contracts/test-vectors |
| Contracts | OpenAPI and JSON Schema |
| Isolation | S-02 |
| Events | E-01 to E-11 |
| Security | S-01 to S-11 |
| Load | LT |
| Chaos | tests/resilience |
| Interfaces | Playwright and integration_test |

Load scenarios:

| Identifier | Scenario | Success criterion |
| --- | --- | --- |
| LT-01 | Opening 2,000 examinees at T0 with Jitter | p95 under 2s, no timeouts in Pools, and every 503 is retried successfully within 30 seconds |
| LT-02 | Syncing 2,000 devices every 30 seconds for two hours, with 500 events per second | p95 under 2s, outbox_lag under 5s, and an average cl_waiting of zero |
| LT-03 | Delivering 2,000 papers within two minutes with 5 retries | Under 5s, zero loss, and zero duplication |
| LT-04 | The dashboard and reports during LT-02 | The dashboard under 4s, and the p95 increase does not exceed 10% |
| LT-05 | Stopping Valkey during LT-02 | p95 does not exceed 3s, and S-01 and S-08 pass |
| LT-06 | Primary Failover during LT-02 | Write stoppage under 60s, zero loss, and recovery within two minutes |
| LT-07 | BLE in a hall with 300 devices | Discovery of at least 98%, and 300 students within 30 minutes |
| LT-08 | Automated grading of 300 papers | Under 3 minutes per paper, and under two hours in total |
| LT-09 | 2,000 examinees behind a single NAT | No rejection because of the rate limit |
| LT-10 | An offline hall with 300 students | Opening 100% within two minutes, scanning not exceeding 7 seconds per student, and 100% matching after sync |

## 22.2 The Gates

| Gate | Condition | Environment |
| --- | --- | --- |
| G-POOL | LT-01 to LT-06 and LT-09 | The actual server |
| G-EVT | E-01 to E-11 | Staging |
| G-SEC | S-01 to S-11, and an external penetration test with no open critical or high findings | Staging |
| G-OFF | T-01 to T-12, LT-10, M-07, and M-08 | An actual hall |
| G-DR | Exercise 21.4 | Site B |
| G-BLE | LT-07 and M-05 | An actual hall |
| G-MOB | M-01 to M-15 on the three categories | Actual devices |

## 22.3 Device Categories

| Category | Specifications |
| --- | --- |
| A | Android 14 or later, with StrongBox and wrapped import support |
| B | Android 9 to 13, with a TEE without StrongBox |
| C | The minimum supported version (SAD-OI-08) or Android Go |

Each category is tested on at least two brands.

Mobile tests: M-01 login, M-02 RTL, M-03 the encrypted database, M-04 sync under Doze, M-05 BLE with the screen off, M-06 duplicate delivery, M-07 and M-08 offline, M-09 updating without erasing local_outbox, M-10 loan expiry, M-11 key provisioning, M-12 exiting screen pinning on a personal device and Lock Task on a Device Owner device, M-13 FLAG_SECURE and monitoring the voice assistant, clipboard, and shade, M-14 the institutional device, and M-15 COSE matching between Dart and Rust.

## 22.4 Spikes

| Identifier | Spike | Blocks |
| --- | --- | --- |
| SP-01 | The behavior of [users] in PgBouncer | 13.1 |
| SP-02 | [Reserved] | — |
| SP-03 | Deterministic CBOR and COSE in Dart | Sync |
| SP-04 | Wrapped import on categories A, B, and C | 15.10 |
| SP-05 | Drift with SQLite3MultipleCiphers | 9.2 |
| SP-06 | MDM or DPC and Lock Task | 9.5 |
| SP-07 | A mobile crash tool inside Sudan | 24.1 |
| SP-08 | Client generators (OpenAPI 3.1) | 11.6 |


---

# Section 23: CI/CD

## 23.1 The Stages

| # | Stage | Success condition |
| --- | --- | --- |
| 1 | Lint and formatting | Zero warnings |
| 2 | Boundaries: check-arch, check-sql, check-pools, and web and mobile Lint | Zero violations |
| 3 | Unit tests | Full pass |
| 4 | Cross-language vectors | Exact match |
| 5 | RLS and integration | Full pass |
| 6 | Contract and migration compatibility (11.6, 12.9) | No break |
| 7 | Supply chain | No critical vulnerability, and no prohibited license |
| 8 | Document consistency (30.6) | Pass |
| 9 | Building images, SBOM, and signing them | A signed image |
| 10 | Deployment to staging | Role health |
| 11 | E2E | Pass |
| 12 | Approval | Human approval |
| 13 | Production | Outside exam windows |

## 23.2 Building by What Is Affected

- Path filters run only the affected parts.
- Changing contracts/ runs all three parts.
- The full suite runs nightly.
- The mobile build is in a separate pipeline (mobile-release.yml).

## 23.3 The Rules

- No merge without review.
- A deployment lock during exam windows.
- Expand/Contract with a release gap.
- Rollback by redeploying the previous version.
- The CI platform, deployment runners, and the image registry are in SAD-OI-26.


---

# Section 24: Monitoring and Operations

## 24.1 Monitoring (NFR-SCL-003)

- tracing with OpenTelemetry, and moving data to Tempo, Loki, and Prometheus.
- Every log carries a Correlation-ID.
- Client crashes are collected by a tool inside Sudan (SP-07).
- The core metrics: p95, the quota, the Pools (13.6), outbox_lag, the DLQ, and replication lag.

## 24.2 Operations

- The guides are in docs/runbooks.
- A readiness checklist 24 hours before an exam window, and a freeze one hour before it.
- Critical incidents: a response within 15 minutes.
- Maintenance outside the windows (NFR-AVL-005).
- A blameless review within 5 working days.

## 24.3 Technical Debt

| Identifier | Item |
| --- | --- |
| TD-01 | The single server |
| TD-02 | No Broker |
| TD-03 | Cheating is monitored heuristically |
| TD-04 | Category C without hardware keys |
| TD-05 | No iOS |
| TD-06 | The Google emergency path is unresolved |
| TD-07 | The HMAC identifier is non-rotatable |

## 24.4 Cost

There are no prices in this version [To be completed after SAD-OI-04 and SAD-OI-06 are resolved]. The cost drivers: servers, storage, bandwidth, AI, the Google Play account, MDM, and penetration testing.


---

# Section 25: Privacy and Data Governance

## 25.1 The Framework and Categories

There is no independent Sudanese data protection legislation, and the closest reference is the Electronic Transactions Act of 2007.

| Category | Treatment |
| --- | --- |
| Highly sensitive | End-to-end encryption, access audit, and deletion after 5 years |
| Academic and financial | No deletion |
| Operational | Deleted after 30 to 90 days |

The principles:

- Data minimization.
- Student consent in consent_record.
- Export through the Main Admin.
- Notification of incidents within 72 hours.

## 25.2 Tenant Lifecycle

| Stage | What happens |
| --- | --- |
| Creation | The tenant record, a KEK, and a private bucket |
| Operation | Normal work |
| Suspension | Read-only |
| Termination | Export, then crypto-shredding, then handing over the academic record |

[To be completed: contract durations.]

## 25.3 First-Time Creation

Creating the first tenant and the Owner account is done with a command-line tool inside migrate. [To be completed]


---

# Section 26: Architecture Decision Record

## 26.1 The Decisions

| ADR | Decision | Status |
| --- | --- | --- |
| ADR-01 to ADR-04, ADR-06 to ADR-09, ADR-11, and ADR-12 | The historical content is not present in the available text of 3.1; it cannot be restored without the archive of versions 1.1 and 2.0 or the original ADR files. | — |
| ADR-05 | The single writer | [Approved], G-EVT |
| ADR-10 | The exam with disconnection | [Proposed], G-OFF |
| ADR-15 | API guidelines | [Proposed] |
| ADR-16 | Recovery | [Proposed], G-DR |
| ADR-17 | Authentication | [Proposed], G-SEC |
| ADR-20 | A single binary | [Proposed] |
| ADR-21 | Cross-language data correctness | [Proposed] |
| ADR-22 | Eligibility | [Proposed] |
| ADR-23 | Read routing | [Proposed] |
| ADR-24 | Templates | [Proposed] |
| ADR-25 | The pilot profile | [Proposed] |
| ADR-28 | In-process communication | [Proposed] |
| ADR-29 | Flutter | [Proposed], G-MOB |
| ADR-30 | Web | [Proposed] |
| ADR-31 | Keys | [Proposed] |
| ADR-32 | The S3 interface | [Proposed] |
| ADR-33 | Tickets | [Proposed] |
| ADR-34 | Institutional devices | [Proposed] |
| ADR-35 | Reserved | — |
| ADR-36 | Repository organization | [Proposed] |
| ADR-37 | Contracts | [Proposed] |
| ADR-38 | Migrations | [Proposed] |

## 26.2 Numbering Rules

- A number is not reused.
- ADR-13, ADR-14, ADR-18, ADR-19, ADR-26, and ADR-27 are consumed numbers [To be completed: their content].
- The format: the context, then the decision, then the alternatives, then the consequences.


---

# Section 27: Risks

| Identifier | Risk | Handling |
| --- | --- | --- |
| AR-01 | Lack of experience in Rust and Flutter | Templates and mandatory review (SAD-OI-19) |
| AR-02 | A panic or a heavy loop | Catching panics, isolating heavy work in jobs, the quota, and running multiple instances |
| AR-03 | Erosion of module boundaries | CI checks |
| AR-04 | Flutter platform limitations | ums_native and G-MOB |
| AR-05 | CBOR and COSE differences between languages | The vectors and M-15 |
| AR-06 | Connection saturation | 13.4 and G-POOL |
| AR-07 | Loss or duplication of events | G1 to G4 and G-EVT |
| AR-08 | Leakage between tenants | RLS and S-02 |
| AR-09 | A Google outage | 15.9 |
| AR-10 | Offline cheating | 16.2 and G-OFF |
| AR-11 | Loss of keys | Shamir and G-DR |
| AR-12 | A single server failure | 19.3 |
| AR-13 | Weak accuracy of grading in Arabic | Human review |
| AR-14 | BLE failure | The QR fallback |
| AR-15 | Abandonment of an open-source component | P-15 and Appendix D |
| AR-16 | Google Play policies and developer verification globally from January 2027 | SAD-OI-24 |
| AR-17 | Keystore variation between devices | The three categories and SP-04 |
| AR-18 | An outage because of Pinning | Three fingerprints (9.1) |


---

# Section 28: Open Issues and Change Requests

## 28.1 Open Issues

| Identifier | Issue | Blocks | Party |
| --- | --- | --- | --- |
| SAD-OI-04 | Hosting and the second site | Launch | Product Owner |
| SAD-OI-05 | The actual measurement server | Launch | Product Owner |
| SAD-OI-06 | The AI provider and its cost | Launch | Product Owner |
| SAD-OI-07 | The Google outage emergency path | No | Product Owner |
| SAD-OI-08 | The minimum Android version and category C | Start of implementation | Team and Product Owner |
| SAD-OI-09 | Offline parameters (16.2) | Launch | Product Owner and the university |
| SAD-OI-10 | Play Integrity | No | Product Owner |
| SAD-OI-11 | An email registered with more than one university | No | Product Owner |
| SAD-OI-13 | Signing of the BRD — closed 2026-12-18 (BRD signed 2026-09-28) | — | Product Owner |
| SAD-OI-14 | The default value of conditional_sitting | Start of implementation | Product Owner and the university |
| SAD-OI-15 | The proctor quorum | Launch | The university |
| SAD-OI-16 | The grievance deadline | Launch | Product Owner |
| SAD-OI-17 | Funding for institutional devices | No | Product Owner |
| SAD-OI-18 | The single server (DR-01) | Launch | Product Owner |
| SAD-OI-19 | Team readiness — closed 2026-12-18 (owner written confirmation) | — | Product Owner |
| SAD-OI-20 | Chat between students | No | Product Owner |
| SAD-OI-21 | Automated grading acceptance limits | Launch | Product Owner |
| SAD-OI-22 | The match threshold in difficulty distribution (AC-014) | Launch | Product Owner |
| SAD-OI-23 | The storage product and the WORM alternative — still open for production/WORM validation (2026-12-19: SeaweedFS primary candidate and PF development/test container; Ceph RGW production WORM fallback; Garage not chosen) | Launch | Team and Product Owner |
| SAD-OI-24 | The distribution channel and developer verification | Launch | Product Owner |
| SAD-OI-25 | Interpretation of FR-EXM-042 | Launch | Product Owner |
| SAD-OI-26 | The CI platform and the image registry | Launch | Product Owner |

Numbering notes: SAD-OI-01 and SAD-OI-02 are unused, SAD-OI-03 is closed, and SAD-OI-12 is cancelled by CR-01. SAD-OI-13 and SAD-OI-19 were closed on 2026-12-18; their rows are retained above for traceability.

## 28.2 Requests

| Request | Content | Status |
| --- | --- | --- |
| CR-01 | Splitting the backend into more than one binary | Withdrawn |
| CR-02 | Withdrawing MinIO and KES from item 12a | Signed 2026-12-19 (Path A: SeaweedFS adopted as PF development/test container and primary SAD-OI-23 candidate; Ceph RGW production WORM fallback; Garage not chosen) |

## 28.3 The Change Request Mechanism

A change request goes through the following steps: submitting it with its justifications and impact, then the Product Owner's signature, then updating 0.6 and the affected sections.


---

# Section 29: Traceability Matrix

| Group | Sections |
| --- | --- |
| FR-AUTH | 15.1, 6.3.1 |
| FR-OWN | 25.2, 12.2 |
| FR-ADM | 6.3.2, 8 |
| FR-FAC | 18.6 |
| FR-ATT | 16.3 |
| FR-EXM | 18.2, 16.2, 28.1 |
| FR-PRC | 9.3, 9.4 |
| FR-PAY | 18.5, 12.8 |
| FR-CHT and FR-CHA | 18.6 |
| FR-FIL | 18.7 |
| FR-LEC | 18.6, 10.2 |
| FR-DSH | 12.6 |
| FR-NOT | 18.8, 12.5 |
| FR-SET | 6.2 |
| NFR-PERF | 22.1 |
| NFR-AVL | 21 |
| NFR-SEC | 15, 25 |
| NFR-USE | 8, 9 |
| NFR-SCL | 13, 24.1 |
| NFR-PLT | 1.4 |

The detailed matrix for each requirement is generated by the check-trace tool from code and test tags.


---

# Section 30: Shared Concepts

| Item | Concept |
| --- | --- |
| 30.1 | Errors (11.1) |
| 30.2 | Time: UTC, the monotonic clock, and server_time_offset |
| 30.3 | Arabic and RTL |
| 30.4 | Correlation-ID |
| 30.5 | Settings and flags per module and per tenant |
| 30.6 | Document consistency check (check-doc) |

The document consistency check fails on: an undefined identifier, an identifier defined twice, an issue or gate absent from 0.6, a difference between 0.6 and 28, or a difference in the version number between the file name and the body.

Appendices


---

# Appendix A: Glossary

| Term | Definition |
| --- | --- |
| Kernel | Module 16, responsible for routing and coordination |
| Outbox/Inbox | A guarantee of publishing and consumption without loss or duplication |
| log_seq | The log ordering |
| Fencing epoch | A number by which the old writer is rejected |
| DPoP | Binding the token to the device key (RFC 9449) |
| Hall code and closing code | 16.2 |
| PROVISIONALLY_CLOSED | An offline paper awaiting verification |
| ELIGIBILITY_PENDING | Conditional sitting |
| Lock Task | 9.3 |
| ums_native | The native capabilities package |


---

# Appendix B: Version 3.1 Log

Items X-01 to X-42 are merged into this version, and are tracked through the sections mentioned in each item and Appendix E. And items R-01 to R-38 and W-01 to W-32 are resolved.


---

# Appendix C: Version 2.0 Items

Item V-33 is corrupted, and the texts of V-34 to V-41 are missing.


---

# Appendix D: Licenses and Component Health

- A semi-annual review of every core component: maintenance status, license, and alternative.
- MinIO is withdrawn (CR-02 signed 2026-12-19).
| Component | License | Note |
| --- | --- | --- |
| PostgreSQL | PostgreSQL License | — |
| PgBouncer | ISC | — |
| Patroni and pgBackRest | MIT | — |
| Valkey | BSD-3-Clause | An open alternative after Redis changed its license |
| OpenBao | MPL-2.0 | An open alternative to Vault |
| Nginx | BSD-2-Clause | — |
| ClamAV | GPL-2.0 | Runs as a separate process |
| libvips | LGPL-2.1 | Dynamic linking or a separate process |
| 7-Zip (7zz) | LGPL with the unRAR restriction | A separate process |
| Typst | Apache-2.0 | — |
| Grafana, Loki, and Tempo | AGPL-3.0 | Internal use without modification. And legal review |
| Prometheus | Apache-2.0 | — |
| Flutter, React, and Rust crates | BSD, MIT, and Apache | cargo-deny for the license policy |
| Storage candidates: SeaweedFS (primary candidate and PF development/test), Ceph RGW (production WORM fallback), Garage (not chosen) | Apache-2.0, LGPL, AGPL-3.0 respectively | 2026-12-19 owner decision in SAD-OI-23; Garage lacks bucket versioning and Object Lock |
| MinIO | AGPL-3.0 | Withdrawn (CR-02 signed 2026-12-19): the community project is archived |


---

# Appendix E: Mapping

| Section number in 3.1 | Its number in 3.2 |
| --- | --- |
| 6.4 | 7.1 |
| 6.6 | 10 |
| 7 | 7.4 and 11.1 |
| 8 | 11.3 to 11.5 |
| 9 | 12 |
| 10 | 13 |
| 11 | 14 |
| 12 and 13 | 17 |
| 14 | 15 |
| 15 | 8 |
| 16 | 9 and 16 |
| 17 to 20 | 18 |
| 21 | 19 and 21 |
| 22 and 34 | 24 |
| 23 | 22 |
| 24 | 3.4 |
| 25 | 10.9 |
| 26 | 26 |
| 27 | 27 |
| 28 and 29 | 28 |
| 30 | 29 |
| 31 and 32 | 25 |
| 33 | 23 |
| 35 | 30 |
| 36 and 37 | 24.3 and 24.4 |

Conformance with arc42 and ISO/IEC/IEEE 42010:

- Stakeholders in 0.1.
- Concerns in 2.
- Viewpoints in sections 4, 5, 7, 12, and 19.
- Decisions in 26.


---

# Appendix F: References

| Reference | Link |
| --- | --- |
| Cargo Workspaces | Source |
| Flutter Architecture | Source |
| Drift Encryption | Source |
| Google Play target SDK | Source |
| Android Developer Verification 2027 | Source |
| Lock Task Mode | Source |
| Keystore Import | Source |
| PgBouncer Config | Source |
| OpenAPI 3.1 | Source |
| Bulletproof React | Source |
| MinIO Archive | Source |

Adopted standards: RFC 9449, RFC 9457, RFC 8594, RFC 8949, ISO/IEC/IEEE 42010, arc42, and C4.

### Approval

| Role | Name | Signature | Date |
| --- | --- | --- | --- |
| Product Owner | Ramez | cyborg1101 | 2026-12-12 |
| The Architect | Ramez | cyborg1101 | 2026-12-12 |

End of the document SAD_v3.2.md.

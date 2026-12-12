# M5 Exit Audit — Contracts & Vectors

**Date:** 2026-12-06 · **Scope:** CON-01..CON-04 (M5) · **Rule:** every claim below is
backed by a command that was actually run; anything unrun is marked as such.

---

## 0. Session-state correction (read this first)

The audit began on the assumption that M5 was present in the working tree. It was not.
The repository was measured, not assumed:

| Measurement | Value |
| --- | --- |
| Branch | `main` |
| HEAD at session start | `d43d2cb` — 67 commits |
| `origin/main` | `7b5ff9b` — 78 commits, containing all of M5 |
| Relation | `d43d2cb` is a **strict ancestor** of `7b5ff9b` |
| Local-unique commits | **zero** |
| Working tree | clean |

M5 lived only on the remote. Auditing it in place was impossible, and the two available
options were a force-move or a fast-forward. Because the local commit was an ancestor and
carried **no unique commit**, `git merge --ff-only origin/main` was the only operation
that could expose M5 without discarding anything. No reset, no rebase, no amend, no
history rewrite, no force. `d43d2cb` remains in history as an ancestor of the new HEAD.

Result: HEAD `7b5ff9b`, 0 ahead / 0 behind `origin/main`, tree clean.

---

## 1. Disk cleanup

Inspection preceded every deletion, and each candidate was proven redundant first.

| Path | Size | Evidence | Action |
| --- | --- | --- | --- |
| `/tmp/webapp_1796411124.tar.gz` | 288,065,747 B | Dec-4 working-tree snapshot; every commit it contains is an ancestor of `origin/main` | **deleted** |
| `/tmp/webapp_1796411254.tar.gz` | 223,948,800 B | same | **deleted** |
| `/home/user/backups/ucs-project-reconciled-20261205-v2.bundle` | 27,543,338 B | all 6 refs → `merge-base --is-ancestor` **true** vs `origin/main` | **deleted** |
| `/home/user/webapp-phase0-2026-12-04.bundle` | 1,162,516 B | all 4 refs → ancestor of `origin/main` | **deleted** |
| `/home/user/backups/ucs-project-full-20261205T171026Z.bundle` | 1,247,086 B | protected by standing instruction | **kept untouched** |

**Reclaimed:** ≈ 540.7 MB (512.0 MB from `/tmp`, 28.7 MB from the repo tree).
`/tmp` went from 100 % full to 1 % used, which is also what had been silently breaking
file writes earlier in the session.

The one bundle that remains is the original, preserved byte-for-byte.

---

## 2. R-M5-01 — `aggregate_seq` vs the Envelope vs §17.5 E-09  ✅ RESOLVED (evidence-based)

This was recorded in M5 as an "open tension": the envelope excludes `aggregate_seq` while
SAD §17.5 E-09 depends on it. Reading the authoritative text resolves it without any new
decision.

**Evidence, in order:**

1. **§17.3 (the envelope, verbatim):** *"The Envelope carries the fields: `event_id`,
   `event_type`, `schema_version`, `tenant_id`, `occurred_at`, `correlation_id`,
   `producer`, and `payload`."* — eight fields, no aggregate fields.
2. **§17.2:** *"Event ordering is by `log_seq`."* Ordering therefore does **not** come
   from the envelope at all.
3. **Appendix A:** *"`log_seq` — The log ordering."* `log_seq` is assigned by the log at
   append time; no producer can know it when it builds the envelope. It is structurally a
   **column**, never a wire field.
4. **Legacy proof of the same split:** in `legacy/ts-kernel/db/migrations/0006_messaging.sql`
   both `log_seq` and `aggregate_seq` are **columns** of `messaging.event_log`, and
   `legacy/.../messaging/src/envelope.ts` contains **no** `log_seq` field. The legacy
   design already treated these as log-side.
5. **§17.4 G3** ("Ordering per aggregate") and **§17.5 E-09** ("`aggregate_seq` ahead →
   halting until the missing one arrives") are therefore **consumer gap-detection over a
   log column** — they constrain `messaging.event_log`, not the envelope.

**Verdict:** there is no contradiction. The envelope correctly carries only the eight
§17.3 fields. `aggregate_seq` belongs to `messaging.event_log` as a column, where it
supports G3 and makes E-09 testable. What the legacy implementation did *wrong* was put
`aggregate_type` / `aggregate_id` / `aggregate_seq` **on the wire** in the Zod envelope;
that is exactly what CON-02 declined to carry forward, and it was right to.

**Consequence:** the annotation in `contracts/events/envelope.schema.json` has been
corrected from "recorded open tension" to this resolution. **No envelope change is
required.** The obligation moves to the DB layer (`messaging.event_log` must expose
`aggregate_seq` for G3/E-09), which is a Phase-1 event-store deliverable, not an M5
contract artefact. This is recorded as **R-M5-01 → resolved**, carried forward as
**D-01** (event-log column) below.

---

## 3. DEC-09 — envelope fields: can it be finalized?  ❌ NOT without owner sign-off

DEC-09's working value is "per SAD §17.3", and the implementation matches that value
exactly and is test-covered. But **formal closure is an owner act**, and the decisions log
shows that only DEC-01, DEC-02, DEC-04 and DEC-17 were closed by delegation — DEC-08,
DEC-09, DEC-10 and DEC-13 remain `PENDING-CONFIRM`.

Status kept at `PENDING-CONFIRM`. What changed is that the *blocking uncertainty* behind
it is gone: §17.3 is now implemented, verified, and free of the R-M5-01 contradiction, so
DEC-09 has nothing left to resolve except the signature. Recommendation to the owner:
confirm DEC-09 with "§17.3's eight fields" as the value.

---

## 4. DEC-08 — public-ID MAC: what is and is not guaranteed

Three sources disagree, and none of them may be silently picked:

| Aspect | SAD §12.3 AC-039 | Legacy v2 |
| --- | --- | --- |
| MAC width | 8 bytes (`hmac8`) | 16 bytes |
| MAC encoding | base32/hex within the id | `base64url` |
| MAC input | `tenant_id ‖ id` | `v2:{tenantCode}:{uuid}` |

DEC-08 is still `PENDING-CONFIRM`, so the vectors assert **only the parts that are not in
dispute** — the `tenantCode` prefix and `base32(UUIDv7)` — plus four canonicality refusals.
**No MAC is asserted, and no cryptographic guarantee is claimed anywhere.** The MAC vectors
stay `implemented: false` behind `blocked_by: DEC-08`. Anything stronger would be a claim
about untested cryptography.

What DEC-08 must settle, for M6+/Phase 1: width (8 vs 16), encoding, and input string.
Until then `ums-public-id` must not ship a MAC implementation.

---

## 5. CON-01 Dart leg — explicitly deferred, with a concrete future gate

The Dart/Flutter SDK is absent and installing it was deliberately **not** attempted
(spend is not justified and the toolchain is heavy). Recorded state:

- **TypeScript: PASS** — `@hey-api/openapi-ts` 0.99.0 generated a 4-file client from
  `contracts/openapi/api-v1.json`, and `types.gen.ts` contains all eight envelope fields.
- **Dart: NOT VERIFIED** — never run. Nothing about Dart is claimed.
- `tools/codegen/gen-client.sh --lang dart` **exits 47** rather than pretending.

**Future verification requirement (verbatim, so it cannot be quietly dropped):**
> On a machine with the Dart SDK installed, run
> `tools/codegen/gen-client.sh --lang dart` against all three snapshots
> (`api-v1`, `bff-v1`, `sync-v1`), require exit 0 for each, record the generator and
> version (currently `@openapitools/openapi-generator-cli` / `dart-dio`), and paste the
> generated file list into `docs/where_we_are/others/engineering_records/spikes/SP-08.md` §4, replacing the
> "NOT VERIFIED" line. Until that evidence exists, CON-01 is **open for mobile** and
> MOB-01/MOB-03 remain blocked.

---

## 6. Gate results — actual commands, actual exit codes

Run from `/home/user/webapp/server` with `CARGO_TARGET_DIR=/home/user/cargo-target`.

| Command | Exit | Result |
| --- | --- | --- |
| `cargo test --workspace --offline` | **0** | **50 passed, 0 failed** (whole workspace, all crates + doc-tests) |
| `cargo xtask check-contracts` | **0** | PASS — 0 violations, 8 envelope fields, 16 producers |
| `cargo xtask vectors` | **0** | PASS — 4 implemented, 41 cases, 0 failed |
| `cargo xtask gen` | **0** | PASS — 7 artefacts match |
| `cargo test -p xtask` | **0** | 44 passed |
| `cargo xtask check-arch` | 0 | PASS |
| `cargo xtask check-pools` | 0 | PASS |
| `cargo xtask migrate` | 0 | validation clean |
| `cargo xtask check-sql` | **43** | 22 × `SQL-SECDEF-POLICY-UNDECIDED` — **DEC-13 open, by design** |
| `cargo xtask check-doc` | **45** | 98 violations — **pre-existing** (state at M5; superseded by DOC-03, see below) |
| `cargo xtask check-trace` | **46** | `docs/what_to_build/SAD/sad-0.8-status.md` missing — **DOC-05, pre-existing** |

**`cargo test --workspace` was run for the first time this session** and is green. It had
been recorded as never-run in the M5 report; that gap is now closed.

### Are the three red gates M5 regressions? No — proven, not asserted

- `git diff --name-only 6a1c353..HEAD | grep -c '^db/'` → **0**. M5 changed no `db/` path,
  so `check-sql`'s inputs are untouched. The 22 hits are `SECURITY DEFINER` functions whose
  `search_path` policy `xtask/sql-policy.toml` deliberately marks `UNDECIDED` while DEC-13
  is open — the gate is *refusing to choose*, which is its design.
- `git log -1 -- docs/what_to_build/SAD/SAD_v3.2.md` → `0258e97` (2026-12-04), i.e. the SAD
  predates M5 and M5 never edited it. The 98 `check-doc` violations are SD-02's known
  §0.6-vs-§26/§28 inconsistency, which at the time of this audit gated on **DEC-15**
  (since closed — see §8 and DOC-03 in the Phase 0 execution log §20).
- `check-trace` requires `docs/what_to_build/SAD/sad-0.8-status.md`, the DOC-05 deliverable. Its
  absence is a missing M7 deliverable, not an M5 defect.

**None of the three was weakened, waived, or suppressed.** They stay red, on the record.

---

## 7. Clean database rebuild

**Not performed.** A PostgreSQL 17 server is reachable (`pg_isready` → accepting
connections) and the migration set is 7 files, so a rebuild is technically possible, but:

- the user's instruction was to rebuild **only if safe**, and the existing cluster is the
  only populated instance available; dropping it would destroy state that M4's DB-05..07
  evidence depends on;
- `db/migrations` is a Phase-1 event-store surface still gated by open decisions.

`cargo xtask migrate` (validation-only, no `--apply`) passes at exit 0, which is the safe
half of the check. A destructive rebuild is deferred to a session that can first snapshot
the cluster.

---

## 8. Open items carried forward

| ID | Item | Owner / when |
| --- | --- | --- |
| **D-01** | `messaging.event_log` must carry `aggregate_seq` (and `log_seq`) as columns to satisfy G3 / E-09 | Phase 1 event store |
| DEC-09 | Envelope fields — implementation done, awaiting owner confirmation | Owner |
| DEC-08 | public-ID MAC width/encoding/input — no MAC shipped until decided | Owner |
| DEC-13 | `SECURITY DEFINER` `search_path` — keeps `check-sql` at 43 | Owner |
| ~~DEC-15~~ | ~~SAD §0.6 inconsistency — keeps `check-doc` at 45~~ **Closed 2026-12-09** — approved for the recorded-allowlist option; `check-doc` now passes with 15 recorded SD-02 exceptions (DOC-03) | — |
| DOC-05 | `sad-0.8-status.md` — keeps `check-trace` at 46 | M7 |
| CON-01 | Dart leg unverified (see §5) | M6/MOB with SDK |

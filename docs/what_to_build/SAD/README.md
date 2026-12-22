# `SAD/` — System Architecture Document

## Authority

- **Binding target architecture:** `SAD_v3.2.md`
- **Document status:** `Version 3.2, Approved` — read from the document's own control
  block (§0.1). Moving the file did not approve it, and no index here claims it is approved.
- **Supersedes:** SAD v3.1 (per §0.2 of the document itself).
- **Approving authority:** Product Owner.

## Contents

| Path | Document | Status |
|---|---|---|
| `SAD_v3.2.md` | Full target architecture: repository layout, contracts, migrations, security, CI/CD, ADR register (§26), issue register (§28) | Approved |
| `sad-0.8-status.md` | DOC-05 actual-status matrix for the eight §0.8 components (status, path, evidence), validated by `cargo xtask check-trace` | Supporting status record |
| `historical/SAD_v2-1.md` | SAD v2.1 (the earlier binding architecture) | **Superseded / historical only** |
| `resources/UCS_305_Functions_Layer_Classification.md` | Function-to-layer classification used to test module boundaries | Supporting analysis |
| `resources/UCS_All_Functions_By_Module.md` | Exhaustive function list by module, the module-ownership reference | Supporting analysis |

## The one rule that matters here

`SAD_v2-1.md` is **not** binding. The accepted plans and the MVP plan carry a BAS-03 authority notice
saying so, and this folder enforces it by location:

- v3.2 sits at the top of `SAD/`.
- v2.1 sits in `historical/` and is labelled superseded by this README. Its **body was not edited** —
  it still describes what was believed at the time, which is exactly what a historical record must do.

Do not cite v2.1 as a current source, and do not silently delete it: it is the provenance of earlier
decisions and of the "what changed and why" chain that v3.2 summarises in §0.2 and §0.7.

## SAD-owned sub-registers

Two registers live *inside* the SAD and are indexed outside it, without any content being copied:

| SAD section | What it owns | External index |
|---|---|---|
| §26.1 / §26.2 | Architecture decision texts, statuses and ADR numbering | `../../how_to_build/policies/adr-process.md`, written ADRs in `../../where_we_are/others/decisions/adr/` |
| §10.2 (`docs/how_to_build/policies/runbook-index.md/`) | The seven named operating guides | `../../how_to_build/policies/runbook-index.md` |
| §28 / §0.6 | Open issue and change-request register | Project issue status lives in `../../where_we_are/remediation/MASTER_REMEDIATION_TRACKER.md` |

An index records what the SAD states. It never creates, weakens or reinterprets a decision or a
status.

## Known, declared SAD defects

`cargo xtask check-doc` passes with 0 unrecorded violations and the 15 recorded allowlist exceptions
(`server/xtask/doc-allowlist.txt`, DEC-15/SD-02); a green gate means "no unrecorded finding", not "the
SAD is consistent". The SAD's own declared findings (SAD §30.6) remain:

- §0.6 omits identifiers that §22.4, §26 and §28 cite. This is recorded as **SD-02** and handled by
  DEC-15's *recorded allowlist* (`server/xtask/doc-allowlist.txt`), which prints every exception it
  applies. A green gate therefore means "no **unrecorded** finding", not "the SAD is consistent".
- Several ADR ids (§26) carry no content, and ADR-13/14/18/19/26/27 are consumed with content
  "to be completed" — owned by the SAD, not by any index.

These are pre-existing and are not repaired here: fixing the SAD is an architecture change requiring
the owner, and this reorganization is documentation-path-only.

## Changing the SAD

1. The SAD is version-numbered in the file name; the name must match the body (§0.1, checked by CI
   stage 8). A new version is a new file, not a silent edit of this one.
2. A status change (e.g. Draft → Approved) is the Product Owner's act. Record the decision in
   `../../where_we_are/others/decisions/phase0-decisions-log.md` or the owner decision record, and update
   the document's own control block — not a README.
3. A decision recorded in §26.1 is implemented as an ADR file per §26.2; see
   `../../how_to_build/policies/adr-process.md`.

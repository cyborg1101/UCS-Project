# `BRD/` — Business Requirements Document and its sources

## Authority

- **Canonical document:** `BRD.md` — Business Requirements Document, version 1.0.
- **Document status:** `مسودة للاعتماد (Draft for Approval)`. The signature date in §0.1 is
  "determined at ratification", so the document is **not** approved. This folder does not change
  that, and no index in this tree may describe it as approved.
- **Language:** Arabic (technical terms in English in parentheses), per the document's own control
  block.

## Provenance

`BRD.md` was built by extracting and reorganising four earlier functional documents, which it names
as official annexes (`REF-A`..`REF-D`) in §0.2:

| Code | Source document | Role |
|---|---|---|
| REF-A | Admin interfaces end-to-end (v3 lineage) | Main and sub-administrator |
| REF-B | Update document: authentication + settings + notification map | All roles |
| REF-C | Lecturer role tasks and functions (v2 lineage) | Lecturer |
| REF-D | Student role tasks and functions (v2 lineage) | Student |

The original files are kept, unedited, under `resources/`.

## Resource archive

`resources/source-md/` and `resources/source-txt/` hold the original requirement sources as they were
received. They are **source material with provenance, not authoritative text**: where a resource and
`BRD.md` disagree, `BRD.md` governs, and the disagreement is a finding to record rather than a licence
to edit the resource.

| File | Variant | Note |
|---|---|---|
| `source-md/General Features.md` | Base (canonical) | Byte-identical to the deleted `TXT/General Features.txt` |
| `source-md/General Features v2.md` | v2 (canonical) | Byte-identical to the deleted `TXT/General Features v2.txt` |
| `source-txt/Admin_Features_V1.txt` | v1 | CRLF line endings (preserved as received) |
| `source-md/Admin Features v2.md` | v2 | Different content from v3 |
| `source-md/Admin Features v3.md` + `source-txt/Admin Features v3.txt` | v3 | MD/TXT differ by 5 bytes — **both retained** |
| `source-txt/Lecturer_Features_V1.txt` | v1 | CRLF line endings (preserved as received) |
| `source-md/LecturerFeatures v2.md` | v2 (spacing variant of the name) | Differs from `Lecturer Features v2.md` |
| `source-md/Lecturer Features v2.md` + `source-txt/Lecturer Features v2.txt` | v2 | MD/TXT differ by 5 bytes — **both retained** |
| `source-txt/Studant Features V1.txt` | v1 (filename spelling as received) | Preserved, spelling not corrected |
| `source-md/Student Features v2.md` + `source-txt/Student Features V2.txt` | v2 | Content differs substantially — **both retained** |
| `source-md/Student Features V2.5.md` | v2.5 | Newer than v2; relationship to BRD not yet reconciled |
| `source-txt/Notification system v1.txt` | v1 | Feeds REF-B (notification map) |

### Duplicate deletion (recorded)

Two files were deleted as **byte-identical** duplicates of a retained Markdown copy, after a
repository-wide reference scan found no reference to either path:

| Deleted path | SHA-256 | Identical to |
|---|---|---|
| `docs/BRD Document/Resources/TXT/General Features.txt` | `9b53566303178f7c643b64e3423564146db9f6052ea138a00d51027a79ddf1e5` | `resources/source-md/General Features.md` |
| `docs/BRD Document/Resources/TXT/General Features v2.txt` | `37ed3d30db8f1a26e0f2708603c88c4e44a4a917ab5a580084add88d11bb573e` | `resources/source-md/General Features v2.md` |

Markdown was chosen as canonical because it is the richer representation and no provenance evidence
made TXT the original. Nothing else was deleted: every MD/TXT pair that differs in content was
retained in both forms.

## Open provenance questions (owner)

1. **Which MD or TXT file is the authoritative provenance source where they differ** (Admin v3,
   Lecturer v2, Student v2)? Both forms are kept until this is decided; no reconciliation was
   invented.
2. **Is `Student Features V2.5.md`** a later revision of REF-D that `BRD.md` should reflect, or a
   separate working note?
3. **Do the v1 sources** (`Admin_Features_V1.txt`, `Lecturer_Features_V1.txt`,
   `Studant Features V1.txt`, `Notification system v1.txt`) hold any requirement or citation not
   already represented in `BRD.md`? They are retained as history until an owner says otherwise.

Nothing here is a deletion candidate on the grounds of age, overlap or inconvenient format.

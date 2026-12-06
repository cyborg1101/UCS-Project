# android/ — the Android shell (no business code)

**Owner task:** MOB-01. **Status:** declared, not built.

Nothing in this directory is compiled by any tool available here, and nothing in it
contains business logic. It exists so the layout MOB-01 requires is present and so the
DR-M1 path rule has a real subject: **Kotlin or Java may live only inside
`packages/ums_native/`** (SAD §10.5 DR-M1, §10.6).

## `minSdk` — provisional, and explicitly NOT a decision

`SAD-OI-08` ("Minimum Android version and category C policy") is **Open** (SAD §28 table,
§22 row 2270), so no authoritative `minSdk` exists yet. The working value recorded here is:

```
minSdk = 28  (Android 9)
```

The only evidence in the sources for that floor is SAD §14: *"Secure key import into the
Keystore is available from Android 9 (API 28)"*, and the database-key requirement in §14
depends on that Keystore capability. That makes 28 a **defensible provisional floor, not a
confirmed one** — category C devices and the actual product floor are still open.

When SAD-OI-08 is closed, this value is replaced and the change is recorded against it.
Until then, no build asserts this number: nothing here runs Gradle.

## What is deliberately absent

- No Kotlin, no Java, no Gradle build that pretends to compile. A build file that cannot
  build in this environment would be a fabricated artefact (MP-03).
- No sqlite3mc or Drift hooks: SP-05 is not resolved and NI-11 forbids adding them.
- No `AndroidManifest.xml` claiming capabilities the project has not decided.

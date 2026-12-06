# mobile/

Flutter application and the Dart pub workspace.

**Owner task:** MOB-01..MOB-03 (M6). **Status:** structure implemented; **Dart/Flutter
verification is NOT done** — the SDK is absent from this environment.

## What exists

| Path | Role |
| --- | --- |
| `pubspec.yaml` | Dart pub workspace root listing the four members. |
| `app/` | The Flutter app. `lib/main.dart` builds a start-page model: no feature, no data. |
| `packages/ums_core` | `Money` and `Timestamp`, held as their wire strings so they never become `double`. |
| `packages/ums_api` | The two allowed endpoint families (`/bff`, `/sync`) and nothing else. |
| `packages/ums_native` | The only place Kotlin is allowed (DR-M1). |
| `android/` | README only — no business code, no Gradle build. |
| `fixtures/` | One violating fixture per DR-M rule, plus a clean control. |

## What is NOT verified — stated plainly

`dart pub get` and `flutter analyze` were **not run**, because `dart` and `flutter` are
absent. **No claim is made that the Dart code analyses cleanly.** EC-22 requires
"`mobile/` analyses", so EC-22 is **not met** on that half; only the DR-M half is met.

To close it, on a machine with the SDK:

```bash
cd mobile
dart pub get
flutter analyze          # must exit 0
node ../tools/dev/check-mobile.mjs
```

## DR-M1..M3 (SAD §10.5)

Dart's analyser has no cross-package boundary rule, and the SDK is missing here, so the
rules are enforced as a Node path/text check that always runs:
`tools/dev/check-mobile.mjs`.

- **DR-M1** Kotlin or Java outside `packages/ums_native` is prohibited
- **DR-M2** a feature does not import another feature
- **DR-M3** the client contains only `/bff` and `/sync`

```bash
node tools/dev/check-mobile.mjs
# check-mobile: PASS (real tree clean, 4/4 fixtures as predicted)
```

## `minSdk` — provisional, not a decision

`SAD-OI-08` is **Open**, so there is no authoritative minimum. The working value is
`28` (Android 9), sourced only from SAD §14 ("secure key import into the Keystore is
available from Android 9"). It is declared as provisional in `android/README.md` and no
build asserts it.

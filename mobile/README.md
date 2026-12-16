# mobile/

Flutter application and the Dart pub workspace.

**Owner task:** MOB-01..MOB-03 (M6). **Status:** structure implemented and analysed by
pinned Flutter 3.50.3 / Dart 3.14.3 in Nightly `49907982584`: `flutter pub get` and
`flutter analyze` returned `No issues found!` (`analyzed=true`). DR-M1..M3 fixtures pass 4/4.
This is analysis of the Phase 0 structure only; no feature, request, or build artifact is claimed.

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

## Verification

Run on a machine with the pinned SDK (Nightly does this automatically):

```bash
cd mobile
flutter pub get
flutter analyze          # No issues found! (verified in Nightly 49907982584)
node ../tools/dev/check-mobile.mjs
```

The local development environment used for Phase 0 initially lacked the SDK; the
pinned Flutter action in Nightly now performs the analysis and fails the job on any issue.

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

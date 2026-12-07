#!/usr/bin/env bash
# Flutter static analysis (EC-22's "is analysed" half; plan MOB-01 / CI-01, CI-02).
#
# EC-22 requires mobile/ to be ANALYSED and the DR-M1..M3 rules enforced. The
# rules run on Node and always execute (tools/dev/check-mobile.mjs). The analyser
# needs the Dart/Flutter SDK, which this environment does not have.
#
# Contract, deliberately strict about what counts as a pass:
#   * SDK present  -> run `flutter pub get` then `flutter analyze`; their real
#                     exit code is this script's exit code. A failure fails CI.
#   * SDK absent  -> print an explicit SKIP, write it to the job summary, and
#                     exit 0 *while emitting analyzed=false* so no caller and no
#                     report can read this as "analysis passed".
#
# Exit codes: 0 = analysed clean, or explicitly skipped (check `analyzed`).
#             non-zero = analysis ran and failed, or the SDK is broken.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT="${GITHUB_OUTPUT:-}"
SUMMARY="${GITHUB_STEP_SUMMARY:-}"

# Only write step outputs when Actions gives us a real file. Appending to
# /dev/stdout is not portable (it fails where stdout is a tty), so locally the
# value is simply printed instead.
record() {
  if [ -n "${OUT}" ] && [ -w "${OUT}" ]; then
    printf 'analyzed=%s\n' "$1" >> "${OUT}"
  else
    printf 'analyzed=%s\n' "$1"
  fi
}

note() {
  printf '%s\n' "$*"
  [ -n "${SUMMARY}" ] && printf '%s\n' "$*" >> "${SUMMARY}"
  return 0
}

if ! command -v flutter >/dev/null 2>&1; then
  echo "flutter analyze: SKIPPED (Flutter/Dart SDK absent in this environment)"
  record false
  note "### Flutter analysis: SKIPPED — not passed"
  note ""
  note "The Dart/Flutter SDK is not installed, so \`flutter pub get\` and"
  note "\`flutter analyze\` did not run. **EC-22's analysis half is UNVERIFIED**,"
  note "not satisfied. The DR-M1..M3 dependency rules did run (Node)."
  note ""
  note "To close this: install the SDK (DEC-17 fixes the version), then the same"
  note "step runs the analyser and a failure fails the build."
  exit 0
fi

echo "flutter $(flutter --version 2>/dev/null | head -1)"
cd "${ROOT}/mobile" || exit 1

echo "== flutter pub get =="
flutter pub get
pub_rc=$?
if [ "${pub_rc}" -ne 0 ]; then
  echo "flutter pub get failed (exit ${pub_rc})" >&2
  record false
  exit "${pub_rc}"
fi

echo "== flutter analyze =="
flutter analyze
analyze_rc=$?
if [ "${analyze_rc}" -ne 0 ]; then
  echo "flutter analyze failed (exit ${analyze_rc})" >&2
  record true
  note "### Flutter analysis: FAILED (exit ${analyze_rc})"
  exit "${analyze_rc}"
fi

record true
note "### Flutter analysis: PASSED (exit 0)"
echo "flutter analyze: PASS"

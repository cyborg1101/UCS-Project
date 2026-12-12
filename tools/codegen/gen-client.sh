#!/usr/bin/env bash
# CON-01 / SP-08 — generate a client from the checked-in OpenAPI 3.1 snapshots.
#
# The generator is a spike-selected tool, not part of the workspace build: it
# emits TypeScript (or Dart), while `cargo xtask gen` emits the Rust/OpenAPI
# snapshots this script consumes. See docs/where_we_are/others/engineering_records/spikes/SP-08.md.
#
# Usage:
#   ./gen-client.sh                    # TypeScript, all snapshots into ./out
#   ./gen-client.sh --lang dart        # Dart (requires the Dart SDK; see SP-08)
#   ./gen-client.sh --spec sync-v1     # one snapshot only
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SPEC_DIR="$REPO_ROOT/contracts/openapi"
OUT_DIR="${OUT_DIR:-$REPO_ROOT/tools/codegen/out}"
LANG="ts"
SPECS=("api-v1" "bff-v1" "sync-v1")

while [ $# -gt 0 ]; do
  case "$1" in
    --lang) LANG="$2"; shift 2 ;;
    --spec) SPECS=("$2"); shift 2 ;;
    --out)  OUT_DIR="$2"; shift 2 ;;
    -h|--help) sed -n '2,12p' "${BASH_SOURCE[0]}"; exit 0 ;;
    *) echo "gen-client: unknown argument '$1'" >&2; exit 64 ;;
  esac
done

# Regenerate the snapshots first so the client can never be built from a stale
# contract. `xtask gen` exits 51 when the tree does not match.
echo "gen-client: refreshing OpenAPI snapshots"
( cd "$REPO_ROOT/server" && cargo xtask gen --write --root "$REPO_ROOT" )

case "$LANG" in
  ts)
    # `typescript` is an undeclared hard peer of @hey-api/openapi-ts 0.99.0; the
    # first spike run crashed without it. Installed explicitly on purpose.
    if ! npx --no-install @hey-api/openapi-ts --version >/dev/null 2>&1; then
      npm install --no-audit --no-fund --no-save @hey-api/openapi-ts@0.99.0 typescript@5
    fi
    for spec in "${SPECS[@]}"; do
      echo "gen-client: ts  $spec -> $OUT_DIR/$spec"
      npx --no-install @hey-api/openapi-ts \
        -i "$SPEC_DIR/$spec.json" \
        -o "$OUT_DIR/$spec" \
        -c @hey-api/client-fetch
    done
    ;;
  dart)
    # NOT VERIFIED on this environment: the Dart SDK is absent. See SP-08 §4.
    if ! command -v dart >/dev/null 2>&1; then
      echo "gen-client: the Dart SDK is not installed; refusing to claim a Dart build" >&2
      exit 47
    fi
    for spec in "${SPECS[@]}"; do
      echo "gen-client: dart $spec -> $OUT_DIR/$spec"
      npx --no-install @openapitools/openapi-generator-cli generate \
        -i "$SPEC_DIR/$spec.json" \
        -g dart-dio \
        -o "$OUT_DIR/$spec"
    done
    ;;
  *)
    echo "gen-client: unsupported --lang '$LANG'" >&2
    exit 64
    ;;
esac

echo "gen-client: done ($LANG)"

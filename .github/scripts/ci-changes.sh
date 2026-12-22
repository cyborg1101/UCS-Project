#!/usr/bin/env bash
# Map the changed paths to the subtrees a run must build (SAD v3.2 §23.2).
#
# §23.2 says three things this file implements literally:
#   * path filters run only the affected parts;
#   * changing contracts/ runs all three parts (Rust, web, mobile);
#   * the full suite runs nightly — so an empty change set here means "run
#     everything", never "run nothing".
#
# Input:  CHANGED_FILES — newline-separated paths, relative to the repository
#         root. Empty (workflow_dispatch, or a push with no usable `before`)
#         means the whole suite.
# Output: `name=value` lines written to GITHUB_OUTPUT, so the workflow can gate
#         each job with `if: needs.changes.outputs.<name> == 'true'`.
#
# Deliberate conservatism: a change to `justfile`, `.github/**` or the root
# formatting files runs everything. Those are the shared coordination layer; a
# silent skip there is how a green pipeline stops meaning anything.
set -euo pipefail

files="${CHANGED_FILES:-}"
out="${GITHUB_OUTPUT:-/dev/stdout}"

rust=false
web=false
mobile=false
database=false
legacy=false

# Empty change set => full suite.
if [ -z "$(printf '%s' "${files}" | tr -d '[:space:]')" ]; then
  rust=true; web=true; mobile=true; database=true; legacy=true
else
  while IFS= read -r path; do
    [ -n "${path}" ] || continue
    case "${path}" in
      justfile|.github/*|.gitattributes|.editorconfig)
        rust=true; web=true; mobile=true; database=true; legacy=true ;;
      # §23.2: a contracts change runs all three build parts.
      contracts/*)
        rust=true; web=true; mobile=true ;;
      server/*|server/Cargo.lock)
        rust=true; database=true ;;
      db/*)
        rust=true; database=true ;;
      tests/fixtures/*)
        rust=true ;;
      tools/*)
        rust=true; web=true; mobile=true ;;
      web/*)
        web=true ;;
      mobile/*)
        mobile=true ;;
      legacy/*)
        legacy=true ;;
      # Agent-environment configuration and its canonical documentation:
      # check:agent-config validates these files and runs in the legacy job.
      .opencode/*|opencode.json|AGENTS.md|docs/how_to_build/*)
        legacy=true ;;
    esac
  done <<< "${files}"
fi

{
  printf 'rust=%s\n' "${rust}"
  printf 'web=%s\n' "${web}"
  printf 'mobile=%s\n' "${mobile}"
  printf 'database=%s\n' "${database}"
  printf 'legacy=%s\n' "${legacy}"
} >> "${out}"

# Readable in the job log (the machine-readable form is GITHUB_OUTPUT).
if [ "${out}" != "/dev/stdout" ]; then
  printf 'ci-changes: rust=%s web=%s mobile=%s database=%s legacy=%s\n' \
    "${rust}" "${web}" "${mobile}" "${database}" "${legacy}"
fi

#!/usr/bin/env bash
# Install `just` reproducibly (SAD v3.2 §10.2 rule 2; plan CI-01).
#
# Why a pinned download instead of `cargo install just`: the latter resolves and
# compiles whatever the registry serves that day, so two runs of the same commit
# can produce different binaries. Here the exact release tarball is fetched and
# its SHA-256 checked before anything is unpacked, so a corrupted or substituted
# artefact fails the job instead of silently executing.
#
# The checksum below is the published value for the musl build, which is static
# and therefore runs on any GitHub-hosted Ubuntu image without glibc surprises:
#   https://github.com/casey/just/releases/download/1.38.0/SHA256SUMS
#
# Overridable for a deliberate upgrade: JUST_VERSION / JUST_SHA256 / JUST_TARGET.
set -euo pipefail

VERSION="${JUST_VERSION:-1.38.0}"
SHA256="${JUST_SHA256:-c803e67fd7b0af01667bd537197bc3df319938eacf9e8d51a441c71d03035bb5}"
TARGET="${JUST_TARGET:-x86_64-unknown-linux-musl}"
DEST="${JUST_DEST:-${HOME}/.local/bin}"
ARCHIVE="just-${VERSION}-${TARGET}.tar.gz"
URL="https://github.com/casey/just/releases/download/${VERSION}/${ARCHIVE}"

tmp="$(mktemp -d)"
trap 'rm -rf "${tmp}"' EXIT

curl -fsSL --retry 3 --proto '=https' -o "${tmp}/${ARCHIVE}" "${URL}"
echo "${SHA256}  ${tmp}/${ARCHIVE}" | sha256sum -c -

tar -xzf "${tmp}/${ARCHIVE}" -C "${tmp}" just
mkdir -p "${DEST}"
install -m 0755 "${tmp}/just" "${DEST}/just"

# Put it on PATH for the remaining steps. GITHUB_PATH is absent outside Actions,
# which is what makes this script runnable locally.
if [ -n "${GITHUB_PATH:-}" ]; then
  printf '%s\n' "${DEST}" >> "${GITHUB_PATH}"
fi

installed="$("${DEST}/just" --version | awk '{print $2}')"
if [ "${installed}" != "${VERSION}" ]; then
  echo "install-just: expected ${VERSION}, got ${installed}" >&2
  exit 1
fi
echo "install-just: just ${installed} (sha256 verified) at ${DEST}/just"

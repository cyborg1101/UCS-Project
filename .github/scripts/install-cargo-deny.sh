#!/usr/bin/env bash
# Install cargo-deny reproducibly (SAD v3.2 §23.1 stage 7; plan CI-02).
#
# A prebuilt binary rather than `cargo install cargo-deny`: the latter compiles
# whatever the registry serves that day, so the same commit can yield different
# tools on different nights. The release tarball is checksum-verified first, so a
# corrupted or substituted artefact fails the job instead of running.
#
# The checksum is the published value for the musl build (static, so it runs on
# any GitHub-hosted Ubuntu image):
#   https://github.com/EmbarkStudios/cargo-deny/releases/download/0.22.3/cargo-deny-0.22.3-x86_64-unknown-linux-musl.tar.gz.sha256
#
# Overridable for a deliberate upgrade: DENY_VERSION / DENY_SHA256.
set -euo pipefail

VERSION="${DENY_VERSION:-0.22.3}"
SHA256="${DENY_SHA256:-f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c}"
TARGET="${DENY_TARGET:-x86_64-unknown-linux-musl}"
DEST="${DENY_DEST:-${HOME}/.local/bin}"
ARCHIVE="cargo-deny-${VERSION}-${TARGET}.tar.gz"
URL="https://github.com/EmbarkStudios/cargo-deny/releases/download/${VERSION}/${ARCHIVE}"

tmp="$(mktemp -d)"
trap 'rm -rf "${tmp}"' EXIT

curl -fsSL --retry 3 --proto '=https' -o "${tmp}/${ARCHIVE}" "${URL}"
echo "${SHA256}  ${tmp}/${ARCHIVE}" | sha256sum -c -

tar -xzf "${tmp}/${ARCHIVE}" -C "${tmp}"
mkdir -p "${DEST}"
install -m 0755 "${tmp}/cargo-deny-${VERSION}-${TARGET}/cargo-deny" "${DEST}/cargo-deny"

if [ -n "${GITHUB_PATH:-}" ]; then
  printf '%s\n' "${DEST}" >> "${GITHUB_PATH}"
fi

installed="$("${DEST}/cargo-deny" --version | awk '{print $2}')"
if [ "${installed}" != "${VERSION}" ]; then
  echo "install-cargo-deny: expected ${VERSION}, got ${installed}" >&2
  exit 1
fi
echo "install-cargo-deny: cargo-deny ${installed} (sha256 verified) at ${DEST}/cargo-deny"

#!/usr/bin/env bash
# Stage 7 supply-chain gate (SAD v3.2 §23.1 stage 7; plan CI-02).
#
# §23.1's success condition is "no critical vulnerability, and no prohibited
# license". CI-02 cleared the three documented blockers (advisories on
# serde_json, unlicensed private workspace crates, wildcard internal path deps),
# so this gate now expects ZERO findings and passes only on a clean
# `cargo deny check`.
#
# Remediation applied in CI-02:
#   * serde_json bumped to 1.0.157 (clears RUSTSEC-2026-0649/0650).
#   * serde/serde_core/serde_derive bumped to 1.0.230 (1.0.229 was yanked).
#   * `[licenses.private] ignore = true` in deny.toml: workspace crates are
#     `publish = false` (proprietary, DEC-14) and never distributed, so only
#     registry dependencies are license-checked.
#   * `version = "0.0.0"` on every internal `ums-*` path dependency, so no
#     dependency is a wildcard.
#
# A future finding is real drift, not accepted debt: a non-zero count exits 79 so
# a new vulnerability, license problem or wildcard is never mistaken for a pass.
#
# Exit codes: 0 only if stage 7 genuinely passes. 79 = drift/failure. 1 = unexpected error.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
REPORT="${SUPPLY_REPORT:-}"

# Baseline is zero findings. Update ONLY with a deliberate, accepted exception;
# otherwise any non-zero value is a real failure.
EXPECT_VULN=0
EXPECT_UNLICENSED=0
EXPECT_WILDCARD=0
EXPECT_RUSTSEC=""

fail=0
say() { printf '%s\n' "$*"; }
emit() { say "$*"; [ -n "${REPORT}" ] && printf '%s\n' "$*" >> "${REPORT}"; return 0; }

emit "# Stage 7 — supply chain"
emit ""
emit "Success condition (SAD §23.1): no critical vulnerability, no prohibited license."
emit ""

# --- 1. Rust: cargo-deny -----------------------------------------------------
emit "## Rust (cargo-deny $(cargo-deny --version 2>/dev/null | awk '{print $2}'))"
emit ""
deny_log="$(mktemp)"
( cd "${ROOT}/server" && cargo deny check ) > "${deny_log}" 2>&1
deny_rc=$?

vuln=$(grep -c '^error\[vulnerability\]' "${deny_log}" || true)
unlicensed=$(grep -c '^error\[unlicensed\]' "${deny_log}" || true)
wildcard=$(grep -c '^error\[wildcard\]' "${deny_log}" || true)
rustsec="$(grep -oE 'RUSTSEC-[0-9]{4}-[0-9]{4}' "${deny_log}" | sort -u | tr '\n' ' ' | sed 's/ $//')"
summary="$(grep -E '^(advisories|bans|licenses|sources)' "${deny_log}" | tail -1)"

emit '```'
emit "cargo deny check -> exit ${deny_rc}"
emit "summary: ${summary:-<none>}"
emit "vulnerabilities: ${vuln}   unlicensed crates: ${unlicensed}   wildcard: ${wildcard}"
emit "advisories: ${rustsec:-<none>}"
emit '```'
emit ""

if [ "${deny_rc}" -eq 0 ]; then
  emit "Rust supply chain: **PASS**."
else
  emit "Rust supply chain: **FAILED** — stage 7 is not compliant."
  emit ""
  emit "The expected baseline is zero findings (cleared in CI-02). Any non-zero"
  emit "count is drift: investigate the finding rather than re-pinning a baseline."
  emit ""
  emit "| metric | expected | actual |"
  emit "|---|---|---|"
  emit "| exit code | 0 | ${deny_rc} |"
  emit "| vulnerabilities | ${EXPECT_VULN} | ${vuln} |"
  emit "| unlicensed | ${EXPECT_UNLICENSED} | ${unlicensed} |"
  emit "| wildcard | ${EXPECT_WILDCARD} | ${wildcard} |"
  emit "| advisories | ${EXPECT_RUSTSEC:-<none>} | ${rustsec:-<none>} |"
  fail=79
fi

# Preserve the full tool output for the artifact — diagnostics must be actionable.
if [ -n "${REPORT}" ]; then
  printf '\n<details><summary>full cargo-deny output</summary>\n\n```\n' >> "${REPORT}"
  cat "${deny_log}" >> "${REPORT}"
  printf '```\n\n</details>\n' >> "${REPORT}"
fi

# --- 2. Web: pnpm audit ------------------------------------------------------
if [ -f "${ROOT}/web/pnpm-lock.yaml" ]; then
  emit ""
  emit "## Web (pnpm audit, high and above)"
  emit ""
  audit_log="$(mktemp)"
  ( cd "${ROOT}/web" && pnpm audit --audit-level=high ) > "${audit_log}" 2>&1
  audit_rc=$?
  emit '```'
  tail -5 "${audit_log}"
  emit "pnpm audit -> exit ${audit_rc}"
  emit '```'
  if [ "${audit_rc}" -eq 0 ]; then
    emit "Web supply chain: **PASS** (no known high-or-above vulnerabilities)."
  else
    emit "Web supply chain: **FAILED** — see the log above."
    [ "${fail}" -eq 0 ] && fail="${audit_rc}"
  fi
  if [ -n "${REPORT}" ]; then
    printf '\n<details><summary>full pnpm audit output</summary>\n\n```\n' >> "${REPORT}"
    cat "${audit_log}" >> "${REPORT}"
    printf '```\n\n</details>\n' >> "${REPORT}"
  fi
fi

# --- 3. Web: licenses --------------------------------------------------------
if [ -f "${ROOT}/web/pnpm-lock.yaml" ]; then
  emit ""
  emit "## Web licenses (pnpm licenses list)"
  emit ""
  lic_log="$(mktemp)"
  ( cd "${ROOT}/web" && pnpm licenses list ) > "${lic_log}" 2>&1
  lic_rc=$?
  if [ "${lic_rc}" -eq 0 ]; then
    emit '```'
    grep -E '^[A-Za-z0-9.+-]+ ' "${lic_log}" | awk '{print $1}' | sort -u | head -20
    emit '```'
    emit "Recorded for review; no allow-list is enforced for JS in Phase 0"
    emit "(the plan's licence allow-list is the Rust one in deny.toml)."
  else
    emit "pnpm licenses list -> exit ${lic_rc} (not enforced; recorded)."
  fi
fi

emit ""
if [ "${fail}" -eq 79 ]; then
  emit "**Stage 7 verdict: FAILED — investigate before re-pinning.**"
elif [ "${fail}" -ne 0 ]; then
  emit "**Stage 7 verdict: FAILED.**"
else
  emit "**Stage 7 verdict: PASS.**"
fi

exit "${fail}"

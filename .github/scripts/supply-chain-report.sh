#!/usr/bin/env bash
# Stage 7 supply-chain gate (SAD v3.2 §23.1 stage 7; plan CI-02).
#
# §23.1's success condition is "no critical vulnerability, and no prohibited
# license". This repository does NOT currently meet it, and this script exists to
# say so precisely rather than to hide it.
#
# Measured baseline (cargo-deny 0.22.3, 2026-12-07, HEAD 635f148):
#   exit 7 — "advisories FAILED, bans FAILED, licenses FAILED, sources ok"
#     2  error[vulnerability]  serde_json 1.0.154
#          RUSTSEC-2026-0649 (RawValue from Map skips JSON validation)
#          RUSTSEC-2026-0650 (Value parsing can overflow stack)
#     49 error[unlicensed]     every workspace crate: server/Cargo.toml sets
#                              publish = false and no `license` field
#     46 error[wildcard]       internal path dependencies vs deny.toml
#                              bans.wildcards = "deny"
#     49 warning[no-license-field], 3 warning[license-not-encountered],
#     7 warning[duplicate]
#
# WHY THIS IS NOT MADE GREEN HERE, and why no manifest is edited:
#   * DEC-14 (project license) is an OPEN Product-Owner decision that blocks only
#     EC-07. Adding `license` to ~49 manifests would pre-empt it — not authorized.
#   * Nothing in the authoritative plan assigns "bump serde_json" or "relax
#     bans.wildcards". deny.toml calls itself a skeleton whose "allow-lists are
#     tightened in later tasks" (RST-01), so loosening it would invert its intent.
#   * Pinning exit 7 as an accepted baseline would report a violated §23.1
#     condition as a pass. Instead: a MATCHING baseline exits 78 (conventionally
#     "config error / blocked"), which fails the job. A CHANGED baseline exits 79
#     so a new or fixed finding is never mistaken for the known debt.
#
# Exit codes: 0 only if stage 7 genuinely passes. 78 = documented blocker still
# present. 79 = baseline drift (investigate). 1 = unexpected error.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
REPORT="${SUPPLY_REPORT:-}"

# Documented baseline. Update ONLY together with a deliberate remediation.
EXPECT_VULN=2
EXPECT_UNLICENSED=49
EXPECT_WILDCARD=46
EXPECT_RUSTSEC="RUSTSEC-2026-0649 RUSTSEC-2026-0650"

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
  emit "Rust supply chain: **BLOCKED** by documented, decision-blocked debt."
  emit ""
  emit "Remediation (smallest correct steps, each needing its own authorization):"
  emit ""
  emit "1. \`cargo update -p serde_json --precise 1.0.157\` (or newer) clears both"
  emit "   advisories on the one affected crate. No new task in the plan assigns"
  emit "   this, so it needs either an RST-01 amendment or an explicit owner nod."
  emit "2. \`license\` fields on the ~49 workspace manifests (or a single"
  emit "   \`[workspace.package] license\` inherited by every crate) require"
  emit "   **DEC-14**, the open Product-Owner decision on the project license."
  emit "   DEC-14 currently blocks only EC-07; this is where it also blocks stage 7."
  emit "3. \`deny.toml\` \`bans.wildcards\` fails on internal path dependencies."
  emit "   RST-01 describes that file as a skeleton to be tightened, so relaxing it"
  emit "   contradicts its intent; the durable fix is a documented exception list."
  emit ""
  emit "Until then stage 7 is **not compliant** and no nightly run can be green."

  # Drift detection: a changed baseline must never be read as the known debt.
  if [ "${deny_rc}" -ne 7 ] \
    || [ "${vuln}" -ne "${EXPECT_VULN}" ] \
    || [ "${unlicensed}" -ne "${EXPECT_UNLICENSED}" ] \
    || [ "${wildcard}" -ne "${EXPECT_WILDCARD}" ] \
    || [ "${rustsec}" != "${EXPECT_RUSTSEC}" ]; then
    emit ""
    emit "**BASELINE DRIFT** — measured values differ from the documented baseline:"
    emit ""
    emit "| metric | expected | actual |"
    emit "|---|---|---|"
    emit "| exit code | 7 | ${deny_rc} |"
    emit "| vulnerabilities | ${EXPECT_VULN} | ${vuln} |"
    emit "| unlicensed | ${EXPECT_UNLICENSED} | ${unlicensed} |"
    emit "| wildcard | ${EXPECT_WILDCARD} | ${wildcard} |"
    emit "| advisories | ${EXPECT_RUSTSEC} | ${rustsec} |"
    emit ""
    emit "This is a NEW state: either a fix landed (good — lower the baseline) or"
    emit "the debt grew (bad). Update this script deliberately; do not re-pin blindly."
    fail=79
  else
    fail=78
  fi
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
if [ "${fail}" -eq 78 ]; then
  emit "**Stage 7 verdict: BLOCKED (documented baseline, not compliant).**"
elif [ "${fail}" -eq 79 ]; then
  emit "**Stage 7 verdict: BASELINE DRIFT — investigate before re-pinning.**"
elif [ "${fail}" -ne 0 ]; then
  emit "**Stage 7 verdict: FAILED.**"
else
  emit "**Stage 7 verdict: PASS.**"
fi

exit "${fail}"

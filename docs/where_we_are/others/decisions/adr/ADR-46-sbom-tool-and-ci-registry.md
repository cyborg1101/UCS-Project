# ADR-46 — SBOM tool and temporary CI image registry

| Field | Value |
|---|---|
| ADR number | ADR-46 |
| Title | SBOM tool (CycloneDX) and temporary CI registry |
| Status | Approved (owner decision `DEC-PF-08`, 2026-12-18; logged in `docs/where_we_are/others/decisions/pf-decisions-log.md`) |
| Gate | none |
| Date recorded | 2026-12-21 (ADR file written at `PF-T00`; the decision was taken 2026-12-18) |
| Owner | Product Owner |
| Supersedes / superseded by | none |
| SAD authority | `docs/what_to_build/SAD/SAD_v3.2.md` §26.1–§26.2; motivating sections §15.7, §23.1, §3.4 |

## Context

SAD §15.7 requires an SBOM in **CycloneDX** format, `cosign` signing and digest-pinned base images; §23.1
defines the CI stages (stage 9 builds, scans and signs images). `PF-T22` (`IMG-01..06`) must produce the SBOM
and push/sign images from CI, which needs an image registry for the CI runs. The SAD does not name the SBOM
tool or the CI registry; `SAD-OI-26` (the deployment registry decision) is still open.

## Decision

From `DEC-PF-08` (owner decision, 2026-12-18; `pf-decisions-log.md`):

- **CycloneDX tools:** `cargo-cyclonedx` for Rust and `cyclonedx-npm` / `cyclonedx-pnpm` for JavaScript.
- **CI registry:** **GHCR as a temporary CI registry only**. This is explicitly **not** a decision on
  `SAD-OI-26`.

## Alternatives considered

The plan §2.3 and the decision log record only the accepted tools and registry; rejected alternatives are
not recorded and are not invented here.

## Consequences

- **Accepted:** `PF-T22` (`IMG-05`) produces a CycloneDX SBOM and attaches it; images are signed with `cosign`
  (SAD §15.7, `IMG-03`).
- **Accepted:** GHCR is used only for CI artifacts of the pipeline; it does not bind the production
  deployment registry, which stays under `SAD-OI-26`.
- **To watch:** `cargo-cyclonedx` and the JavaScript tools add tooling dependencies; versions are pinned in
  `PF-T22`.
- **To watch:** if GHCR availability or cost changes, it is a CI configuration change, not an architecture
  change.

## Open items

- `SAD-OI-26`: production container registry / release pipeline decision remains open (owner: Product
  Owner). This ADR does not settle it.

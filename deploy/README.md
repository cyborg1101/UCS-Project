# deploy/

Deployment descriptors (compose, PgBouncer, runtime). **Owner task:** ENV-01..ENV-02 and SPK-01 (M3).

**Status:** local development stack implemented and verified on a clean CI checkout (2026-12-16):
`deploy/compose/compose.dev.yaml` + `tools/dev/bootstrap.sh` are brought up by `just dev-up`.
Nightly run `49906123819` (job `ENV-01 - just dev-up on clean clone`, `153806290781`) passed
and verified Postgres reachable through PgBouncer. Deployment images, Helm, pilot and production
profiles remain out of Phase 0 scope (NI-07..NI-10).

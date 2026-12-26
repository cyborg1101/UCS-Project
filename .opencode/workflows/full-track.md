# Full track
Canonical rules: `docs/how_to_build/`; open only the one a step names.
1. **Start:** `git status`, commit, branch. Component record per `docs/how_to_build/workflows/start-work.md`.
2. **Brief (yourself, max 15 lines):** IDs, owning crate, files, contract/schema impact, tests, stop conditions. Ask the owner about open points.
3. **Red:** QA or implementer writes the failing test.
4. **Green:** one `ucs-backend-engineer` task at a time.
5. **Gates:** targeted tests, clippy, the matching `cargo xtask check-*`.
6. **Review:** `ucs-code-reviewer`; add `ucs-security-engineer` for security-sensitive boundaries.
7. **Verify:** `.opencode/workflows/implementation-verification.md`.
8. **Record:** evidence in the component records; update status documents only from observed results.

Stop on: conflicting sources, missing source, unexplained failure, destructive action, unresolved High/Critical finding. After two failed fix attempts, stop and report.

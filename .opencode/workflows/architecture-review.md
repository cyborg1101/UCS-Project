# Workflow: Architecture Review
Trigger for new module, cross-module interaction, kernel/platform change, database ownership change, auth/tenant model change, event contract change, new infrastructure or significant dependency.

1. Collect exact proposal and business driver.
2. Read accepted SAD v2.1 and MVP plan ruling; inspect current code and dependency-cruiser policy.
3. Map context/container/module ownership and dependencies.
4. Analyze security, data, transaction, failure/retry, observability, deployment and migration implications.
5. Compare at least one viable alternative when decision is consequential.
6. Identify accepted/proposed/open status and decision owner.
7. Create ADR only after decision approval; include status, context, decision, consequences and alternatives.
8. Add/update architecture tests or dependency rules where the decision is enforceable.

No implementation starts while a material owner decision is unresolved.

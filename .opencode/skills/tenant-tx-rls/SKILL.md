---
name: tenant-tx-rls
description: Query tenant data or write RLS. Use for any sqlx query, tenant_tx call, policy, grant or cross-tenant test.
---


# Tenant transaction and RLS
API: `server/crates/platform/db/src/tx.rs`.
```rust
let ctx = TxContext { tenant_id, user_id: Some(user_id), correlation_id, profile: TxProfile::Interactive };
let n = tenant_tx(&pool, &ctx, async |tx: &mut TenantTx| {
    tx.query_scalar_i64_with("SELECT count(*) FROM s.t WHERE col = $1", &[value]).await
}).await?;
```
- `pool` is a `ModulePool`; module crates never hold a `PgPool`. No nesting. No `tokio::spawn` inside.
- `tenant_tx` sets `app.tenant_id`, `app.user_id`, `app.correlation_id` locally. Never set them yourself.
- Check the methods on `TenantTx` before calling; add one with a test if missing.

Policy (copy exactly):
```sql
ALTER TABLE s.t ENABLE ROW LEVEL SECURITY;
ALTER TABLE s.t FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON s.t
  USING (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
  WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));
```

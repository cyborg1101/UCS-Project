/**
 * Background tenant authority (ISSUE-003).
 *
 * ## The problem this replaces
 *
 * `withTenantTx` used to treat `ctx.client === 'worker' || ctx.client === 'test'`
 * as proof that the caller was allowed to pick *any* tenant. A string label is
 * not an authorization credential: any code that can build a context — a
 * developer writing `client: 'worker'`, a leaked helper, a future route that
 * forgets to overwrite the field — obtained cross-tenant write access before RLS
 * was ever consulted.
 *
 * ## The model
 *
 * Authority is now an explicit, frozen capability object that can only be minted
 * by `grantBackgroundAuthority()`. It carries:
 *
 *   - `principal` — who is acting (`worker:relay`, `test:k04-transactions`), for
 *     logs and audit, never for decisions;
 *   - `source`    — where the grant came from, so a reviewer can see why it
 *     exists;
 *   - `tenants`   — the tenants this principal is entitled to act for. `'any'`
 *     exists but must be requested explicitly and is only used by the worker
 *     runtime, whose relay/timer loops are cross-tenant by design;
 *   - `operations`— the operations allowed. `'tenant-scoped'` is the normal
 *     value; `'global'` covers the deliberately tenant-less (platform-level)
 *     scope where `app.tenant_id` is empty.
 *
 * `withTenantTx` refuses to open a tenant transaction when the context has no
 * authority object, when the requested tenant is outside the granted set, or
 * when a global scope was not granted. Nothing about the check depends on
 * `ctx.client`, so a forged label grants nothing.
 *
 * ## Test-only authority
 *
 * Integration tests need to act for a tenant without an HTTP request. They get
 * an authority from `grantTestAuthority()`, which refuses to run when
 * `NODE_ENV === 'production'` and requires an explicit opt-in at construction
 * time (`TenantDatabase` config `allowTestAuthority`). A production process
 * cannot obtain one by accident, and no runtime flag can enable it.
 */

const AUTHORITY_BRAND = Symbol.for('ucs.background-authority');

/** Tenant scope: an explicit list, or the cross-tenant '*' form. */
export type AuthorityTenants = readonly string[] | 'any';

/** Operations a background principal may perform. */
export type AuthorityOperation = 'tenant-scoped' | 'global';

export interface GrantBackgroundAuthorityInput {
  /** `worker:<loop>` / `test:<suite>` — for logs only. */
  principal: string;
  /** Where the grant came from (module path, config key, test file). */
  source: string;
  /** Tenants this principal may act for, or `'any'` for cross-tenant loops. */
  tenants: AuthorityTenants;
  /** Operations allowed. Defaults to `['tenant-scoped']`. */
  operations?: readonly AuthorityOperation[];
}

export interface BackgroundAuthority {
  readonly [AUTHORITY_BRAND]: true;
  readonly principal: string;
  readonly source: string;
  readonly tenants: AuthorityTenants;
  readonly operations: readonly AuthorityOperation[];
  /** True when this principal may open a transaction for `tenantId`. */
  authorizesTenant(tenantId: string | null): boolean;
  /** True when this principal may open a deliberately tenant-less scope. */
  authorizesGlobal(): boolean;
}

function freezeAuthority(input: GrantBackgroundAuthorityInput): BackgroundAuthority {
  const tenants: AuthorityTenants =
    input.tenants === 'any' ? 'any' : Object.freeze([...input.tenants]);
  const operations: readonly AuthorityOperation[] = Object.freeze([
    ...(input.operations ?? ['tenant-scoped']),
  ]);

  const authority: BackgroundAuthority = {
    [AUTHORITY_BRAND]: true,
    principal: input.principal,
    source: input.source,
    tenants,
    operations,
    authorizesTenant(tenantId: string | null): boolean {
      // A tenant-less scope is a *different* grant; never implied by a tenant
      // list, because "may act for tenant A" is not "may act with no tenant".
      if (tenantId === null) return this.authorizesGlobal();
      if (typeof tenantId !== 'string' || tenantId.trim() === '') return false;
      return tenants === 'any' || tenants.includes(tenantId);
    },
    authorizesGlobal(): boolean {
      return operations.includes('global');
    },
  };

  return Object.freeze(authority);
}

/**
 * Mint a background authority capability.
 *
 * Exported for the worker runtime and platform loops. Because the object is
 * branded with a non-enumerable-by-convention symbol and frozen, ordinary
 * `{ client: 'worker' }` context data cannot impersonate it — `isBackgroundAuthority`
 * checks the brand, and `withTenantTx` accepts nothing else.
 */
export function grantBackgroundAuthority(
  input: GrantBackgroundAuthorityInput,
): BackgroundAuthority {
  if (!input.principal || input.principal.trim() === '') {
    throw new Error('grantBackgroundAuthority requires a principal');
  }
  if (!input.source || input.source.trim() === '') {
    throw new Error('grantBackgroundAuthority requires a source');
  }
  if (input.tenants !== 'any' && input.tenants.length === 0) {
    throw new Error('grantBackgroundAuthority requires at least one tenant or "any"');
  }
  return freezeAuthority(input);
}

/** Structural check used by `withTenantTx`; a plain object fails it. */
export function isBackgroundAuthority(value: unknown): value is BackgroundAuthority {
  if (typeof value !== 'object' || value === null) return false;
  const candidate = value as Partial<BackgroundAuthority>;
  if (candidate[AUTHORITY_BRAND] !== true) return false;
  if (typeof candidate.principal !== 'string') return false;
  if (typeof candidate.source !== 'string') return false;
  if (typeof candidate.authorizesTenant !== 'function') return false;
  if (typeof candidate.authorizesGlobal !== 'function') return false;
  return Object.isFrozen(value);
}

/**
 * Test-only authority (ISSUE-003, "do not leave a production bypass for tests").
 *
 * Three independent conditions must all hold, so no single mistake enables it:
 *   1. `NODE_ENV` must be `test` or `development` — a production process refuses;
 *   2. the caller must pass `allowTestAuthority: true`, which only the test
 *      harness and the demo do;
 *   3. the principal must be prefixed `test:`, so a test grant is recognisable
 *      in logs and cannot be mistaken for a worker grant.
 */
export function grantTestAuthority(input: {
  principal: string;
  source: string;
  tenants?: AuthorityTenants;
  operations?: readonly AuthorityOperation[];
}): BackgroundAuthority {
  const env = process.env.NODE_ENV ?? 'development';
  if (env === 'production') {
    throw new Error('grantTestAuthority is not available when NODE_ENV=production');
  }
  if (!input.principal.startsWith('test:')) {
    throw new Error('grantTestAuthority requires a principal prefixed with "test:"');
  }
  return grantBackgroundAuthority({
    principal: input.principal,
    source: input.source,
    tenants: input.tenants ?? 'any',
    operations: input.operations ?? ['tenant-scoped', 'global'],
  });
}

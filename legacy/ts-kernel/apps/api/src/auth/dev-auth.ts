import {
  buildStaticPrincipal,
  StaticAuthnProvider,
  type AuthnContextProvider,
  type AuthnPrincipal,
} from '@ucs/kernel';
import type { ApiConfig } from '../config';

/**
 * Phase 0 authentication wiring.
 *
 * The only implemented provider is the kernel's deterministic static provider,
 * and it is populated exclusively from server-side `DEV_*` configuration. No
 * request header can contribute a tenant, user, role or permission scope.
 *
 * When the bypass is off the provider has no principals and no fallback, so the
 * API fails closed (every request is 401) until the Phase 1 token verifier is
 * wired in. That is safer than silently accepting anonymous traffic.
 */
export function buildAuthnProvider(config: ApiConfig): AuthnContextProvider {
  if (!config.devAuthBypass) return new StaticAuthnProvider({}, null);

  const tenantId = config.devTenantId;
  const token = config.devAuthToken;
  if (!tenantId || !token) {
    // loadConfig already enforces this; keep the invariant local as well.
    throw new Error('DEV_AUTH_BYPASS requires DEV_AUTH_TOKEN and DEV_TENANT_ID');
  }

  const overrides: Partial<AuthnPrincipal> = {
    tenantId,
    tenantCode: config.devTenantCode ?? 'AA',
    client: 'web',
    deviceKind: 'web',
  };
  if (config.devUserId) overrides.userId = config.devUserId;

  return new StaticAuthnProvider({ [token]: buildStaticPrincipal(overrides) }, null);
}

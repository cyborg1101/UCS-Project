import 'reflect-metadata';
import {
  Inject,
  Injectable,
  type CanActivate,
  type ExecutionContext,
} from '@nestjs/common';
import type { Request } from 'express';
import type { AuthnContextProvider, ContextStore } from '@ucs/kernel';
import { AUTHN_PROVIDER, CONTEXT_STORE } from '../tokens';
import { Unauthenticated } from './unauthenticated';

/**
 * Authenticate the bearer token and replace the anonymous request context with
 * the principal returned by the configured provider.
 *
 * The provider is the only source of tenant/user/roles. Headers other than
 * `Authorization` are passed through as non-sensitive metadata; they cannot
 * establish identity.
 */
@Injectable()
export class AuthnGuard implements CanActivate {
  constructor(
    @Inject(AUTHN_PROVIDER) private readonly provider: AuthnContextProvider,
    @Inject(CONTEXT_STORE) private readonly store: ContextStore,
  ) {}

  async canActivate(context: ExecutionContext): Promise<boolean> {
    const req = context.switchToHttp().getRequest<Request>();
    const authorizationHeader =
      typeof req.headers.authorization === 'string' ? req.headers.authorization : null;

    const principal = await this.provider.authenticate({
      authorizationHeader,
      headers: {
        authorization: authorizationHeader ?? undefined,
        'x-device-id': typeof req.headers['x-device-id'] === 'string' ? req.headers['x-device-id'] : undefined,
      },
    });

    if (!principal) throw new Unauthenticated();

    this.store.update({
      tenant_id: principal.tenantId,
      tenant_code: principal.tenantCode,
      user_id: principal.userId,
      roles: principal.roles,
      permission_scope: principal.permissionScope,
      device_id: principal.deviceId,
      device_kind: principal.deviceKind,
      client: principal.client,
    });

    return true;
  }
}

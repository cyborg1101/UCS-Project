import 'reflect-metadata';
import { describe, expect, it } from 'vitest';
import { IdempotencyAdapter } from './idempotency/idempotency.adapter';
import { IdempotencyInterceptor } from './idempotency/idempotency.interceptor';
import { AuthnGuard } from './auth/authn.guard';

/**
 * Guard against implicit constructor injection in the API (mirrors
 * `apps/worker/src/worker.module.spec.ts`, which documents the same trap for the
 * worker).
 *
 * The API and worker run through `tsx`, whose esbuild transform does NOT emit
 * `design:paramtypes`. Nest therefore cannot resolve a constructor dependency
 * from its TypeScript type, and a provider that omits `@Inject()` is constructed
 * with `undefined` for that parameter. Nothing fails at boot — the failure lands
 * on the first request that touches the missing dependency, as an opaque 500.
 *
 * That is not hypothetical: `IdempotencyInterceptor` had exactly this shape
 * (`constructor(private readonly adapter: IdempotencyAdapter) {}`). It was
 * invisible because the Phase 0 API exposes no `@Idempotent()` route, so the
 * interceptor's pass-through branch always ran first. The HTTP idempotency suite
 * (`tests/integration/k10-idempotency-http.int.spec.ts`) surfaced it as a 500 on
 * the very first write.
 *
 * Nest records explicit `@Inject()` tokens under `self:paramtypes`, so the
 * assertion is possible without booting the application or touching PostgreSQL.
 */
type DeclaredDependency = { index: number; param: unknown };

function declaredDependencies(target: object): DeclaredDependency[] {
  return (Reflect.getMetadata('self:paramtypes', target) as DeclaredDependency[] | undefined) ?? [];
}

function expectDependency(target: object, index: number, param: unknown): void {
  expect(declaredDependencies(target)).toContainEqual({ index, param });
}

describe('API dependency resolution under tsx (no emitDecoratorMetadata)', () => {
  it('declares the idempotency adapter explicitly on the interceptor', () => {
    // The regression this guards. Both the token and the class must be present.
    expectDependency(IdempotencyInterceptor, 0, IdempotencyAdapter);
    expect(declaredDependencies(IdempotencyInterceptor)).toHaveLength(1);
  });

  it('declares every auth guard dependency explicitly', () => {
    // AuthnGuard injects AUTHN_PROVIDER and CONTEXT_STORE; both are symbols, so
    // an implicit-injection regression here would fail at boot with an
    // undefined-dependency error rather than silently passing.
    expect(declaredDependencies(AuthnGuard).length).toBeGreaterThanOrEqual(2);
    for (const dependency of declaredDependencies(AuthnGuard)) {
      expect(dependency.param).toBeDefined();
    }
  });
});

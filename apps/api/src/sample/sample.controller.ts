import 'reflect-metadata';
import { Controller, Get, Inject, Param, UseGuards } from '@nestjs/common';
import { type ContextStore } from '@ucs/kernel';
import { AppError } from '@ucs/shared';
import {
  getSampleItem,
  type SampleDeps,
  type SampleItemView,
} from '@ucs/module-sample';
import { AuthnGuard } from '../auth/authn.guard';
import { CONTEXT_STORE, SAMPLE_DEPS } from '../tokens';

/**
 * `GET /api/v1/sample/items/:publicId` (K05-T10 / AC-039).
 *
 * The handler reads tenant identity from the bound request context only. The
 * controller contains no business rule: the sample module owns decoding,
 * tenant verification, the 403 audit and the row lookup.
 */
@Controller('api/v1/sample/items')
@UseGuards(AuthnGuard)
export class SampleController {
  constructor(
    @Inject(SAMPLE_DEPS) private readonly deps: SampleDeps,
    @Inject(CONTEXT_STORE) private readonly store: ContextStore,
  ) {}

  @Get(':publicId')
  async getItem(@Param('publicId') publicId: string): Promise<SampleItemView> {
    const ctx = this.store.get();
    if (!ctx.tenant_id) {
      throw new AppError('TENANT_REQUIRED', 'errors.tenant_required', 401);
    }

    return getSampleItem(
      this.deps,
      {
        tenantId: ctx.tenant_id,
        userId: ctx.user_id,
        correlationId: ctx.correlation_id,
      },
      publicId,
    );
  }
}

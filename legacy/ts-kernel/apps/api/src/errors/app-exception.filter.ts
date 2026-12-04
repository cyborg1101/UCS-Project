import 'reflect-metadata';
import {
  Catch,
  HttpException,
  type ArgumentsHost,
  type ExceptionFilter,
} from '@nestjs/common';
import type { Response } from 'express';
import {
  normaliseCorrelationId,
  type ContextStore,
  type Logger,
} from '@ucs/kernel';
import { AppError } from '@ucs/shared';

interface ErrorBody {
  code: string;
  message: string;
  correlation_id: string;
}

/**
 * One error shape for the API.
 *
 * Known domain errors carry their own HTTP status and stable code. Framework
 * errors keep their status. Everything else is an opaque 500: internals are
 * logged server-side with the bound correlation id and never returned.
 */
@Catch()
export class AppExceptionFilter implements ExceptionFilter {
  constructor(
    private readonly store: ContextStore,
    private readonly logger: Logger,
  ) {}

  catch(exception: unknown, host: ArgumentsHost): void {
    const response = host.switchToHttp().getResponse<Response>();
    const correlationId =
      this.store.tryGet()?.correlation_id ?? normaliseCorrelationId(undefined);

    const mapped = this.map(exception, correlationId);

    if (mapped.status >= 500) {
      this.logger.error(
        {
          error_name: exception instanceof Error ? exception.name : typeof exception,
          error_message: exception instanceof Error ? exception.message : 'non-error thrown',
          code: mapped.body.code,
        },
        'api.unhandled_error',
      );
    }

    if (response.headersSent) return;
    response.status(mapped.status).json(mapped.body);
  }

  private map(
    exception: unknown,
    correlationId: string,
  ): { status: number; body: ErrorBody } {
    if (exception instanceof AppError) {
      return {
        status: exception.httpStatus,
        body: {
          code: exception.code,
          message: exception.messageKey,
          correlation_id: correlationId,
        },
      };
    }

    if (exception instanceof HttpException) {
      const status = exception.getStatus();
      return {
        status,
        body: {
          code: status === 404 ? 'NOT_FOUND' : status >= 500 ? 'INTERNAL_ERROR' : `HTTP_${status}`,
          message:
            status === 404
              ? 'errors.not_found'
              : status >= 500
                ? 'errors.internal'
                : 'errors.validation_failed',
          correlation_id: correlationId,
        },
      };
    }

    return {
      status: 500,
      body: {
        code: 'INTERNAL_ERROR',
        message: 'errors.internal',
        correlation_id: correlationId,
      },
    };
  }
}

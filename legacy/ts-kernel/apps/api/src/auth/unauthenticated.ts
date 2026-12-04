import { AppError } from '@ucs/shared';

/**
 * Missing or invalid bearer credentials.
 *
 * Kept in the API layer because Kernel only exposes the authentication
 * *contract*; the HTTP status/code mapping belongs to the edge. The message key
 * follows the shared i18n convention and is reported as a catalog gap until the
 * owning shared module adds it.
 */
export class Unauthenticated extends AppError {
  constructor() {
    super('UNAUTHENTICATED', 'errors.unauthenticated', 401);
  }
}

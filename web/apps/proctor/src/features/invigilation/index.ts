/**
 * The proctor app's first feature root, so DR-W1/DR-M2 have something to enforce. It
 * touches only the realtime types; it never opens a socket in M6.
 */
import { CLOSE_SESSION_EXPIRED, type CloseCode } from '@ums/realtime';

/** The close codes the proctor UI must handle. */
export function handledCloseCodes(): readonly CloseCode[] {
  return [CLOSE_SESSION_EXPIRED, 4003];
}

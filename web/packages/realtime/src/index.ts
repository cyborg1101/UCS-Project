/**
 * @ums/realtime — the WebSocket ticket and frame types (SAD §15.3, contracts/realtime/).
 *
 * M6 ships the types and the frame validator only. No socket is opened: the transport is
 * Phase-1 work, and the close codes are restricted to the two the SAD actually defines.
 */

/** The only two close codes §15.3 defines. */
export const CLOSE_SESSION_EXPIRED = 4001;
export const CLOSE_UNAUTHORISED_CHANNEL = 4003;

export type CloseCode =
  | typeof CLOSE_SESSION_EXPIRED
  | typeof CLOSE_UNAUTHORISED_CHANNEL;

/** A single-use ticket, valid for 30 seconds (§15.3). */
export interface Ticket {
  readonly ticket: string;
  readonly alg: 'ES256';
  readonly expires_in: 30;
}

export type ServerFrame =
  | { readonly type: 'event'; readonly correlation_id: string; readonly event_type: string; readonly channel: string; readonly payload: unknown }
  | { readonly type: 'ack'; readonly correlation_id: string; readonly channel: string }
  | { readonly type: 'error'; readonly correlation_id: string; readonly code: string }
  | { readonly type: 'pong' };

const ULID_RE = /^[0-7][0-9A-HJKMNP-TV-Z]{25}$/;

/**
 * Validate a frame off the wire. Returns the frame or throws with the reason, because a
 * malformed frame must never reach application state.
 */
export function parseServerFrame(raw: unknown): ServerFrame {
  if (typeof raw !== 'object' || raw === null) {
    throw new TypeError('frame must be an object');
  }
  const frame = raw as Record<string, unknown>;
  switch (frame['type']) {
    case 'event': {
      requireUlid(frame, 'correlation_id');
      requireString(frame, 'event_type');
      requireString(frame, 'channel');
      return raw as ServerFrame;
    }
    case 'ack': {
      requireUlid(frame, 'correlation_id');
      requireString(frame, 'channel');
      return raw as ServerFrame;
    }
    case 'error': {
      requireUlid(frame, 'correlation_id');
      requireString(frame, 'code');
      return raw as ServerFrame;
    }
    case 'pong':
      return { type: 'pong' };
    default:
      throw new TypeError(`unknown frame type: ${String(frame['type'])}`);
  }
}

function requireUlid(frame: Record<string, unknown>, key: string): void {
  const value = frame[key];
  if (typeof value !== 'string' || !ULID_RE.test(value)) {
    throw new TypeError(`${key} must be a ULID`);
  }
}

function requireString(frame: Record<string, unknown>, key: string): void {
  if (typeof frame[key] !== 'string') {
    throw new TypeError(`${key} must be a string`);
  }
}

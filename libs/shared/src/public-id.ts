import { createHmac, timingSafeEqual } from 'node:crypto';
import { CrossTenantAccess, InvalidPublicId } from './errors';
import { formatUuid, isUuid, uuidToBytes } from './ids';

/**
 * Public identifiers (K06-T02..T04, AC-039).
 *
 * Wire format, version 2:
 *
 *   {tenantCode:2}{base32(uuidv7):26}{base64url(hmac-sha256[:16]):22}
 *
 * The tenant code and the HMAC are bound together, so a public id minted for
 * tenant A cannot be replayed in tenant B: the signature check fails, and the
 * caller must emit SECURITY.CROSS_TENANT_ACCESS rather than a 404.
 *
 * Transition from version 1
 * -------------------------
 * Version 1 used an 8-character base64url MAC (48 bits) and a 36-character id.
 * It is retired before the first release and there is no production data to
 * migrate. Version 2 keeps a full 128-bit MAC and binds the version into the
 * HMAC input (`v2:...`), so a v1 id can never verify under this codec.
 */
const B32 = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';

export const PUBLIC_ID_FORMAT_VERSION = 2;

export const TENANT_CODE_RE = /^[A-Z]{2}$/;

/** Canonical base32 length of a 16-byte UUID (26 chars = 130 bits, 2 pad bits). */
export const UUID_BASE32_LENGTH = 26;

/** Bytes taken from the HMAC-SHA256 digest: 16 bytes = 128 bits. */
export const PUBLIC_ID_MAC_BYTES = 16;
export const PUBLIC_ID_MAC_BITS = PUBLIC_ID_MAC_BYTES * 8;

/** base64url without padding for a 16-byte MAC (22 chars = 132 bits, 4 pad bits). */
export const PUBLIC_ID_MAC_LENGTH = 22;

const TENANT_CODE_LENGTH = 2;
const UUID_BYTES = 16;

export const PUBLIC_ID_LENGTH =
  TENANT_CODE_LENGTH + UUID_BASE32_LENGTH + PUBLIC_ID_MAC_LENGTH;

export const PUBLIC_ID_RE = new RegExp(
  `^[A-Z]{${TENANT_CODE_LENGTH}}[A-Z2-7]{${UUID_BASE32_LENGTH}}[A-Za-z0-9_-]{${PUBLIC_ID_MAC_LENGTH}}$`,
);

export function base32Encode(bytes: Uint8Array): string {
  let bits = 0;
  let value = 0;
  let out = '';
  for (const byte of bytes) {
    value = (value << 8) | byte;
    bits += 8;
    while (bits >= 5) {
      out += B32[(value >>> (bits - 5)) & 31];
      bits -= 5;
    }
  }
  if (bits > 0) out += B32[(value << (5 - bits)) & 31];
  return out;
}

/**
 * Decode canonical RFC 4648 base32 (uppercase alphabet, no padding).
 *
 * A canonical encoding never leaves five or more unused bits, because those
 * bits would not contribute a full byte and the final character could be
 * dropped. Any unused low bits must be zero: the encoder left-pads the last
 * partial group. Rejecting both keeps one textual representation per byte
 * sequence (ISSUE-014).
 */
export function base32Decode(text: string, expectedBytes?: number): Uint8Array {
  if (typeof text !== 'string') {
    throw new InvalidPublicId({ reason: 'bad_base32_type' });
  }
  if (text.length > 0) {
    const unusedBits = (text.length * 5) % 8;
    if (unusedBits >= 5) {
      throw new InvalidPublicId({ reason: 'bad_base32_length' });
    }
  }

  let bits = 0;
  let value = 0;
  const out: number[] = [];
  for (const ch of text) {
    const idx = B32.indexOf(ch);
    if (idx === -1) throw new InvalidPublicId({ reason: 'bad_base32_char' });
    value = (value << 5) | idx;
    bits += 5;
    if (bits >= 8) {
      out.push((value >>> (bits - 8)) & 0xff);
      bits -= 8;
    }
  }

  if (bits > 0 && (value & ((1 << bits) - 1)) !== 0) {
    throw new InvalidPublicId({ reason: 'non_canonical_padding' });
  }

  const decoded = new Uint8Array(out);
  if (expectedBytes !== undefined && decoded.length !== expectedBytes) {
    throw new InvalidPublicId({ reason: 'bad_base32_length' });
  }
  return decoded;
}

export interface PublicIdCodecOptions {
  /** HMAC key. In production this comes from OpenBao; tests inject a fixed key. */
  secret: string;
}

function signatureBytes(tenantCode: string, uuid: string, secret: string): Buffer {
  // Binding the format version means a v1 MAC can never be mistaken for a v2
  // MAC, even if the wire format ever changes again.
  return createHmac('sha256', secret)
    .update(`v${PUBLIC_ID_FORMAT_VERSION}:${tenantCode}:${uuid}`)
    .digest()
    .subarray(0, PUBLIC_ID_MAC_BYTES);
}

function sign(tenantCode: string, uuid: string, secret: string): string {
  return signatureBytes(tenantCode, uuid, secret).toString('base64url');
}

/** Decode a canonical base64url MAC, or return null for an ambiguous spelling. */
function macToBytes(mac: string): Buffer | null {
  if (mac.length !== PUBLIC_ID_MAC_LENGTH) return null;
  const bytes = Buffer.from(mac, 'base64url');
  if (bytes.length !== PUBLIC_ID_MAC_BYTES) return null;
  // Reject alternative base64url spellings (non-zero padding bits) so that a
  // public id has exactly one textual form.
  if (bytes.toString('base64url') !== mac) return null;
  return bytes;
}

function verifySignature(
  mac: string,
  tenantCode: string,
  uuid: string,
  secret: string,
): boolean {
  const provided = macToBytes(mac);
  if (!provided) return false;
  const expected = signatureBytes(tenantCode, uuid, secret);
  return provided.length === expected.length && timingSafeEqual(provided, expected);
}

export class PublicIdCodec {
  private readonly secret: string;

  constructor(opts: PublicIdCodecOptions) {
    if (!opts?.secret) throw new Error('PublicIdCodec requires a secret');
    this.secret = opts.secret;
  }

  encode(tenantCode: string, uuid: string): string {
    if (!TENANT_CODE_RE.test(tenantCode)) {
      throw new InvalidPublicId({ reason: 'bad_tenant_code', tenantCode });
    }
    if (!isUuid(uuid)) throw new InvalidPublicId({ reason: 'bad_uuid', uuid });
    const body = base32Encode(uuidToBytes(uuid));
    return `${tenantCode}${body}${sign(tenantCode, uuid, this.secret)}`;
  }

  /** Decode and verify. Throws InvalidPublicId on any tampering (K06-T03). */
  decode(publicId: string): { tenantCode: string; uuid: string } {
    if (typeof publicId !== 'string' || publicId.length !== PUBLIC_ID_LENGTH) {
      throw new InvalidPublicId({ reason: 'bad_length' });
    }
    if (!PUBLIC_ID_RE.test(publicId)) {
      throw new InvalidPublicId({ reason: 'bad_format' });
    }

    const tenantCode = publicId.slice(0, TENANT_CODE_LENGTH);
    const body = publicId.slice(TENANT_CODE_LENGTH, TENANT_CODE_LENGTH + UUID_BASE32_LENGTH);
    const mac = publicId.slice(TENANT_CODE_LENGTH + UUID_BASE32_LENGTH);

    if (!TENANT_CODE_RE.test(tenantCode)) throw new InvalidPublicId({ reason: 'bad_tenant_code' });

    let bytes: Uint8Array;
    try {
      bytes = base32Decode(body, UUID_BYTES);
    } catch {
      throw new InvalidPublicId({ reason: 'bad_base32' });
    }
    if (bytes.length !== UUID_BYTES) throw new InvalidPublicId({ reason: 'bad_uuid_length' });

    const uuid = formatUuid(bytes);
    if (!verifySignature(mac, tenantCode, uuid, this.secret)) {
      throw new InvalidPublicId({ reason: 'bad_signature' });
    }
    return { tenantCode, uuid };
  }

  /**
   * Decode in the context of the *current* tenant (K06-T04).
   * A valid signature from another tenant raises CrossTenantAccess.
   */
  decodeForTenant(publicId: string, currentTenantCode: string): string {
    let decoded: { tenantCode: string; uuid: string };
    try {
      decoded = this.decode(publicId);
    } catch (err) {
      if (err instanceof InvalidPublicId) {
        // A structurally valid id whose signature verifies under a different
        // tenant code is an attempted cross-tenant access, not a malformed id.
        const alt = this.tryDecodeAnyTenant(publicId);
        if (alt && alt.tenantCode !== currentTenantCode) {
          throw new CrossTenantAccess({
            reason: 'cross_tenant_public_id',
            targetTenant: alt.tenantCode,
          });
        }
      }
      throw err;
    }
    if (decoded.tenantCode !== currentTenantCode) {
      throw new CrossTenantAccess({
        reason: 'cross_tenant_public_id',
        targetTenant: decoded.tenantCode,
      });
    }
    return decoded.uuid;
  }

  private tryDecodeAnyTenant(publicId: string): { tenantCode: string; uuid: string } | null {
    if (typeof publicId !== 'string' || publicId.length !== PUBLIC_ID_LENGTH) return null;
    if (!PUBLIC_ID_RE.test(publicId)) return null;
    try {
      const tenantCode = publicId.slice(0, TENANT_CODE_LENGTH);
      const bytes = base32Decode(
        publicId.slice(TENANT_CODE_LENGTH, TENANT_CODE_LENGTH + UUID_BASE32_LENGTH),
        UUID_BYTES,
      );
      const uuid = formatUuid(bytes);
      const mac = publicId.slice(TENANT_CODE_LENGTH + UUID_BASE32_LENGTH);
      return verifySignature(mac, tenantCode, uuid, this.secret) ? { tenantCode, uuid } : null;
    } catch {
      return null;
    }
  }
}

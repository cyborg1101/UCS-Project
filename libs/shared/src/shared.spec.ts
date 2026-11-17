import { describe, expect, it } from 'vitest';
import { uuidv7, uuidv7Time, uuidToBytes, ulid, isUlid } from './ids';
import { Money } from './money';
import { parseInstant, toUtcIso } from './time';
import {
  PublicIdCodec,
  PUBLIC_ID_FORMAT_VERSION,
  PUBLIC_ID_LENGTH,
  PUBLIC_ID_MAC_BITS,
  PUBLIC_ID_RE,
  base32Decode,
  base32Encode,
} from './public-id';
import { CrossTenantAccess, InvalidPublicId } from './errors';

const B32_ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';

function expectInvalidPublicId(fn: () => unknown, reason?: string): void {
  let caught: unknown;
  try {
    fn();
  } catch (err) {
    caught = err;
  }
  expect(caught).toBeInstanceOf(InvalidPublicId);
  if (reason !== undefined) {
    expect((caught as InvalidPublicId).details['reason']).toBe(reason);
  }
}

describe('[K06-T01] uuidv7는 زمنياً مرتباً', () => {
  it('produces 1000 monotonically increasing values', () => {
    let prev = '';
    const seen: string[] = [];
    for (let i = 0; i < 1000; i++) {
      const id = uuidv7(1_700_000_000_000 + i);
      if (prev) expect(id > prev).toBe(true);
      prev = id;
      seen.push(id);
    }
    expect(new Set(seen).size).toBe(1000);
  });

  it('encodes the timestamp in the first 48 bits', () => {
    const ts = 1_700_000_123_456;
    expect(uuidv7Time(uuidv7(ts))).toBe(ts);
  });

  it('sets version 7 and RFC variant', () => {
    const id = uuidv7();
    expect(id[14]).toBe('7');
    expect(['8', '9', 'a', 'b']).toContain(id[19]);
  });
});

describe('[K06-T02] الترميز وفكّه للمعرّف العام', () => {
  const codec = new PublicIdCodec({ secret: 'test-secret-key' });

  it('round-trips tenant code and uuid', () => {
    const uuid = uuidv7();
    const publicId = codec.encode('SD', uuid);
    expect(publicId).toHaveLength(PUBLIC_ID_LENGTH);
    expect(codec.decode(publicId)).toEqual({ tenantCode: 'SD', uuid });
  });

  it('is stable for the same input', () => {
    const uuid = uuidv7();
    expect(codec.encode('SD', uuid)).toBe(codec.encode('SD', uuid));
  });
});

describe('[K06-T03] تعديل المعرّف العام يُفشل التحقق', () => {
  const codec = new PublicIdCodec({ secret: 'test-secret-key' });

  it('rejects a tampered signature', () => {
    const publicId = codec.encode('SD', uuidv7());
    const last = publicId.length - 1;
    const tampered = publicId.slice(0, last) + (publicId[last] === 'A' ? 'B' : 'A');
    expect(() => codec.decode(tampered)).toThrow(InvalidPublicId);
  });

  it('rejects a tampered body', () => {
    const publicId = codec.encode('SD', uuidv7());
    const chars = publicId.split('');
    chars[10] = chars[10] === 'A' ? 'B' : 'A';
    expect(() => codec.decode(chars.join(''))).toThrow(InvalidPublicId);
  });

  it('rejects garbage', () => {
    expect(() => codec.decode('nonsense')).toThrow(InvalidPublicId);
    expect(() => codec.decode('')).toThrow(InvalidPublicId);
  });
});

describe('[K06-T04] معرّف مستأجر A لا يُقبل في سياق B (AC-039)', () => {
  const codec = new PublicIdCodec({ secret: 'test-secret-key' });

  it('raises CrossTenantAccess for a foreign tenant code', () => {
    const uuid = uuidv7();
    const publicId = codec.encode('AA', uuid);
    expect(() => codec.decodeForTenant(publicId, 'BB')).toThrow(CrossTenantAccess);
  });

  it('accepts the same tenant', () => {
    const uuid = uuidv7();
    const publicId = codec.encode('AA', uuid);
    expect(codec.decodeForTenant(publicId, 'AA')).toBe(uuid);
  });
});

describe('[ISSUE-013] 128-bit HMAC and versioned public-id format', () => {
  const codec = new PublicIdCodec({ secret: 'test-secret-key' });

  it('mints a v2 50-char id with a 128-bit MAC', () => {
    const publicId = codec.encode('SD', uuidv7());
    expect(PUBLIC_ID_FORMAT_VERSION).toBe(2);
    expect(PUBLIC_ID_MAC_BITS).toBe(128);
    expect(PUBLIC_ID_LENGTH).toBe(50);
    expect(publicId).toHaveLength(50);
    expect(publicId.slice(2, 28)).toHaveLength(26);
    expect(publicId.slice(28)).toHaveLength(22);
    expect(PUBLIC_ID_RE.test(publicId)).toBe(true);
  });

  it('rejects the retired 36-char v1 format', () => {
    const v1 = `SD${'A'.repeat(26)}${'A'.repeat(8)}`;
    expect(v1).toHaveLength(36);
    expectInvalidPublicId(() => codec.decode(v1), 'bad_length');
  });

  it('rejects any MAC character change, including base64url padding bits', () => {
    const publicId = codec.encode('SD', uuidv7());
    for (let i = 28; i < PUBLIC_ID_LENGTH; i++) {
      const chars = publicId.split('');
      chars[i] = chars[i] === 'A' ? 'B' : 'A';
      expect(() => codec.decode(chars.join(''))).toThrow(InvalidPublicId);
    }
  });

  it('does not accept a legacy 8-char MAC appended to the same body', () => {
    const uuid = uuidv7();
    const legacy = `SD${base32Encode(uuidToBytes(uuid))}AAAAAAAA`;
    expectInvalidPublicId(() => codec.decode(legacy), 'bad_length');
  });
});

describe('[ISSUE-014] canonical base32 body encoding', () => {
  it('round-trips UUID bodies with a unique canonical representation', () => {
    const seen = new Set<string>();
    for (let i = 0; i < 200; i++) {
      const uuid = uuidv7();
      const body = base32Encode(uuidToBytes(uuid));
      expect(body).toHaveLength(26);
      const decoded = base32Decode(body);
      expect(Buffer.from(decoded).toString('hex')).toBe(uuid.replace(/-/g, ''));
      expect(seen.has(body)).toBe(false);
      seen.add(body);
    }
  });

  it('requires zero padding bits in the final character of a 26-char body', () => {
    const body = base32Encode(uuidToBytes(uuidv7()));
    const last = body[25]!;
    const lastIndex = B32_ALPHABET.indexOf(last);
    expect(lastIndex & 0b11).toBe(0);

    const nonCanonical = B32_ALPHABET[lastIndex | 0b01]!;
    expectInvalidPublicId(
      () => base32Decode(`${body.slice(0, 25)}${nonCanonical}`),
      'non_canonical_padding',
    );
  });

  it('rejects invalid base32 lengths, characters and casing', () => {
    expectInvalidPublicId(() => base32Decode('A'), 'bad_base32_length');
    expectInvalidPublicId(() => base32Decode('AAA'), 'bad_base32_length');
    expectInvalidPublicId(() => base32Decode(`${'A'.repeat(25)}1`), 'bad_base32_char');
    expectInvalidPublicId(() => base32Decode('a'.repeat(26)), 'bad_base32_char');
  });

  it('rejects a non-canonical body through the public-id decoder', () => {
    const codec = new PublicIdCodec({ secret: 'test-secret-key' });
    const publicId = codec.encode('SD', uuidv7());
    const body = publicId.slice(2, 28);
    const lastIndex = B32_ALPHABET.indexOf(body[25]!);
    const nonCanonical = B32_ALPHABET[lastIndex | 0b01]!;
    const tampered = `${publicId.slice(0, 2)}${body.slice(0, 25)}${nonCanonical}${publicId.slice(28)}`;
    expect(() => codec.decode(tampered)).toThrow(InvalidPublicId);
  });
});

describe('[K06-T05] Money دقيق ولا يقبل الأعداد العشرية العائمة', () => {
  it('0.1 + 0.2 is exactly 0.3', () => {
    const sum = Money.of('0.1', 'SDG').add(Money.of('0.2', 'SDG'));
    expect(sum.toFixed()).toBe('0.30');
    expect(sum.equals(Money.of('0.3', 'SDG'))).toBe(true);
  });

  it('rounds half-up to 2 decimals', () => {
    expect(Money.of('1.005', 'SDG').toFixed()).toBe('1.01');
    expect(Money.of('1.004', 'SDG').toFixed()).toBe('1.00');
    expect(Money.of('2.675', 'SDG').toFixed()).toBe('2.68');
  });

  it('refuses a JS number at the constructor', () => {
    // @ts-expect-error - numbers are rejected at runtime and by the type system
    expect(() => Money.of(0.1, 'SDG')).toThrow(TypeError);
  });

  it('refuses a non-decimal string', () => {
    expect(() => Money.of('1e5', 'SDG')).toThrow(TypeError);
    expect(() => Money.of('abc', 'SDG')).toThrow(TypeError);
  });
});

describe('[K06-T06] Money يرفض جمع عملتين مختلفتين', () => {
  it('throws on mixed-currency addition', () => {
    expect(() => Money.of('1.00', 'SDG').add(Money.of('1.00', 'USD'))).toThrow();
  });

  it('throws on mixed-currency comparison', () => {
    expect(() => Money.of('1.00', 'SDG').compare(Money.of('1.00', 'USD'))).toThrow();
  });
});

describe('[ISSUE-015] Money arithmetic validation and rounding policy', () => {
  it('multiplies and divides by decimal strings', () => {
    expect(Money.of('10.00', 'SDG').mul('2.5').toFixed()).toBe('25.00');
    expect(Money.of('-10.00', 'SDG').mul('2').toFixed()).toBe('-20.00');
    expect(Money.of('10.00', 'SDG').mul('0').toFixed()).toBe('0.00');
    expect(Money.of('10.00', 'SDG').div('4').toFixed()).toBe('2.50');
    expect(Money.of('10.00', 'SDG').div('-4').toFixed()).toBe('-2.50');
  });

  it('rejects zero, NaN and Infinity divisors', () => {
    for (const divisor of ['0', '0.0', '-0', '0.000']) {
      expect(() => Money.of('10.00', 'SDG').div(divisor)).toThrow(RangeError);
    }
    for (const divisor of ['NaN', 'Infinity', '-Infinity', '1e2', 'abc', '']) {
      expect(() => Money.of('10.00', 'SDG').div(divisor)).toThrow(TypeError);
    }
  });

  it('rejects invalid multiplication factors and non-string runtime input', () => {
    for (const factor of ['NaN', 'Infinity', '-Infinity', '1e2', 'abc', '']) {
      expect(() => Money.of('10.00', 'SDG').mul(factor)).toThrow(TypeError);
    }
    // @ts-expect-error - numbers are forbidden at runtime as well as by types
    expect(() => Money.of('10.00', 'SDG').mul(2)).toThrow(TypeError);
    // @ts-expect-error - numbers are forbidden at runtime as well as by types
    expect(() => Money.of('10.00', 'SDG').div(2)).toThrow(TypeError);
  });

  it('never serialises Infinity or NaN', () => {
    const json = JSON.stringify(Money.of('1.25', 'SDG'));
    expect(JSON.parse(json)).toEqual({ amount: '1.25', currency: 'SDG' });
    expect(json).not.toMatch(/Infinity|NaN/);
  });

  it('validates scale and keeps half-up rounding explicit', () => {
    expect(() => Money.of('1.00', 'SDG').toFixed(-1)).toThrow(RangeError);
    expect(() => Money.of('1.00', 'SDG').toFixed(1.5)).toThrow(RangeError);
    expect(() => Money.of('1.00', 'SDG').round(2.5)).toThrow(RangeError);
    expect(Money.of('1.005', 'SDG').round().toFixed()).toBe('1.01');
    expect(Money.of('1.005', 'SDG').toFixed()).toBe('1.01');
  });
});

describe('[K06-T07] الأزمنة UTC فقط', () => {
  it('round-trips a UTC instant', () => {
    expect(toUtcIso(parseInstant('2026-01-15T10:00:00Z'))).toBe('2026-01-15T10:00:00.000Z');
  });

  it('rejects a timestamp with no timezone', () => {
    expect(() => parseInstant('2026-01-15T10:00:00')).toThrow(RangeError);
    expect(() => parseInstant('2026-01-15')).toThrow(RangeError);
  });

  it('normalises an offset into UTC', () => {
    expect(toUtcIso(parseInstant('2026-01-15T13:00:00+03:00'))).toBe('2026-01-15T10:00:00.000Z');
  });
});

describe('[K06-T08] صيغة الخطأ الموحدة', () => {
  it('carries code, message_key, details, correlation_id', () => {
    const err = new InvalidPublicId({ reason: 'x' });
    const payload = err.toPayload('01JABC');
    expect(payload).toEqual({
      code: 'INVALID_PUBLIC_ID',
      message_key: 'errors.invalid_public_id',
      details: { reason: 'x' },
      correlation_id: '01JABC',
    });
  });
});

describe('ULID correlation ids', () => {
  it('generates RFC-compatible 26-char ULIDs', () => {
    const id = ulid();
    expect(id).toHaveLength(26);
    expect(isUlid(id)).toBe(true);
  });
});

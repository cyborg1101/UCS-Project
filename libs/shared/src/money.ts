import Decimal from 'decimal.js';

/**
 * Money value object (K06-T05, K06-T06, ISSUE-015).
 *
 * Rules enforced here:
 *  - The only accepted amount/factor/divisor input is a decimal *string*
 *    (never a JS number), optionally signed, without scientific notation.
 *  - Arithmetic uses decimal.js, so 0.1 + 0.2 === 0.3 exactly.
 *  - Arithmetic is exact. The ledger rounding policy is applied explicitly on
 *    serialisation/persistence (`toFixed`) and on `round`: half-up (away from
 *    zero) to `scale` decimals using MONEY_ROUNDING, default MONEY_SCALE.
 *  - Every Money value is finite: NaN and Infinity can never be stored or
 *    serialised, and division by zero is rejected before decimal.js sees it.
 *  - Mixing currencies throws.
 */
export const MONEY_SCALE = 2;
export const MONEY_ROUNDING = Decimal.ROUND_HALF_UP;

/** Decimal strings only: no exponent, no NaN/Infinity, no leading '+'. */
const DECIMAL_RE = /^-?\d+(\.\d+)?$/;

/** Upper bound keeps scale inputs sane and rejects fractional/negative scales. */
const MAX_SCALE = 20;

function parseFiniteDecimal(raw: unknown, field: string): Decimal {
  if (typeof raw !== 'string') {
    throw new TypeError(`Money.${field}() accepts only a decimal string, never a JS number`);
  }
  const text = raw.trim();
  if (!DECIMAL_RE.test(text)) {
    throw new TypeError(`Money.${field}() received a non-decimal string: ${raw}`);
  }
  const value = new Decimal(text);
  if (!value.isFinite()) {
    throw new TypeError(`Money.${field}() requires a finite value`);
  }
  return value;
}

function assertScale(scale: number): void {
  if (!Number.isInteger(scale) || scale < 0 || scale > MAX_SCALE) {
    throw new RangeError(
      `Money scale must be an integer between 0 and ${MAX_SCALE}, got: ${scale}`,
    );
  }
}

export class Money {
  private readonly value: Decimal;
  readonly currency: string;

  private constructor(value: Decimal, currency: string) {
    if (!value.isFinite()) {
      throw new TypeError('Money value must be finite');
    }
    this.value = value;
    this.currency = currency;
  }

  /** Build from a decimal string, e.g. Money.of('12.50', 'SDG'). */
  static of(amount: string, currency: string): Money {
    if (typeof amount !== 'string') {
      throw new TypeError('Money.of() accepts only a decimal string, never a JS number');
    }
    if (!/^[A-Z]{3}$/.test(currency)) {
      throw new TypeError(`Money currency must be a 3-letter ISO code, got: ${currency}`);
    }
    return new Money(parseFiniteDecimal(amount, 'of'), currency);
  }

  static zero(currency: string): Money {
    return Money.of('0', currency);
  }

  private assertSameCurrency(other: Money): void {
    if (this.currency !== other.currency) {
      throw new Error(`Cannot operate on different currencies: ${this.currency} vs ${other.currency}`);
    }
  }

  add(other: Money): Money {
    this.assertSameCurrency(other);
    return new Money(this.value.plus(other.value), this.currency);
  }

  sub(other: Money): Money {
    this.assertSameCurrency(other);
    return new Money(this.value.minus(other.value), this.currency);
  }

  /** Multiply by an integer/quantity (non-monetary factor, given as a string). */
  mul(factor: string): Money {
    const parsed = parseFiniteDecimal(factor, 'mul');
    return new Money(this.value.times(parsed), this.currency);
  }

  /** Divide by a non-monetary, non-zero divisor given as a string. */
  div(divisor: string): Money {
    const parsed = parseFiniteDecimal(divisor, 'div');
    if (parsed.isZero()) {
      throw new RangeError('Money.div() divisor must not be zero');
    }
    return new Money(this.value.dividedBy(parsed), this.currency);
  }

  negate(): Money {
    return new Money(this.value.negated(), this.currency);
  }

  /** Half-up rounded to `scale` decimals, serialised as a plain decimal string. */
  toFixed(scale: number = MONEY_SCALE): string {
    assertScale(scale);
    return this.value.toDecimalPlaces(scale, MONEY_ROUNDING).toFixed(scale);
  }

  /** Rounded copy of this Money to the ledger scale (or an explicit scale). */
  round(scale: number = MONEY_SCALE): Money {
    assertScale(scale);
    return new Money(this.value.toDecimalPlaces(scale, MONEY_ROUNDING), this.currency);
  }

  /** Raw decimal string, unrounded (use toFixed() for persistence). */
  toString(): string {
    return this.value.toString();
  }

  toJSON(): { amount: string; currency: string } {
    // The constructor and every arithmetic path guarantee finiteness; this is a
    // final defensive barrier so JSON can never contain "Infinity"/"NaN".
    if (!this.value.isFinite()) {
      throw new TypeError('Money cannot serialise a non-finite value');
    }
    return { amount: this.toFixed(), currency: this.currency };
  }

  equals(other: Money): boolean {
    return this.currency === other.currency && this.value.equals(other.value);
  }

  compare(other: Money): number {
    this.assertSameCurrency(other);
    return this.value.comparedTo(other.value);
  }

  isZero(): boolean {
    return this.value.isZero();
  }

  isNegative(): boolean {
    return this.value.isNegative();
  }
}

/**
 * @ums/money-time — money and time types shared by the web apps.
 *
 * DR-W2 (SAD §10.5) forbids money from passing through `number`. The wire form is a
 * decimal string (SAD §6.5); this package keeps it a string end to end and refuses to
 * produce a `number` for it.
 */
export type MoneyString = string;
/** True when `value` is a canonical decimal string with at most 2 fraction digits. */
export declare function isMoneyString(value: unknown): value is MoneyString;
/** Assert the wire form. Throws rather than coercing a `number` into money. */
export declare function asMoneyString(value: unknown): MoneyString;
/**
 * Compare two money strings without touching floating point.
 * Returns -1, 0 or 1. Both operands must already be canonical.
 */
export declare function compareMoney(a: MoneyString, b: MoneyString): -1 | 0 | 1;
/** An ISO-8601 UTC instant in microseconds (SAD §6.5), kept as its wire string. */
export type TimestampString = string;
/** True when `value` is a UTC `Z`-terminated ISO-8601 instant with <= 6 fraction digits. */
export declare function isTimestampString(value: unknown): value is TimestampString;
/** Format a Date as the wire timestamp. Always UTC, always `Z`. */
export declare function toTimestampString(when: Date): TimestampString;

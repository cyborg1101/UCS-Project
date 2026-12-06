/**
 * @ums/money-time — money and time types shared by the web apps.
 *
 * DR-W2 (SAD §10.5) forbids money from passing through `number`. The wire form is a
 * decimal string (SAD §6.5); this package keeps it a string end to end and refuses to
 * produce a `number` for it.
 */
const MONEY_RE = /^-?\d{1,15}(\.\d{1,2})?$/;
/** True when `value` is a canonical decimal string with at most 2 fraction digits. */
export function isMoneyString(value) {
    return typeof value === 'string' && MONEY_RE.test(value);
}
/** Assert the wire form. Throws rather than coercing a `number` into money. */
export function asMoneyString(value) {
    if (typeof value === 'number') {
        throw new TypeError('money must be a decimal string, not a number (DR-W2)');
    }
    if (!isMoneyString(value)) {
        throw new TypeError(`not a money string: ${String(value)}`);
    }
    return value;
}
/**
 * Compare two money strings without touching floating point.
 * Returns -1, 0 or 1. Both operands must already be canonical.
 */
export function compareMoney(a, b) {
    const left = asMoneyString(a);
    const right = asMoneyString(b);
    const scale = Math.max(fractionDigits(left), fractionDigits(right));
    const lhs = toScaledInteger(left, scale);
    const rhs = toScaledInteger(right, scale);
    if (lhs < rhs)
        return -1;
    if (lhs > rhs)
        return 1;
    return 0;
}
function fractionDigits(value) {
    const dot = value.indexOf('.');
    return dot === -1 ? 0 : value.length - dot - 1;
}
function toScaledInteger(value, scale) {
    const negative = value.startsWith('-');
    const body = negative ? value.slice(1) : value;
    const [whole = '0', fraction = ''] = body.split('.');
    const padded = fraction.padEnd(scale, '0');
    const digits = `${whole}${padded}`;
    const magnitude = BigInt(digits);
    return negative ? -magnitude : magnitude;
}
const TIMESTAMP_RE = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d{1,6})?Z$/;
/** True when `value` is a UTC `Z`-terminated ISO-8601 instant with <= 6 fraction digits. */
export function isTimestampString(value) {
    return typeof value === 'string' && TIMESTAMP_RE.test(value);
}
/** Format a Date as the wire timestamp. Always UTC, always `Z`. */
export function toTimestampString(when) {
    if (Number.isNaN(when.getTime())) {
        throw new TypeError('invalid Date');
    }
    return when.toISOString().replace(/\.(\d{3})Z$/, '.$1Z');
}
//# sourceMappingURL=index.js.map
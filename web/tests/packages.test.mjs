/**
 * Unit tests for the web packages. Run with `node --test tests/*.test.mjs`.
 *
 * These exercise the behaviour that the boundary rules protect, so a rule and the code it
 * guards cannot drift apart.
 */
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { asMoneyString, isMoneyString, compareMoney, isTimestampString } from '../packages/money-time/src/index.ts';
import { assertAllowedPath, createHttp } from '../packages/http/src/index.ts';
import { parseServerFrame } from '../packages/realtime/src/index.ts';
import { translator, AR, direction } from '../packages/i18n/src/index.ts';

test('money refuses a JS number (DR-W2)', () => {
  assert.throws(() => asMoneyString(10.5), /DR-W2/);
  assert.equal(asMoneyString('10.50'), '10.50');
});

test('money validates canonical strings', () => {
  assert.equal(isMoneyString('0.00'), true);
  assert.equal(isMoneyString('1e5'), false);
  assert.equal(isMoneyString('1.005'), false);
});

test('money comparison avoids floating point', () => {
  // 0.1 + 0.2 !== 0.3 in IEEE-754; the string comparison must still be exact.
  assert.equal(compareMoney('0.30', '0.3'), 0);
  assert.equal(compareMoney('0.30', '0.31'), -1);
  assert.equal(compareMoney('-1.00', '0.00'), -1);
});

test('timestamp accepts only Z-terminated microsecond precision', () => {
  assert.equal(isTimestampString('2026-12-06T09:15:42.123456Z'), true);
  assert.equal(isTimestampString('2026-12-06T09:15:42.1234567Z'), false);
  assert.equal(isTimestampString('2026-12-06T09:15:42+02:00'), false);
});

test('http refuses a path outside /bff and /sync (DR-W3)', () => {
  assertAllowedPath('/bff/x');
  assertAllowedPath('/sync');
  assert.throws(() => assertAllowedPath('/admin/roster'), /DR-M3/);
  assert.throws(() => assertAllowedPath('https://evil.example/bff'), /DR-M3/);
});

test('http surfaces a problem+json body as an error', async () => {
  const fakeFetch = async () =>
    new Response(
      JSON.stringify({ type: 'about:blank', title: 'Forbidden', status: 403, code: 'EXAM-012' }),
      { status: 403, headers: { 'Content-Type': 'application/problem+json' } },
    );
  const http = createHttp('https://api.test', fakeFetch);
  await assert.rejects(() => http.get('/bff/x'), (error) => {
    assert.equal(error.status, 403);
    assert.equal(error.problem.code, 'EXAM-012');
    return true;
  });
});

test('realtime rejects a non-ULID correlation id', () => {
  assert.throws(() => parseServerFrame({ type: 'ack', correlation_id: 'nope', channel: 'c' }), /ULID/);
  assert.deepEqual(parseServerFrame({ type: 'pong' }), { type: 'pong' });
});

test('i18n is Arabic-first and RTL', () => {
  assert.equal(direction('ar'), 'rtl');
  const t = translator(AR);
  assert.equal(t('app.admin.title'), 'لوحة الإدارة');
  // A missing key is visible, not silently English.
  assert.equal(t('missing.key'), 'missing.key');
});

import { describe, expect, it } from 'vitest';
import {
  DEFAULT_LOCALE,
  MESSAGE_KEYS,
  SUPPORTED_LOCALES,
  translate,
  type MessageKey,
} from '@ucs/shared';

/**
 * AC-052 / K06-T08: shared messages are stable i18n keys, Arabic is the
 * mandatory default, and the API never returns prose as the message key.
 */
describe('[AC-052] shared i18n catalog', () => {
  it('gives every message key an Arabic string and a stable key name', () => {
    for (const [key, entry] of Object.entries(MESSAGE_KEYS)) {
      expect(key).toMatch(/^errors\.[a-z0-9_]+$/);
      expect(typeof entry.ar).toBe('string');
      expect(entry.ar.length).toBeGreaterThan(0);
      if (entry.en !== undefined) {
        expect(typeof entry.en).toBe('string');
        expect(entry.en.length).toBeGreaterThan(0);
      }
    }
    expect(Object.keys(MESSAGE_KEYS).length).toBeGreaterThan(0);
  });

  it('defaults to Arabic and supports English where provided', () => {
    expect(DEFAULT_LOCALE).toBe('ar');
    expect(SUPPORTED_LOCALES).toEqual(['ar', 'en']);
    const key: MessageKey = 'errors.cross_tenant_access';
    expect(translate(key)).toBe(MESSAGE_KEYS[key].ar);
    expect(translate(key, 'ar')).toBe(MESSAGE_KEYS[key].ar);
    expect(translate(key, 'en')).toBe(MESSAGE_KEYS[key].en);
  });

  it('falls back to the key itself for an unknown key instead of inventing prose', () => {
    expect(translate('errors.does_not_exist' as MessageKey)).toBe('errors.does_not_exist');
  });
});

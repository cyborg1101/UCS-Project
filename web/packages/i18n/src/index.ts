/**
 * @ums/i18n — Arabic-first strings with an RTL flag (SAD §30.3).
 *
 * A dictionary is a flat map of keys to strings. Missing keys are a bug, not a fallback:
 * `t()` returns the key itself so a gap is visible instead of silently rendering English.
 */

export type Locale = 'ar' | 'en';

export interface Dictionary {
  readonly dir: 'rtl' | 'ltr';
  readonly strings: Readonly<Record<string, string>>;
}

export const AR: Dictionary = {
  dir: 'rtl',
  strings: {
    'app.admin.title': 'لوحة الإدارة',
    'app.proctor.title': 'لوحة المراقب',
    'app.start': 'الصفحة الأولى',
  },
};

export const EN: Dictionary = {
  dir: 'ltr',
  strings: {
    'app.admin.title': 'Administration',
    'app.proctor.title': 'Proctor',
    'app.start': 'Start page',
  },
};

/** A translator bound to one dictionary. Unknown keys return the key, visibly. */
export function translator(dictionary: Dictionary): (key: string) => string {
  return (key: string) => dictionary.strings[key] ?? key;
}

/** The `dir` attribute for a locale. */
export function direction(locale: Locale): 'rtl' | 'ltr' {
  return locale === 'ar' ? 'rtl' : 'ltr';
}

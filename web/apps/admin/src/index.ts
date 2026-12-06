/**
 * The admin app's start page. M6 is structure only: this renders a heading, one line of
 * body text and a disabled button. No feature, no data, no navigation yet.
 */
import { heading, text, button } from '@ums/ui';
import { AR, translator, direction } from '@ums/i18n';

const t = translator(AR);

export interface StartPage {
  readonly dir: 'rtl' | 'ltr';
  readonly children: readonly unknown[];
}

/** Build the start page description for the admin app. */
export function startPage(): StartPage {
  return {
    dir: direction('ar'),
    children: [heading(t('app.admin.title')), text({ text: t('app.start') }), button('…')],
  };
}

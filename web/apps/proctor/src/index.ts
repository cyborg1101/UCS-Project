/**
 * The proctor app's start page. Structure only: no feature, no data, no socket.
 */
import { heading, text, button } from '@ums/ui';
import { AR, translator, direction } from '@ums/i18n';

const t = translator(AR);

export interface StartPage {
  readonly dir: 'rtl' | 'ltr';
  readonly children: readonly unknown[];
}

/** Build the start page description for the proctor app. */
export function startPage(): StartPage {
  return {
    dir: direction('ar'),
    children: [heading(t('app.proctor.title')), text({ text: t('app.start') }), button('…')],
  };
}

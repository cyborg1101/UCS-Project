/**
 * @ums/ui — the shared component primitives. M6 is structure only: no feature UI.
 *
 * A component here returns a plain description object rather than framework-specific
 * JSX, so the package stays framework-free until the UI framework decision lands.
 */

export interface TextProps {
  readonly text: string;
  readonly tone?: 'default' | 'muted' | 'danger';
}

export interface Element {
  readonly tag: 'p' | 'h1' | 'button' | 'span';
  readonly props: Readonly<Record<string, unknown>>;
}

/** A paragraph of body text. */
export function text({ text, tone = 'default' }: TextProps): Element {
  return { tag: 'p', props: { class: `text text--${tone}`, children: text } };
}

/** The page title used by both apps' start page. */
export function heading(title: string): Element {
  return { tag: 'h1', props: { class: 'heading', children: title } };
}

/** A disabled-by-default button; M6 ships no behaviour. */
export function button(label: string): Element {
  return { tag: 'button', props: { class: 'button', disabled: true, children: label } };
}

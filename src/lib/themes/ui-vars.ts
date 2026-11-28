import type { Palette } from './palettes';

/** CSS custom properties the stylesheet (app.css) reads, by name. */
export type UiVars = Record<`--${string}`, string>;

const mix = (color: string, percent: number) => `color-mix(in srgb, ${color} ${percent}%, transparent)`;

/** Every UI colour of a theme: the palette itself plus selection, diff and search colours mixed from it.
 *  `overrides` keeps hand-tuned values (the original light and dark looks). */
export function uiVars(p: Palette, overrides: Partial<UiVars> = {}): UiVars {
  const dark = p.scheme === 'dark';
  const vars: UiVars = {
    '--bg': p.bg, '--bg2': p.bg2, '--bg3': p.bg3, '--fg': p.fg, '--muted': p.muted, '--border': p.border,
    '--accent': p.accent, '--accent-fg': p.accentFg, '--ok': p.ok, '--warn': p.warn, '--err': p.err, '--ai': p.ai,
    '--sel': mix(p.accent, dark ? 22 : 14), '--sel-edge': p.accent,
    '--add-bg': mix(p.ok, dark ? 15 : 12), '--add-gutter': mix(p.ok, dark ? 30 : 24),
    '--del-bg': mix(p.err, dark ? 13 : 10), '--del-gutter': mix(p.err, dark ? 30 : 22),
    '--warn-bg': mix(p.warn, 18),
    '--find-bg': mix(p.warn, 40), '--find-current': mix(`color-mix(in srgb, ${p.warn}, ${p.err})`, 75),
  };
  return { ...vars, ...overrides } as UiVars;
}

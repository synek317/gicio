import type { BundledTheme, ThemeRegistration } from 'shiki';
import { MATRIX_SYNTAX } from './matrix-syntax';
import * as P from './palettes';
import { uiVars, type UiVars } from './ui-vars';

/** Shiki colours for code: a bundled theme by name, or one of ours. */
export type SyntaxTheme = BundledTheme | ThemeRegistration;

export interface ThemeDef {
  id: ThemeId;
  label: string;
  scheme: 'light' | 'dark';
  vars: UiVars;
  syntax: SyntaxTheme;
  /** A different UI font (CSS font-family), when the theme wants one. */
  font?: string;
}

const def = (id: ThemeId, label: string, palette: P.Palette, syntax: SyntaxTheme, overrides?: Partial<UiVars>, font?: string): ThemeDef => ({
  id, label, scheme: palette.scheme, vars: uiVars(palette, overrides), syntax, font,
});

const THEME_IDS = [
  'light', 'dark', 'one-light', 'gruvbox-light', 'solarized-light', 'solarized-dark', 'catppuccin-latte', 'catppuccin-mocha', 'dracula', 'nord',
  'monokai', 'gruvbox-dark', 'one-dark', 'tokyo-night', 'matrix',
] as const;

export type ThemeId = (typeof THEME_IDS)[number];
/** What the user picks: a theme, or light / dark following the system. */
export type ThemeChoice = 'system' | ThemeId;

export const THEMES: readonly ThemeDef[] = [
  def('light', 'Light', P.LIGHT, 'github-light', {
    '--sel': 'rgba(9, 105, 218, 0.14)', '--add-bg': '#e6ffec', '--add-gutter': '#ccffd8', '--del-bg': '#ffebe9', '--del-gutter': '#ffd7d5',
    '--warn-bg': '#fff8c5', '--find-bg': 'rgba(255, 196, 0, 0.38)', '--find-current': 'rgba(255, 128, 0, 0.75)',
  }),
  def('dark', 'Dark', P.DARK, 'github-dark', {
    '--sel': 'rgba(47, 129, 247, 0.22)', '--add-bg': 'rgba(46, 160, 67, 0.15)', '--add-gutter': 'rgba(46, 160, 67, 0.3)',
    '--del-bg': 'rgba(248, 81, 73, 0.13)', '--del-gutter': 'rgba(248, 81, 73, 0.3)', '--warn-bg': 'rgba(187, 128, 9, 0.18)',
    '--find-bg': 'rgba(210, 153, 34, 0.4)', '--find-current': 'rgba(255, 140, 0, 0.7)',
  }),
  def('one-light', 'One Light', P.ONE_LIGHT, 'one-light', {
    '--add-bg': '#e8f5e4', '--add-gutter': '#cfeac7', '--del-bg': '#fbe9e7', '--del-gutter': '#f5d2cd',
  }),
  def('gruvbox-light', 'Gruvbox Light', P.GRUVBOX_LIGHT, 'gruvbox-light-medium', {
    '--add-bg': '#eef0cc', '--add-gutter': '#dfe4ae', '--del-bg': '#fbe0cf', '--del-gutter': '#f4c9b2',
  }),
  def('solarized-light', 'Solarized Light', P.SOLARIZED_LIGHT, 'solarized-light'),
  def('solarized-dark', 'Solarized Dark', P.SOLARIZED_DARK, 'solarized-dark'),
  def('catppuccin-latte', 'Catppuccin Latte', P.CATPPUCCIN_LATTE, 'catppuccin-latte'),
  def('catppuccin-mocha', 'Catppuccin Mocha', P.CATPPUCCIN_MOCHA, 'catppuccin-mocha'),
  def('dracula', 'Dracula', P.DRACULA, 'dracula'),
  def('nord', 'Nord', P.NORD, 'nord'),
  def('monokai', 'Monokai', P.MONOKAI, 'monokai'),
  def('gruvbox-dark', 'Gruvbox Dark', P.GRUVBOX_DARK, 'gruvbox-dark-medium'),
  def('one-dark', 'One Dark', P.ONE_DARK, 'one-dark-pro'),
  def('tokyo-night', 'Tokyo Night', P.TOKYO_NIGHT, 'tokyo-night'),
  def('matrix', 'Matrix', P.MATRIX, MATRIX_SYNTAX, {}, 'var(--mono)'),
];

const byId = new Map(THEMES.map((t) => [t.id, t]));

/** A saved choice, or "system" for anything unknown (a theme that no longer exists, a hand-edited file). */
export function parseThemeChoice(raw: unknown): ThemeChoice {
  return raw === 'system' || (typeof raw === 'string' && byId.has(raw as ThemeId)) ? (raw as ThemeChoice) : 'system';
}

/** The theme a choice means right now. */
export function resolveTheme(choice: ThemeChoice, systemDark: boolean): ThemeDef {
  return byId.get(choice === 'system' ? (systemDark ? 'dark' : 'light') : choice)!;
}

export const choiceLabel = (c: ThemeChoice) => (c === 'system' ? 'System (light or dark)' : byId.get(c)!.label);

/** The name Shiki knows a syntax theme by. */
export const syntaxName = (s: SyntaxTheme) => (typeof s === 'string' ? s : s.name!);

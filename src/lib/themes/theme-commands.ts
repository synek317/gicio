import type { Command } from '../commands';
import { choiceLabel, THEMES, type ThemeChoice } from './catalog';
import { chooseTheme, theme } from './theme.svelte';

/** One palette entry per theme; the palette previews the one under the cursor. */
export function themeCommands(): Command[] {
  const choices: ThemeChoice[] = ['system', ...THEMES.map((t) => t.id)];
  const saved = theme.choice;
  return choices.map((c) => ({
    id: `theme:${c}`,
    group: 'Theme',
    label: `Theme: ${choiceLabel(c)}${c === saved ? ' (current)' : ''}`,
    theme: c,
    run: () => void chooseTheme(c),
  }));
}

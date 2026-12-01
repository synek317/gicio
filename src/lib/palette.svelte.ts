/** Whether the command palette is open, and whether it shows only the keyboard shortcuts (help). */
class PaletteState {
  open = $state(false);
  keysOnly = $state(false);
  /** Text the next opening starts with (typed after ">" in Go to file). */
  prefill = '';
}

export const palette = new PaletteState();

/** Opens the palette (all commands, or the shortcuts only), or closes it when it already shows that. */
export function togglePalette(keysOnly: boolean) {
  const same = palette.open && palette.keysOnly === keysOnly;
  palette.keysOnly = keysOnly;
  palette.open = !same;
}

/** Opens all commands with `query` already typed. */
export function openPaletteWith(query: string) {
  palette.prefill = query;
  palette.keysOnly = false;
  palette.open = true;
}

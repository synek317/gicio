import { columnAt } from './lsp';
import { app } from './state.svelte';
import { selectedTextLines, textHolds } from './text-selection';
import type { Side } from './types';

/** Right-click on code: remember where (and the selected text, when the click is on it), the
 *  ContextMenu component renders the actions. */
export function openMenu(e: MouseEvent, path: string, side: Side, line: number, character?: number) {
  e.preventDefault();
  app.hover = null;
  const text = selectedTextLines();
  app.menu = { x: e.clientX, y: e.clientY, path, side, line, character: character ?? columnAt(e.clientX, e.clientY) ?? 0, text: text && textHolds(text, path, side, line) ? text : null };
}

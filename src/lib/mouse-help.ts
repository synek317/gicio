/** What the mouse does in the diff, shown under the shortcuts in the command palette. */
export const MOUSE_HELP: readonly (readonly [string, string])[] = [
  ['click gutter', 'select a line; shift-click range; ⌘-click toggle; drag to select'],
  ['click • / ✓', 'toggle one line accepted / pending'],
  ['click the bar left of a block', 'accept the whole block of changed lines'],
  ['⌘-click code', 'go to definition'],
  ['right-click code', 'definition, references, open file, ask AI'],
  ['Esc', 'clear selection / close'],
];

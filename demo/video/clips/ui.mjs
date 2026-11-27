// Where things are in gicio's UI, for the clips. When the UI changes, this is the first place to look.
export const ui = (page) => ({
  button: (name, scope = page) => scope.locator('button', { hasText: name }).first(),
  step: (title) => page.locator('.qitem', { hasText: title }).first(),
  /** A changed or context line on the new side of `path`, by a piece of its text. */
  row: (path, text) => page.locator(`.line[data-line^="${path}|new|"]`).filter({ hasText: text }).first(),
  /** The line number of that line, which selects it (the dot next to it would accept it). */
  gutter: (path, text) => page.locator(`.line[data-line^="${path}|new|"]`).filter({ hasText: text }).first().locator('.gutter .no').last(),
  option: (label) => page.locator('.picker-pop .picker-opt', { hasText: label }).first(),
  aiField: () => page.locator('.picker-field').nth(0),
  stepsField: () => page.locator('.picker-field').nth(2),
  selectionBox: () => page.locator('.sel-pop'),
  rightTab: (name) => page.locator('.threads .tabs button', { hasText: name }).first(),
  todoFilter: (name) => page.locator('.todo-filter button', { hasText: name }).first(),
});

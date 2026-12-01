import { keyOf } from './keys';
import { app } from './state.svelte';
import type { AnchorInput, Side } from './types';

/** Text selected with the mouse in the diff, taken as the whole lines it touches: the same as
 *  selecting those lines in the gutter. `keys`: its changed lines, in the order of the view (what
 *  accepting acts on); `anchor`: the lines a discussion about it is on (one file and side); `rows`:
 *  every line it touches, changed or not (`keyOf` form). */
export interface TextLines { keys: string[]; anchor: AnchorInput; rows: Set<string> }

interface Row { path: string; side: Side; line: number }

/** `data-line="path|side|line"` of a diff line (a path may itself hold a `|`). */
function rowOf(el: HTMLElement): Row | null {
  const v = el.dataset.line ?? '';
  const j = v.lastIndexOf('|');
  const i = v.lastIndexOf('|', j - 1);
  const side = v.slice(i + 1, j);
  const line = Number(v.slice(j + 1));
  if (i <= 0 || (side !== 'old' && side !== 'new') || !Number.isInteger(line)) return null;
  return { path: v.slice(0, i), side, line };
}

/** Whether `range` holds any text of `el`: a selection that ends right at the start of the next
 *  line (as after a triple click) or starts at the very end of a line does not take that line. */
function holdsText(range: Range, el: HTMLElement): boolean {
  if (!range.intersectsNode(el)) return false;
  const part = document.createRange();
  part.selectNodeContents(el);
  if (range.compareBoundaryPoints(Range.START_TO_START, part) > 0) part.setStart(range.startContainer, range.startOffset);
  if (range.compareBoundaryPoints(Range.END_TO_END, part) < 0) part.setEnd(range.endContainer, range.endOffset);
  return part.toString().length > 0;
}

/** The lines of the text selected in the diff; null when no text of the diff is selected. */
export function selectedTextLines(): TextLines | null {
  const sel = window.getSelection();
  if (!sel || sel.isCollapsed || !sel.rangeCount) return null;
  const range = sel.getRangeAt(0);
  const scroller = document.getElementById('diff-scroll');
  const common = range.commonAncestorContainer;
  const root = common instanceof HTMLElement ? common : common.parentElement;
  if (!scroller || !root || !scroller.contains(root)) return null;
  const own = root.closest<HTMLElement>('[data-line]');
  const els = own ? [own] : [...root.querySelectorAll<HTMLElement>('[data-line]')];
  const rows = els.filter((el) => holdsText(range, el)).map(rowOf).filter((r): r is Row => !!r);
  if (!rows.length) return null;
  // A discussion is on lines of one file, on one side: the new one when the text has any of it.
  const path = rows[0].path;
  const side: Side = rows.some((r) => r.path === path && r.side === 'new') ? 'new' : 'old';
  const lines = rows.filter((r) => r.path === path && r.side === side).map((r) => r.line);
  const taken = new Set(rows.map((r) => keyOf(r.path, r.side, r.line)));
  const keys = app.orderedKeys.filter((k) => taken.has(k));
  return { keys, anchor: { path, side, start: Math.min(...lines), end: Math.max(...lines) }, rows: taken };
}

/** Whether the text lines include line `line` of `path` on `side`. */
export const textHolds = (t: TextLines, path: string, side: Side, line: number) => t.rows.has(keyOf(path, side, line));

/** Turns the selected text into the gutter selection of its changed lines (whole lines), so the
 *  box next to them and the keys act on it; the text selection goes away. False when it has none. */
export function adoptTextLines(t: TextLines): boolean {
  window.getSelection()?.removeAllRanges();
  if (!t.keys.length) return false;
  app.selection = t.keys;
  app.selAnchor = t.keys[0];
  app.selHead = t.keys.at(-1)!;
  return true;
}

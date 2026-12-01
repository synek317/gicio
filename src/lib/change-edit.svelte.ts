import { closeEditor, editFile } from './actions';
import { api } from './api';
import { app } from './state.svelte';
import type { Hunk } from './types';

/** Editing the code of an AI change in place, in the view of that change. Its lines are numbered as
 *  right after the AI job; the file may have moved on since, so the lines are looked up again. */

/** The hunk being edited, numbered as the file is now. */
export const changeEditing = $state<{ hunk: Hunk | null }>({ hunk: null });

/** Id of a hunk of an AI change while it is edited: apart from the hunks of the review. */
export const changeEditId = (change: string, hunk: Hunk) => `change:${change}:${hunk.id}`;

const newLines = (h: Hunk) => h.lines.filter((l) => l.kind !== 'removed' && l.newNo != null);

/** Whether the hunk has code on the new side to edit (one that only removes lines has none). */
export const canEditChangeHunk = (h: Hunk) => newLines(h).length > 0;

/** Where the hunk's lines (0-based) are in `file` now: where they were, else the nearest place
 *  where all of them are, in that order. Null: they are not in the file any more. */
export function locate(file: string[], lines: string[], at: number): number | null {
  const fits = (i: number) => i >= 0 && i + lines.length <= file.length && lines.every((l, k) => file[i + k] === l);
  for (let d = 0; d <= file.length; d++) {
    if (fits(at - d)) return at - d;
    if (d && fits(at + d)) return at + d;
  }
  return null;
}

/** The same hunk with its new-side lines moved by `delta`. */
function shifted(h: Hunk, delta: number): Hunk {
  if (!delta) return h;
  return { ...h, newStart: h.newStart + delta, lines: h.lines.map((l) => (l.newNo == null ? l : { ...l, newNo: l.newNo + delta })) };
}

/** Opens the in-place editor on a hunk of an AI change. When its code was edited since the AI wrote
 *  it, the whole file opens instead, at that place. */
export async function editChangeHunk(change: string, hunk: Hunk) {
  const id = changeEditId(change, hunk);
  if (app.editing?.hunk === id || !(await closeEditor())) return;
  const lines = newLines(hunk);
  if (!lines.length || !app.snap) return;
  const first = lines[0].newNo!;
  let text: string;
  try {
    text = await api.readFile(`${app.snap.repo}/${hunk.path}`);
  } catch (e) {
    return app.fail(e, { prefix: `Could not read ${hunk.path}` });
  }
  const at = locate(text.split('\n'), lines.map((l) => l.text), first - 1);
  if (at == null) {
    app.toast(`This code in ${hunk.path} changed since the AI wrote it, so the whole file opens instead.`);
    return editFile(hunk.path, first);
  }
  changeEditing.hunk = shifted(hunk, at + 1 - first);
  app.editing = { hunk: id, line: null, offset: null, change };
}

import { editFile, revealLine } from './actions';
import { go } from './nav';
import { app } from './state.svelte';

const lineInDiff = (path: string, line: number) => app.files.get(path)?.hunks.some((h) => h.lines.some((l) => l.newNo === line)) ?? false;

/** Shows a repo file: a file of the change on its diff (at `line` when the diff has it), anything
 *  else in the editor. `inEditor`: the editor for a changed file too, unless it was deleted. */
export function showFile(path: string, line: number | null, inEditor = false) {
  const changed = app.files.get(path);
  if (changed?.status === 'deleted') go({ kind: 'file', path });
  else if (inEditor || !changed) editFile(path, line);
  else if (line == null) go({ kind: 'file', path });
  else if (lineInDiff(path, line)) revealLine(path, 'new', line);
  else editFile(path, line);
}

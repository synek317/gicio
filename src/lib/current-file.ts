import { topFilePath } from './files-nav';
import { app } from './state.svelte';

/** The changed file the reviewer is on: the file shown, else the one of the focused hunk, else the one
 *  at the top of the diff. Null when it is not part of the change. */
export function currentFilePath(): string | null {
  const v = app.view;
  const inChange = (p: string | null | undefined) => (p && app.files.has(p) ? p : null);
  if (v?.kind === 'file') return inChange(v.path);
  if (v?.kind === 'source') return inChange(v.repoPath);
  const focused = app.focusedHunk ? app.viewHunkMap.get(app.focusedHunk)?.path : null;
  return inChange(focused) ?? inChange(topFilePath());
}

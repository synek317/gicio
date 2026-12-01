import { currentChunkId } from './actions';
import { api } from './api';
import { copyText } from './clipboard';
import { confirm } from './confirm';
import { go } from './nav';
import { app, type View } from './state.svelte';

/** What the file list's right-click menu does with a file of the change. */

export const absolutePath = (path: string) => `${app.snap!.repo.replace(/\/+$/, '')}/${path}`;

export const copyFullPath = (path: string) => copyText(absolutePath(path), 'Full path');
export const copyRelativePath = (path: string) => copyText(path, 'Relative path');

/** "src/a.rs" → "src/a copy.rs", "Makefile" → "Makefile copy", "x/.env" → "x/.env copy". */
export function copyName(path: string): string {
  const slash = path.lastIndexOf('/');
  const dot = path.lastIndexOf('.');
  return dot > slash + 1 ? `${path.slice(0, dot)} copy${path.slice(dot)}` : `${path} copy`;
}

/** A new path as typed: trimmed, forward slashes, no leading "./"; an error message when it cannot be one. */
export function checkTarget(raw: string, from: string): { path: string } | { error: string } {
  const path = raw.trim().replaceAll('\\', '/').replace(/^(\.\/)+/, '');
  if (!path) return { error: 'Type a path.' };
  if (path.startsWith('/') || path.split('/').some((p) => p === '..' || p === '')) return { error: 'Use a path inside the repository, relative to its root, without "..".' };
  if (path === from) return { error: 'That is the current path.' };
  return { path };
}

/** An open edit would be lost or written to the wrong file. */
function editsOpen(): boolean {
  if (!app.editorDirty) return false;
  app.toast('Save or discard your edits in the open editor first.', 'error');
  return true;
}

/** The current view, or one in place of it, after `path` was renamed to `to` (null: deleted). */
function follow(path: string, to: string | null) {
  const v = app.view;
  let next: View | null = null;
  if (v?.kind === 'file' && v.path === path) next = to && app.files.has(to) ? { kind: 'file', path: to } : null;
  else if (v?.kind === 'source' && v.repoPath === path) next = to ? { ...v, title: to, absPath: absolutePath(to), repoPath: to } : null;
  else return;
  if (next) return go(next, false);
  const chunk = currentChunkId() ?? app.snap?.chunks[0]?.id;
  go(chunk ? { kind: 'chunk', id: chunk } : { kind: 'todo' }, false);
}

async function apply(op: Promise<import('./types').Snapshot>, done: string): Promise<boolean> {
  try {
    app.applySnapshot(await op);
    app.toast(done);
    return true;
  } catch (e) {
    app.fail(e);
    return false;
  }
}

export async function renameFile(from: string, to: string): Promise<boolean> {
  if (editsOpen()) return false;
  if (!(await apply(api.renameFile(from, to, currentChunkId()), `Renamed ${from} → ${to}.`))) return false;
  follow(from, to);
  return true;
}

export async function duplicateFile(from: string, to: string): Promise<boolean> {
  if (editsOpen()) return false;
  if (!(await apply(api.duplicateFile(from, to, currentChunkId()), `Copied ${from} to ${to}; the copy counts as accepted.`))) return false;
  go({ kind: 'file', path: to });
  return true;
}

/** Deletes the file from the working tree after asking. */
export async function deleteFile(path: string): Promise<boolean> {
  if (editsOpen()) return false;
  const added = app.files.get(path)?.status === 'added';
  const how = added ? 'It is new in this change: unless it is committed or staged somewhere, it is gone for good.' : 'Its version from the base commit stays in git.';
  if (!(await confirm(`Delete ${path} from the working tree? ${how}`, 'Delete file'))) return false;
  if (!(await apply(api.deleteFile(path, currentChunkId()), `Deleted ${path}.`))) return false;
  follow(path, null);
  return true;
}

import { matchPath, type FileQuery } from './file-match';
import type { HistoryEntry, View } from './state.svelte';
import type { FileDiff, FileStatus } from './types';

/** A file Go to file can open; `status`: how the change touches it, null when it doesn't. */
export interface FileEntry { path: string; status: FileStatus | null }
/** A file on the list; `at`: the letters of its path the query matched. */
export interface FileResult { entry: FileEntry; at: number[] }

/** At most this many files are listed: enough to scroll, few enough to draw at once. */
const LIMIT = 200;

/** The repo file a view shows, if it shows one. */
export function viewPath(v: View | null): string | null {
  if (v?.kind === 'file') return v.path;
  if (v?.kind === 'source') return v.repoPath;
  return null;
}

/** Files shown lately, the latest first: the one on screen, then those Back goes to. */
export function recentPaths(current: View | null, history: HistoryEntry[]): string[] {
  const paths = [current, ...history.toReversed().map((h) => h.view)].map(viewPath);
  return [...new Set(paths.filter((p): p is string => !!p))];
}

/** The files of the change (deleted ones too), then the rest of the repository. */
export function fileEntries(changed: FileDiff[], repo: string[]): FileEntry[] {
  const inChange = new Set(changed.map((f) => f.path));
  return [...changed.map((f) => ({ path: f.path, status: f.status })), ...repo.filter((p) => !inChange.has(p)).map((path) => ({ path, status: null }))];
}

/** The list for what was typed. Nothing typed: the files shown lately, then the rest of the change.
 *  Else the best matches, with files of the change and recent ones a little ahead of equal matches. */
export function rankFiles(query: FileQuery, entries: FileEntry[], recent: string[]): FileResult[] {
  if (!query.text) {
    const byPath = new Map(entries.map((e) => [e.path, e]));
    const seen = new Set(recent);
    const first = recent.map((path) => byPath.get(path) ?? { path, status: null });
    const rest = entries.filter((e) => e.status && !seen.has(e.path));
    return [...first, ...rest].slice(0, LIMIT).map((entry) => ({ entry, at: [] }));
  }
  const recency = new Set(recent);
  const hits: (FileResult & { score: number })[] = [];
  for (const entry of entries) {
    const m = matchPath(query.text, entry.path);
    if (!m) continue;
    const bonus = (entry.status ? 2 : 0) + (recency.has(entry.path) ? 1 : 0);
    hits.push({ entry, at: m.at, score: m.score + bonus });
  }
  hits.sort((a, b) => b.score - a.score || a.entry.path.length - b.entry.path.length || a.entry.path.localeCompare(b.entry.path));
  return hits.slice(0, LIMIT).map(({ entry, at }) => ({ entry, at }));
}

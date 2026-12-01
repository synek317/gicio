import { changedKeys } from './keys';
import { app } from './state.svelte';
import type { MarkStatus } from './types';

/** The same choices for any set of changed lines (lines of selected text, a file, a folder), as the
 *  menu of a step offers them, each with the lines it would change: accept the ones not accepted yet,
 *  put off the pending ones (Later), bring back the put-off ones (Back to pending), take back the
 *  accepted ones (Unaccept). An empty list: that choice changes nothing. */
export interface MarkChoices { accept: string[]; defer: string[]; undefer: string[]; unaccept: string[] }

export function markChoices(keys: string[], marks: Map<string, MarkStatus> = app.marks): MarkChoices {
  return {
    accept: keys.filter((k) => marks.get(k) !== 'accepted'),
    defer: keys.filter((k) => !marks.has(k)),
    undefer: keys.filter((k) => marks.get(k) === 'deferred'),
    unaccept: keys.filter((k) => marks.get(k) === 'accepted'),
  };
}

export const anyChoice = (c: MarkChoices) => c.accept.length + c.defer.length + c.undefer.length + c.unaccept.length > 0;

/** The changed lines of a file of the change, or of every file in a folder. */
export function keysUnder(path: string): string[] {
  const dir = `${path.replace(/\/+$/, '')}/`;
  return [...app.files.values()].filter((f) => f.path === path || f.path.startsWith(dir)).flatMap((f) => f.hunks.flatMap(changedKeys));
}

/** "1 line", "3 lines". */
export const lineCount = (n: number) => `${n} line${n === 1 ? '' : 's'}`;

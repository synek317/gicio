// The mock backend's rename, duplicate and delete of a changed file (see `mock.ts`).
import type { FileDiff, FileTexts, Snapshot } from './types';

interface Fixture { snapshot: Snapshot; texts: Record<string, FileTexts> }

function existing(s: Snapshot, path: string): FileDiff {
  const f = s.files.find((f) => f.path === path);
  if (!f || f.status === 'deleted') throw new Error(`${path} is not a file in the working tree`);
  return f;
}

function free(s: Snapshot, path: string) {
  if (!path || path.startsWith('/') || path.split('/').includes('..')) throw new Error(`invalid repo-relative path: "${path}"`);
  if (s.files.some((f) => f.path === path)) throw new Error(`${path} already exists`);
}

/** A file of the fixture under another path; a copy gets hunk ids of its own. */
const moved = (f: FileDiff, to: string, copy: boolean): FileDiff => ({ ...f, path: to, hunks: f.hunks.map((h) => ({ ...h, id: copy ? `${to}#${h.id}` : h.id, path: to })) });

export function mockFileOp(fx: Fixture, s: Snapshot, cmd: string, args: Record<string, string>) {
  if (cmd === 'delete_file') {
    const f = existing(s, args.path);
    if (f.status === 'added') s.files = s.files.filter((x) => x !== f);
    else f.status = 'deleted';
  } else {
    const f = existing(s, args.from);
    free(s, args.to);
    const copy = moved(f, args.to, cmd === 'duplicate_file');
    fx.texts[args.to] = fx.texts[args.from];
    if (cmd === 'rename_file') s.files = s.files.map((x) => (x === f ? copy : x));
    else s.files = [...s.files, { ...copy, status: 'added' }];
  }
  s.version++;
  return { ...s };
}

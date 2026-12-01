// Browser-only stand-in for the Sessions view's backend (`npm run dev`).
import type { Deleted, RequestState, StoredItem } from './stored-sessions.svelte';

const DAY = 24 * 60 * 60 * 1000;
const clean = { uncommitted: 0, unpushed: 0, unknown: false };
const base = { created: null, detail: null, url: null, progress: null, setAside: false, unsaved: clean, usedBy: [], open: false, current: false };

let items: StoredItem[] = [
  { ...base, id: 'request:gitlab.com/group/app@mr-412', kind: 'request', location: 'home', title: 'group/app MR !412', detail: 'Retry failed uploads', url: 'https://gitlab.com/group/app/-/merge_requests/412', dir: '/Users/me/.gicio/gitlab.com/group/app@mr-412', paths: ['/Users/me/.gicio/gitlab.com/group/app@mr-412', '/Users/me/.gicio/gitlab.com/group/app@mr-412.json'], size: 184_000_000, created: Date.now() - 3 * DAY, modified: Date.now() - 2 * 60 * 60 * 1000, progress: { marked: 120, total: 340 }, unsaved: { uncommitted: 2, unpushed: 1, unknown: false }, open: true },
  { ...base, id: 'request:github.com/owner/lib@pr-87', kind: 'request', location: 'home', title: 'owner/lib PR #87', detail: 'Faster parser', url: 'https://github.com/owner/lib/pull/87', dir: '/Users/me/.gicio/github.com/owner/lib@pr-87', paths: ['/Users/me/.gicio/github.com/owner/lib@pr-87'], size: 52_000_000, modified: Date.now() - 12 * DAY, progress: { marked: 90, total: 90 } },
  { ...base, id: 'request:gitlab.com/group/app@mr-388', kind: 'request', location: 'legacy', title: 'group/app MR !388', url: 'https://gitlab.com/group/app/-/merge_requests/388', dir: '/Users/me/Library/Application Support/dev.gicio.app/pull-requests/gitlab.com/group/app/app-mr-388', paths: ['/Users/me/Library/Application Support/dev.gicio.app/pull-requests/gitlab.com/group/app/app-mr-388'], size: 176_000_000, modified: Date.now() - 64 * DAY, progress: { marked: 10, total: 200 }, unsaved: { uncommitted: 0, unpushed: 0, unknown: true } },
  { ...base, id: 'clone:/Users/me/.gicio/gitlab.com/group/app', kind: 'clone', location: 'home', title: 'gitlab.com/group/app', dir: '/Users/me/.gicio/gitlab.com/group/app', paths: ['/Users/me/.gicio/gitlab.com/group/app'], size: 910_000_000, modified: Date.now() - 2 * 60 * 60 * 1000, usedBy: ['/Users/me/.gicio/gitlab.com/group/app@mr-412'] },
  { ...base, id: 'local:/Users/me/code/gicio/.git/gicio/review-uncommitted.json', kind: 'local', location: 'repository', title: 'gicio', detail: 'uncommitted changes', dir: '/Users/me/code/gicio', paths: ['/Users/me/code/gicio/.git/gicio/review-uncommitted.json'], size: 48_000, created: Date.now() - 9 * DAY, modified: Date.now() - 3 * DAY, progress: { marked: 30, total: 75 } },
  { ...base, id: 'local:/Users/me/code/gicio/.git/gicio/review-since-main.1761000000.json', kind: 'local', location: 'repository', title: 'gicio', detail: 'since main', dir: '/Users/me/code/gicio', paths: ['/Users/me/code/gicio/.git/gicio/review-since-main.1761000000.json'], size: 120_000, modified: Date.now() - 40 * DAY, setAside: true },
];

const states: Record<string, RequestState> = { 'https://github.com/owner/lib/pull/87': 'merged', 'https://gitlab.com/group/app/-/merge_requests/412': 'open' };

/** Roughly what the backend tells by the repositories' remotes: the same project path. */
function isCurrent(item: StoredItem, repo: string | null, request: string | null): boolean {
  const name = (repo ?? '').split('/').filter(Boolean).pop() ?? (request ? new URL(request).pathname.split('/')[2] : null);
  if (!name) return false;
  return item.dir === repo || (item.url ?? item.dir ?? '').split(/[/@]/).includes(name);
}

export async function mockStored(cmd: string, args: Record<string, any>): Promise<unknown> {
  switch (cmd) {
    case 'list_stored':
      return structuredClone(items).map((i) => ({ ...i, current: isCurrent(i, args.currentRepo, args.currentRequest) }));
    case 'pull_request_states':
      await new Promise((r) => setTimeout(r, 400));
      return (args.urls as string[]).map((u) => states[u] ?? null);
    case 'delete_stored': {
      const report: Deleted = { deleted: [], freed: 0, failed: [] };
      for (const id of args.ids as string[]) {
        const item = items.find((i) => i.id === id);
        if (!item) continue;
        const unsaved = item.unsaved.uncommitted || item.unsaved.unpushed || item.unsaved.unknown;
        const used = item.usedBy.some((c) => items.some((i) => i.dir === c && !(args.ids as string[]).includes(i.id)));
        const reason = item.open ? 'it is the review open in gicio now' : used ? 'review copies made from it are still there; delete them first' : unsaved && !(args.acceptUnsaved as string[]).includes(id) ? 'it has work that is not saved anywhere else' : null;
        if (reason) report.failed.push({ id, title: item.title, reason });
        else {
          report.deleted.push(id);
          report.freed += item.size;
        }
      }
      items = items.filter((i) => !report.deleted.includes(i.id));
      return report;
    }
  }
  throw new Error(`unknown command ${cmd}`);
}

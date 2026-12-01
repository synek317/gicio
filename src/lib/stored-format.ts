// How the Sessions view describes and picks kept sessions.
import type { CurrentProject, RequestState, StoredItem, Unsaved } from './stored-sessions.svelte';

const DAY = 24 * 60 * 60 * 1000;

/** "812 KB", "1.4 GB". */
export function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`;
  const units = ['KB', 'MB', 'GB', 'TB'];
  let v = n / 1024;
  let i = 0;
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i++;
  }
  return `${v < 10 ? v.toFixed(1) : Math.round(v)} ${units[i]}`;
}

/** "today", "3 days ago", "5 months ago". */
export function formatAge(ms: number | null, now = Date.now()): string {
  if (ms === null) return 'unknown';
  const days = Math.floor((now - ms) / DAY);
  if (days < 1) return 'today';
  if (days === 1) return 'yesterday';
  if (days < 60) return `${days} days ago`;
  return `${Math.round(days / 30)} months ago`;
}

/** "30 Nov, 14:02", with the year when it is not this one. */
export function formatDate(ms: number | null, now = Date.now()): string {
  if (ms === null) return 'unknown';
  const d = new Date(ms);
  const year = d.getFullYear() === new Date(now).getFullYear() ? undefined : 'numeric';
  return d.toLocaleString(undefined, { day: 'numeric', month: 'short', year, hour: '2-digit', minute: '2-digit' });
}

export function olderThan(item: StoredItem, days: number, now = Date.now()): boolean {
  return item.modified !== null && now - item.modified > days * DAY;
}

/** Done with: the request was merged or closed, or every changed line was marked. */
export function finished(item: StoredItem, state: RequestState | null | undefined): boolean {
  if (state === 'merged' || state === 'closed') return true;
  return !!item.progress && item.progress.total > 0 && item.progress.marked >= item.progress.total;
}

export function hasUnsaved(u: Unsaved): boolean {
  return u.uncommitted > 0 || u.unpushed > 0 || u.unknown;
}

/** "2 uncommitted files, 1 commit not pushed". */
export function describeUnsaved(u: Unsaved): string {
  if (u.unknown) return 'cannot check for unsaved work';
  const parts: string[] = [];
  if (u.uncommitted) parts.push(`${u.uncommitted} uncommitted file${u.uncommitted === 1 ? '' : 's'}`);
  if (u.unpushed) parts.push(`${u.unpushed} commit${u.unpushed === 1 ? '' : 's'} not pushed`);
  return parts.join(', ');
}

/** Whether the item can be picked for deleting at all. */
export function deletable(item: StoredItem): boolean {
  return !item.open;
}

export const KIND_TITLE: Record<StoredItem['kind'], string> = {
  request: 'Pull and merge requests',
  local: 'Reviews of local changes',
  clone: 'Clones made by gicio',
};

/** "gicio" for a repository, "group/app" for a request's project; `null` when there is neither. */
export function currentProjectName(p: CurrentProject | null): string | null {
  const dir = p?.repo?.split(/[\\/]/).filter(Boolean).pop();
  if (dir) return dir;
  if (!p?.url) return null;
  try {
    return new URL(p.url).pathname.replace(/^\//, '').split(/\/(?:-\/)?(?:pull|merge_requests)\//)[0] || null;
  } catch {
    return null;
  }
}

// The Sessions view: what gicio keeps on disk between reviews (reviews of requests with their review
// copies, gicio's clones, reviews of repositories' own changes), how much space it takes, and
// cleaning it up.
import { invoke } from '@tauri-apps/api/core';
import { toAppError } from './app-error';
import { inTauri } from './api';
import { loadRecent } from './settings';

export type StoredKind = 'request' | 'local' | 'clone';
export type RequestState = 'open' | 'merged' | 'closed';

export interface Unsaved {
  uncommitted: number;
  unpushed: number;
  /** git could not tell. */
  unknown: boolean;
}

export interface StoredItem {
  id: string;
  kind: StoredKind;
  /** `legacy`: where versions before `~/.gicio` kept it. */
  location: 'home' | 'legacy' | 'repository';
  title: string;
  detail: string | null;
  url: string | null;
  dir: string | null;
  /** Everything deleting it removes. */
  paths: string[];
  /** Bytes on disk. */
  size: number;
  /** When the review was started (the clone made), in Unix milliseconds. */
  created: number | null;
  /** Last change, in Unix milliseconds. */
  modified: number | null;
  progress: { marked: number; total: number } | null;
  /** Only reviews moved aside when one was started fresh. */
  setAside: boolean;
  unsaved: Unsaved;
  /** Clones: review copies made from it. */
  usedBy: string[];
  /** The review open now: it cannot be deleted. */
  open: boolean;
  /** Belongs to the project the reviewer is working on: shown apart from the rest. */
  current: boolean;
}

/** The project the reviewer is working on: a repository (or review copy), a request, or both. */
export interface CurrentProject {
  repo: string | null;
  url: string | null;
}

export interface Deleted {
  deleted: string[];
  freed: number;
  failed: { id: string; title: string; reason: string }[];
}

async function call<T>(cmd: string, args: Record<string, unknown>): Promise<T> {
  if (!inTauri) return (await import('./stored-sessions-mock')).mockStored(cmd, args) as Promise<T>;
  return invoke<T>(cmd, args).catch((e) => Promise.reject(toAppError(e)));
}

/** The repositories opened from the start screen: their own reviews are listed too. */
function repos(): string[] {
  const r = loadRecent();
  return [...new Set([r.repo, ...r.recent].filter(Boolean))];
}

class StoredSessions {
  open = $state(false);
  items = $state<StoredItem[]>([]);
  loading = $state(false);
  error = $state('');
  /** By request URL, as the forge's CLI tells; missing while asked, `null` when it cannot tell. */
  states = $state<Record<string, RequestState | null>>({});
  /** Its items are shown apart from the rest. */
  current = $state<CurrentProject | null>(null);

  show(current: CurrentProject | null) {
    this.current = current;
    this.open = true;
    this.load();
  }

  async load() {
    this.loading = true;
    this.error = '';
    try {
      this.items = await call<StoredItem[]>('list_stored', { repos: repos(), currentRepo: this.current?.repo || null, currentRequest: this.current?.url || null });
      this.loadStates();
    } catch (e) {
      this.error = String(e);
    } finally {
      this.loading = false;
    }
  }

  /** In the background: one gh/glab call per request not asked about yet. */
  private async loadStates() {
    const urls = [...new Set(this.items.map((i) => i.url).filter((u): u is string => !!u && !(u in this.states)))];
    if (!urls.length) return;
    try {
      const states = await call<(RequestState | null)[]>('pull_request_states', { urls });
      urls.forEach((u, i) => (this.states[u] = states[i] ?? null));
    } catch {
      urls.forEach((u) => (this.states[u] = null));
    }
  }

  /** Deletes `ids`; the work not saved elsewhere is lost only with the ones in `acceptUnsaved`. */
  async remove(ids: string[], acceptUnsaved: string[]): Promise<Deleted> {
    const report = await call<Deleted>('delete_stored', { ids, acceptUnsaved, repos: repos() });
    await this.load();
    return report;
  }
}

export const storedSessions = new StoredSessions();

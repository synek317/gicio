import { api } from './api';
import { app } from './state.svelte';

/** Go to file (⌘P): whether it is open, and the files of the whole repository it last read. */
class QuickOpenState {
  open = $state(false);
  /** Repo-relative paths of every file git lists; null until read for the open repository. */
  repoFiles = $state<string[] | null>(null);
  /** The repository `repoFiles` came from. */
  repo: string | null = null;
}

export const quickOpen = new QuickOpenState();

/** Opens Go to file, or closes it when open. */
export function toggleQuickOpen() {
  quickOpen.open = !quickOpen.open;
  if (quickOpen.open) void readRepoFiles();
}

/** Reads the file list again on every opening (files come and go); the last list shows meanwhile. */
async function readRepoFiles() {
  const repo = app.snap?.repo ?? null;
  if (repo !== quickOpen.repo) quickOpen.repoFiles = null;
  quickOpen.repo = repo;
  try {
    const files = await api.repoFiles();
    if (quickOpen.repo === repo) quickOpen.repoFiles = files;
  } catch (e) {
    // The changed files still show; say why the rest of the repository is missing.
    if (quickOpen.repo === repo) quickOpen.repoFiles ??= [];
    app.fail(e);
  }
}

import { api } from './api';
import type { BackendForm } from './backend-form';
import { openReview } from './open-review';
import { syncComments } from './pull-request-comments';
import type { StartOptions } from './start-options';
import { app } from './state.svelte';

/** Fetches a pull or merge request into its own review copy (from the first clone of its project
 *  among `candidates`, else a clone of gicio's own) and opens the review of everything it changes.
 *  Without the reviewer's own `intent`, the request's title and description are the description. */
export async function openPullRequest(url: string, candidates: string[], o: StartOptions, backend: BackendForm, intent = '', fresh = false, resume: string | null = null) {
  const pr = await api.preparePullRequest(url, candidates);
  if (pr.warning) app.toast(pr.warning, 'info', 20000);
  await openReview(pr.repo, { ...o, scope: 'since', base: pr.base }, backend, intent.trim() || pr.description || '', fresh, pr.info, resume);
  // In the background: the review is usable meanwhile.
  syncComments(true);
}

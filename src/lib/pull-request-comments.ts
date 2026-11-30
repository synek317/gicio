import { run } from './actions';
import { api } from './api';
import { pullRequestLabel } from './pull-request-url';
import { app } from './state.svelte';

/** `PR` or `MR`, for the review under way. */
export function requestKind(): string {
  const url = app.snap?.pullRequest?.url;
  return url && pullRequestLabel(url)?.startsWith('MR') ? 'MR' : 'PR';
}

/** Reads what is new on the request into the discussions. `quiet`: right after opening, where a
 *  missing `gh`/`glab` is worth a note, not an error, and nothing new needs no word at all. */
export async function syncComments(quiet = false) {
  try {
    const { added: n, snapshot } = await api.syncPullRequestComments();
    app.applySnapshot(snapshot);
    if (n || !quiet) app.toast(n ? `${n} new comment(s) from the ${requestKind()}.` : `No new comments on the ${requestKind()}.`, 'info');
  } catch (e) {
    // Often the forge's CLI is missing or signed out: once that is sorted out, it can run again.
    app.fail(e, { kind: quiet ? 'info' : 'error', retry: () => syncComments() });
  }
}

/** Posts message `index` of `thread` to the request. */
export function postToRequest(thread: string, index: number) {
  return run(api.postToPullRequest(thread, index));
}

import { api } from './api';
import { settings } from './app-settings.svelte';
import { requestKind } from './request-kind';
import { app } from './state.svelte';

/** Whether a comment left now goes straight to the pull or merge request under review. */
export const autoPostsComments = () => settings.value.prefs.autoPostComments && !!app.snap?.pullRequest;

/** The comment just left in `discussion` (its last message, still only here), or -1. */
function lastComment(discussion: string): number {
  const d = app.snap?.discussions.find((t) => t.id === discussion);
  const i = (d?.messages.length ?? 0) - 1;
  const m = d?.messages[i];
  return m && m.author.kind === 'human' && m.kind === 'text' && m.remote == null ? i : -1;
}

/** Posts message `index` of `discussion` in the review of `repo` unless it is on the request already
 *  (posted meanwhile from its own button, or by an earlier try). True once it is there. */
async function post(repo: string, discussion: string, index: number): Promise<boolean> {
  // A Retry clicked after another review was opened has nothing to post there.
  if (app.snap?.repo !== repo) return false;
  const m = app.snap.discussions.find((t) => t.id === discussion)?.messages[index];
  if (!m) return false;
  if (m.remote != null) return true;
  try {
    app.applySnapshot(await api.postToPullRequest(discussion, index));
    return true;
  } catch (e) {
    // Not retried by itself: when the forge took the comment but the answer got lost, a second try
    // would post it twice. Retry is offered instead, and the message keeps its own Post button.
    app.fail(e, { prefix: `The comment stays here, not posted to the ${requestKind()}`, retry: () => void post(repo, discussion, index) });
    return false;
  }
}

/** With "Post comments right away" on, in the review of a pull or merge request: posts the comment
 *  just left in `discussion` there. Null when that does not apply, else whether it got posted. */
export async function autoPostComment(discussion: string): Promise<boolean | null> {
  if (!autoPostsComments()) return null;
  const i = lastComment(discussion);
  return i < 0 ? null : post(app.snap!.repo, discussion, i);
}

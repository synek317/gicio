import { run } from './actions';
import { api } from './api';
import { confirm } from './confirm';
import { requestKind } from './request-kind';
import { app } from './state.svelte';
import type { Discussion } from './types';

/** What the reviewer can do with a discussion itself, wherever it is shown (To do, the panel). */

export const resolveDiscussion = (t: Discussion) => run(api.setDiscussionStatus(t.id, 'resolved'));
export const reopenDiscussion = (t: Discussion) => run(api.setDiscussionStatus(t.id, 'open'));

/** What deleting also does, said before it happens. */
function consequences(t: Discussion): string {
  const parts = [];
  if (t.finding) parts.push('Its finding is dismissed.');
  if (t.remote || t.messages.some((m) => m.remote != null)) parts.push(`It stays on the ${requestKind()}; syncing its comments again does not bring it back (new ones do).`);
  return parts.join(' ');
}

/** Deletes a discussion after asking: for one that leads nowhere, e.g. about code long gone. */
export async function deleteDiscussion(t: Discussion) {
  if (t.busy) return app.toast('The AI is still working on this discussion. Stop its job first.', 'error');
  const no = app.discussionNo.get(t.id);
  if (!(await confirm(`Delete discussion${no ? ` #${no}` : ''} with all its messages? ${consequences(t)}`.trim(), 'Delete discussion'))) return;
  if (!(await run(api.deleteDiscussion(t.id)))) return;
  if (app.activeDiscussion === t.id) app.activeDiscussion = null;
  app.toast('Discussion deleted.');
}

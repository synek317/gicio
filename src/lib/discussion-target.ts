import { stepOnScreen } from './actions';
import { showPanel } from './panels.svelte';
import { app } from './state.svelte';
import type { AnchorInput, Discussion } from './types';

/** Where the one box of the discussions panel writes to, which is also what the panel shows: a
 *  discussion picked in it, the discussion about the whole change, or a new one about lines
 *  (picked for it), the step on screen, or (outside a step) the whole change. */
export type DiscussionTarget =
  | { kind: 'discussion'; discussion: Discussion }
  | { kind: 'whole' }
  | { kind: 'new'; chunk: string | null; anchor: AnchorInput | null };

export function discussionTarget(): DiscussionTarget {
  if (app.composer) return { kind: 'new', chunk: app.composer.chunk, anchor: app.composer.anchor };
  if (app.convScope === 'whole') return { kind: 'whole' };
  const discussion = app.activeDiscussion ? app.snap?.discussions.find((t) => t.id === app.activeDiscussion) : undefined;
  if (discussion) return { kind: 'discussion', discussion };
  return { kind: 'new', chunk: stepOnScreen(), anchor: null };
}

/** The "+" tab: a new discussion about the step on screen. */
export function showNewDiscussion() {
  app.composer = null;
  app.activeDiscussion = null;
  app.convScope = 'here';
}

/** Add new in To do: a new discussion about the whole change, with the cursor in the box. */
export function writeTodo() {
  showNewDiscussion();
  showPanel('right');
  app.chatFocus++;
}

/** The Δ tab: the summary and the discussion about the change as a whole. */
export function showWholeChange() {
  app.composer = null;
  app.convScope = 'whole';
}

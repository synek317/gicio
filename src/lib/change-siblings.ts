import type { AgentChange, Snapshot } from './types';

/** The changes the AI made in the same discussion as `change`, oldest first (just `change` when it
 *  came from no discussion). Each answer of the AI that edits code is a change of its own. */
export function relatedChanges(s: Snapshot | null, change: AgentChange | undefined): AgentChange[] {
  if (!s || !change) return [];
  if (!change.discussion) return [change];
  return s.changes.filter((c) => c.discussion === change.discussion);
}

/** Which change a view of `shown` moves to when the changes of its discussion went from `before` to
 *  `now`: the newest one, if the view showed the newest one before; else it stays. */
export function followNewest(shown: string, before: string | undefined, now: AgentChange[]): string {
  const newest = now.at(-1)?.id;
  return newest && before === shown && newest !== shown ? newest : shown;
}

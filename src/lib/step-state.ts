import type { ProgressState } from './progress';
import type { Discussion } from './types';

/** A step whose lines are all decided is not done while one of its discussions is open. */
export function withDiscussions(st: ProgressState, discussions: Discussion[]): ProgressState {
  if (st !== 'done' && st !== 'deferred') return st;
  return discussions.some((t) => t.status === 'open') ? 'started' : st;
}

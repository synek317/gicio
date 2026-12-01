import type { ProgressState } from './progress';
import type { Thread } from './types';

/** A step whose lines are all decided is not done while one of its conversations is open. */
export function withThreads(st: ProgressState, threads: Thread[]): ProgressState {
  if (st !== 'done' && st !== 'deferred') return st;
  return threads.some((t) => t.status === 'open') ? 'started' : st;
}

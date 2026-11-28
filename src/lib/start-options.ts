import { DEFAULT_STEP_COUNT } from './step-count';
import type { FileSplit, Snapshot, StepCount } from './types';

/** Everything the start screen asks besides the repository and the AI. */
export interface StartOptions {
  /** `pr`: a pull or merge request given by its URL (asked for on the start screen only). */
  scope: 'uncommitted' | 'since' | 'pr';
  base: string;
  stage: 'memory' | 'index';
  order: 'ai' | 'files';
  /** How the AI splits the change; only used with the `ai` order. */
  steps: StepCount;
  /** How the steps are split without AI; only used with the `files` order. */
  split: FileSplit;
  /** Leave out changes that only touch whitespace. Missing in defaults saved before it existed. */
  ignoreWhitespace?: boolean;
  /** Let the AI review the whole change as soon as the review opens. Only the start screen sets it
   *  (on unless turned off), so changing the settings of an open review never starts one. */
  aiReview?: boolean;
}

export const defaultStartOptions = (): StartOptions => ({ scope: 'uncommitted', base: 'main', stage: 'memory', order: 'ai', steps: DEFAULT_STEP_COUNT, split: 'file', ignoreWhitespace: false });

export function baseOf(o: StartOptions): string {
  return o.scope === 'uncommitted' ? 'HEAD' : o.base;
}

/** Staging only makes sense for uncommitted changes (the index sits on top of HEAD). */
export function stageOf(o: StartOptions): 'memory' | 'index' {
  return o.scope === 'uncommitted' ? o.stage : 'memory';
}

/** Why a review with these choices would be empty, and what to do about it. */
export function nothingToReview(o: StartOptions): string {
  if (o.scope === 'since') return `Nothing has changed since ${o.base}, so there is nothing to review.`;
  return 'There are no uncommitted changes to review. For what is already committed, choose “Everything since a branch or commit”.';
}

export function optionsOf(s: Snapshot): StartOptions {
  const uncommitted = s.baseRef === 'HEAD';
  return { scope: uncommitted ? 'uncommitted' : 'since', base: uncommitted ? 'main' : s.baseRef, stage: s.stageMode, order: s.plannedByAi ? 'ai' : 'files', steps: s.stepCount, split: s.fileSplit, ignoreWhitespace: s.diffOptions.ignoreWhitespace };
}

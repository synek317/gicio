import { plan, run } from './actions';
import { api } from './api';
import type { FileSplit, StepCount } from './types';

export interface ReplanChoice {
  order: 'ai' | 'files';
  steps: StepCount;
  split: FileSplit;
  /** Keep the steps with marks or conversations as they are and plan only the rest (AI only). */
  onlyNotStarted: boolean;
}

/** Splits the open review into steps again. Marks stay on their lines and conversations follow their
 *  code to the new steps (the backend moves them); the reviewer stays where they are. */
export async function replanSteps(c: ReplanChoice) {
  if (c.order === 'ai') return plan(c.onlyNotStarted, c.steps, true);
  await run(api.planByFiles(c.split));
}

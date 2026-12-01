// The reviews kept for the review about to be started (the current one and the ones moved aside
// when a review was started fresh), asked about on the start screen.
import { invoke } from '@tauri-apps/api/core';
import { toAppError } from './app-error';
import { inTauri } from './api';

/** What the start screen is about to review. */
export type ReviewTarget = { kind: 'repository'; repo: string; base: string } | { kind: 'request'; url: string };

export interface KeptReview {
  /** Names it when continuing or deleting it. */
  name: string;
  path: string;
  /** Moved aside when a review was started fresh. */
  setAside: boolean;
  /** Unix milliseconds. */
  created: number | null;
  /** The last save, in Unix milliseconds. */
  modified: number | null;
  progress: { marked: number; total: number } | null;
  discussions: number;
}

/** How the reviewer wants to start: continue one, start anew next to them, or delete them first. */
export type KeptChoice = { kind: 'continue'; name: string } | { kind: 'new' } | { kind: 'replace' };

async function call<T>(cmd: string, args: Record<string, unknown>): Promise<T> {
  if (!inTauri) return (await import('./kept-reviews-mock')).mockKept(cmd, args) as Promise<T>;
  return invoke<T>(cmd, args).catch((e) => Promise.reject(toAppError(e)));
}

export const keptReviews = (target: ReviewTarget) => call<KeptReview[]>('kept_reviews', { target });

/** Only their files: a request's review copy stays. */
export const discardKeptReviews = (target: ReviewTarget, names: string[]) => call<void>('discard_kept_reviews', { target, names });

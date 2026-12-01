import { pullRequestLabel } from './pull-request-url';
import { app } from './state.svelte';

/** `PR` or `MR`, for the review under way. */
export function requestKind(): string {
  const url = app.snap?.pullRequest?.url;
  return url && pullRequestLabel(url)?.startsWith('MR') ? 'MR' : 'PR';
}

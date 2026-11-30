import { app } from './state.svelte';
import type { JobInfo, JobKind } from './types';

/** How to run a failed AI step again: the same request, with whatever AI, model and sign-ins the
 *  review has by then. Offered on the failure's notice and next to the job in the AI activity. */
export type Retry = () => void;

const byJob = new Map<string, Retry>();
/** Steps that run one at a time (planning): the latest job of the kind is the one to run again. */
const byKind = new Map<JobKind, Retry>();
/** Jobs that fail in the background, where nothing awaits them: their failure gets a notice. */
const announced = new Set<string>();

export function retryJob(id: string, retry: Retry) {
  byJob.set(id, retry);
  announced.add(id);
}

/** For a step whose caller already reports its failure (it awaits the job). */
export function retryKind(kind: JobKind, retry: Retry) {
  byKind.set(kind, retry);
}

export function retryOf(job: JobInfo, jobs: JobInfo[]): Retry | undefined {
  if (job.status !== 'failed') return undefined;
  const own = byJob.get(job.id);
  if (own) return own;
  return jobs.findLast((j) => j.kind === job.kind)?.id === job.id ? byKind.get(job.kind) : undefined;
}

/** Takes the new job list; a background job that just failed gets a notice that can run it again. */
export function updateJobs(jobs: JobInfo[]) {
  for (const j of jobs) {
    if (j.status !== 'failed' || !announced.delete(j.id)) continue;
    const retry = byJob.get(j.id);
    if (j.error) app.fail(j.error, { prefix: `${j.title} failed`, retry });
    else app.toast(`${j.title} failed${j.log.at(-1) ? `: ${j.log.at(-1)}` : '.'}`, 'error', 15000, retry);
  }
  app.jobs = jobs;
}

import type { HandBackInfo, HandBackPlan, ReviewVerdict } from './types';

/** What the reviewer is choosing in the wrap-up dialog of a pull or merge request. */
export interface HandBackDraft {
  verdict: ReviewVerdict | 'none';
  note: string;
  changes: 'keep' | 'pushToSource' | 'newRequest';
  message: string;
  branch: string;
  title: string;
}

export function newDraft(info: HandBackInfo, finished: boolean): HandBackDraft {
  return {
    verdict: finished ? 'approve' : 'requestChanges',
    note: '',
    changes: 'keep',
    message: `Changes from the review of ${info.label}`,
    branch: info.suggestedBranch,
    title: `Review changes for ${info.label}`,
  };
}

/** Why the request's own branch cannot take the changes, or `null`. */
export function pushToSourceBlocked(info: HandBackInfo): string | null {
  const s = info.source;
  if (!s) return info.sourceError ?? 'the branch of the request is unknown';
  if (!s.open) return `${info.label} is no longer open`;
  if (!s.writable) return `${info.label} comes from a fork whose author does not allow others to push to it`;
  return null;
}

/** Why a new request into the reviewed branch cannot be opened, or `null`. */
export function newRequestBlocked(info: HandBackInfo): string | null {
  const s = info.source;
  if (!s) return info.sourceError ?? 'the branch of the request is unknown';
  if (!s.open) return `${info.label} is no longer open`;
  if (s.fork) return `${info.label} comes from a fork: a request into its branch would have to be opened there`;
  return null;
}

/** Git's rules for branch names, as the backend checks them. */
export function validBranch(name: string): boolean {
  const n = name.trim();
  if (!n || n === '@' || n.startsWith('-') || n.endsWith('.') || n.includes('..') || n.includes('@{')) return false;
  if (/[\s~^:?*[\\\x00-\x1f\x7f]/.test(n)) return false;
  return n.split('/').every((p) => p && !p.startsWith('.') && !p.endsWith('.lock'));
}

/** What is still missing before the draft can be sent, or `null`. */
export function problem(d: HandBackDraft, info: HandBackInfo): string | null {
  const pushing = d.changes !== 'keep' && info.changes.length > 0;
  if (d.verdict === 'none' && !pushing) return 'Choose a verdict, or what to do with your changes.';
  if (d.verdict !== 'none' && d.verdict !== 'approve' && !d.note.trim()) return 'Write a comment to go with it.';
  if (!pushing) return null;
  const blocked = d.changes === 'pushToSource' ? pushToSourceBlocked(info) : newRequestBlocked(info);
  if (blocked) return `Cannot push: ${blocked}.`;
  if (!d.message.trim()) return 'Write a commit message.';
  if (d.changes === 'newRequest') {
    if (!validBranch(d.branch)) return 'Choose a valid name for the new branch.';
    if (!d.title.trim() || /[\r\n]/.test(d.title.trim())) return 'Give the new request a one-line title.';
  }
  return null;
}

export function planOf(d: HandBackDraft, info: HandBackInfo): HandBackPlan {
  const pushing = d.changes !== 'keep' && info.changes.length > 0;
  const message = d.message.trim();
  return {
    changes: !pushing ? null : d.changes === 'pushToSource' ? { kind: 'pushToSource', message } : { kind: 'newRequest', message, branch: d.branch.trim(), title: d.title.trim() },
    verdict: d.verdict === 'none' ? null : { verdict: d.verdict, note: d.note.trim() || null },
  };
}

function host(info: HandBackInfo): string {
  return info.forge === 'github' ? 'GitHub' : 'GitLab';
}

function request(info: HandBackInfo): string {
  return info.forge === 'github' ? 'pull request' : 'merge request';
}

/** Every step the plan takes, in order, for the reviewer to confirm. */
export function steps(plan: HandBackPlan, info: HandBackInfo): string[] {
  const out: string[] = [];
  const c = plan.changes;
  if (c) {
    const subject = c.message.split('\n')[0];
    out.push(`Commit ${info.changes.length} changed file(s) of the review copy as “${subject}”.`);
    const src = info.source!;
    if (c.kind === 'pushToSource') out.push(`Push that commit to branch ${src.branch} of ${src.project} on ${host(info)}: it becomes part of ${info.label}.`);
    else {
      out.push(`Push it to a new branch ${c.branch} of ${src.project} on ${host(info)}.`);
      out.push(`Open a ${request(info)} “${c.title}” from ${c.branch} into ${src.branch}.`);
    }
  }
  const v = plan.verdict;
  if (v) {
    const withNote = v.note ? ` with your comment` : '';
    if (v.verdict === 'approve') out.push(`Approve ${info.label}${withNote}${c?.kind === 'pushToSource' ? ', including your commit' : ''}.`);
    else if (v.verdict === 'comment') out.push(`Post your comment on ${info.label}.`);
    else if (info.forge === 'github') out.push(`Request changes on ${info.label}${withNote}.`);
    else out.push(`Withdraw your approval of ${info.label}, if you gave one, and post your comment (GitLab's API has no “request changes”).`);
  }
  return out;
}

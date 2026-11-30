import type { HandBackInfo, HandBackPlan } from './types';

/** The three ways to wrap up the review of a pull or merge request. */
export type HandBackKind = HandBackPlan['kind'];

/** What the reviewer is choosing in the wrap-up dialog. */
export interface HandBackDraft {
  kind: HandBackKind;
  note: string;
  message: string;
  branch: string;
  title: string;
}

export function newDraft(info: HandBackInfo): HandBackDraft {
  return {
    kind: info.changes.length ? 'suggest' : 'approve',
    note: '',
    message: '',
    branch: info.suggestedBranch,
    title: `Review changes for ${info.label}`,
  };
}

/** "pull request" or "merge request". */
export function requestKind(info: HandBackInfo): string {
  return info.forge === 'github' ? 'pull request' : 'merge request';
}

export function host(info: HandBackInfo): string {
  return info.forge === 'github' ? 'GitHub' : 'GitLab';
}

/** Why `kind` cannot be chosen at all, or `null`. */
export function blocked(kind: HandBackKind, info: HandBackInfo): string | null {
  const d = info.details;
  if (!d) return info.detailsError ?? `${host(info)} did not say what the request is`;
  if (!d.open) return `${info.label} is no longer open`;
  if (kind !== 'newRequest' && info.stale) return `${info.label} has commits this review does not show: open its URL again first`;
  if (kind !== 'approve' && !info.changes.length) return 'the review copy has no changes';
  if (kind === 'newRequest' && d.fork) return `${info.label} comes from a fork: a ${requestKind(info)} into its branch would have to be opened there`;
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
  const why = blocked(d.kind, info);
  if (why) return `Not possible: ${why}.`;
  if (d.kind !== 'newRequest') return null;
  if (!validBranch(d.branch)) return 'Choose a valid name for the new branch.';
  if (!d.message.trim()) return 'Write a commit message, or let the AI write one.';
  if (!d.title.trim() || /[\r\n]/.test(d.title.trim())) return `Give the ${requestKind(info)} a one-line title.`;
  return null;
}

export function planOf(d: HandBackDraft): HandBackPlan {
  if (d.kind === 'newRequest') return { kind: 'newRequest', message: d.message.trim(), branch: d.branch.trim(), title: d.title.trim() };
  return { kind: d.kind, note: d.note.trim() || null };
}

/** Every step the plan takes, in order, for the reviewer to confirm. */
export function steps(plan: HandBackPlan, info: HandBackInfo): string[] {
  const d = info.details!;
  const files = `${info.changes.length} changed file(s)`;
  switch (plan.kind) {
    case 'approve': {
      const out = [`Approve ${info.label}${plan.note ? ' with your comment' : ''}.`];
      if (info.changes.length) out.push(`Your ${files} in the review copy are not sent: they stay there.`);
      return out;
    }
    case 'suggest':
      return [
        `Post your changes to ${files} as suggestions on the lines of ${info.label}, which ${d.author.username} can apply from ${host(info)}.`,
        `Post what cannot go on lines (new, deleted or renamed files, lines outside the diff)${plan.note ? ' and your comment' : ''} as one general comment.`,
      ];
    case 'newRequest':
      return [
        `Commit ${files} of the review copy as “${plan.message.split('\n')[0]}”.`,
        `Push it to a new branch ${plan.branch} of ${d.project} on ${host(info)}.`,
        `Open a ${requestKind(info)} “${plan.title}” from ${plan.branch} into ${d.branch}, assigned to ${d.author.username}.`,
      ];
  }
}

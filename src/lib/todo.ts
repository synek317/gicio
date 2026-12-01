import { awaitsAnswer } from './awaits-answer';
import { needsWork } from './requirement-status';
import type { AgentChange, Finding, Requirement, Snapshot, Discussion } from './types';

/** Something the reviewer still has to deal with, wherever it came from. */
export type TodoItem =
  | { kind: 'change'; id: string; change: AgentChange }
  | { kind: 'discussion'; id: string; discussion: Discussion }
  | { kind: 'finding'; id: string; finding: Finding }
  | { kind: 'requirement'; id: string; requirement: Requirement };

export type TodoKind = TodoItem['kind'];

export const TODO_KINDS: { kind: TodoKind; label: string }[] = [
  { kind: 'change', label: 'AI changes' },
  { kind: 'discussion', label: 'Discussions' },
  { kind: 'finding', label: 'Findings' },
  { kind: 'requirement', label: 'Description' },
];

const openFinding = (f: Finding) => f.status === 'open' || f.status === 'fixing';
const openRequirement = (r: Requirement) => needsWork(r) || r.status === 'implementing';
const findingShown = (s: Snapshot, t: Discussion) => !!t.finding && s.findings.some((f) => f.id === t.finding!.id && openFinding(f));

/** Everything waiting for a decision, in the order to go through it: what the AI changed first (it may
 *  settle the rest), then the discussions not resolved yet, then what reviews and the task check found. */
export function todoItems(s: Snapshot): TodoItem[] {
  return [
    ...s.changes.filter((c) => c.status === 'pending').map((change): TodoItem => ({ kind: 'change', id: `change:${change.id}`, change })),
    // A finding's own discussion is in To do as that finding, with its actions.
    ...s.discussions.filter((t) => t.status !== 'resolved' && !findingShown(s, t)).map((discussion): TodoItem => ({ kind: 'discussion', id: `discussion:${discussion.id}`, discussion })),
    ...s.findings
      .filter(openFinding)
      .toSorted((a, b) => a.path.localeCompare(b.path) || a.line - b.line)
      .map((finding): TodoItem => ({ kind: 'finding', id: `finding:${finding.id}`, finding })),
    ...s.requirements.filter(openRequirement).map((requirement): TodoItem => ({ kind: 'requirement', id: `requirement:${requirement.id}`, requirement })),
  ];
}

/** Items the AI can take on by itself: fixes, undoing what nobody asked for stays a choice of its own. */
export function aiActionable(items: TodoItem[]) {
  return {
    findings: items.flatMap((i) => (i.kind === 'finding' && i.finding.status === 'open' && i.finding.source !== 'intent' ? [i.finding] : [])),
    // The AI answers the comments left without asking it; the others are being talked through.
    discussions: items.flatMap((i) => (i.kind === 'discussion' && awaitsAnswer(i.discussion) ? [i.discussion] : [])),
    requirements: items.flatMap((i) => (i.kind === 'requirement' && needsWork(i.requirement) ? [i.requirement] : [])),
  };
}

/** A one-line description, for toasts. */
export function todoTitle(i: TodoItem): string {
  switch (i.kind) {
    case 'change':
      return `AI change: ${i.change.title}`;
    case 'discussion':
      return `Discussion: ${i.discussion.messages[0]?.body.split('\n')[0].slice(0, 80) ?? ''}`;
    case 'finding':
      return `Finding: ${i.finding.title}`;
    case 'requirement':
      return `Description: ${i.requirement.text.slice(0, 80)}`;
  }
}

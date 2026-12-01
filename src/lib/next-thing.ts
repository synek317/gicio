import { go, goNextPendingStep, moveFocus, nextPendingChunk, revealLine, revealDiscussion } from './actions';
import { showCode } from './intent-actions';
import { app } from './state.svelte';
import { todoTitle, type TodoItem } from './todo';

/** Shows where a To do item is: its code, the AI change, or the discussion. */
export function revealTodo(i: TodoItem) {
  app.todoFocus = i.id;
  switch (i.kind) {
    case 'change':
      return go({ kind: 'change', id: i.change.id });
    case 'discussion':
      return revealDiscussion(i.discussion);
    case 'finding':
      return revealLine(i.finding.path, i.finding.side, i.finding.line);
    case 'requirement': {
      const at = i.requirement.evidence[0];
      if (at) showCode(at);
      else if (app.view?.kind !== 'todo') go({ kind: 'todo' });
    }
  }
}

/** One key for the whole review: the next step with pending lines; when all are done, To do, then each
 *  of its items in turn; when nothing is left, finishing. */
export function nextThing() {
  if (goNextPendingStep()) return;
  if (!app.todo.length) return app.view?.kind === 'todo' && app.overall.deferred ? moveFocus(1) : nextPendingChunk();
  if (app.view?.kind !== 'todo' && !app.todoSeen.size) return nextPendingChunk();
  const next = app.todo.find((i) => !app.todoSeen.has(i.id));
  if (!next) {
    // Went through all of it once: back to the list, and the next pass starts over.
    app.todoSeen.clear();
    app.todoFocus = null;
    return go({ kind: 'todo' });
  }
  app.todoSeen.add(next.id);
  const n = app.todo.indexOf(next) + 1;
  app.toast(`To do ${n}/${app.todo.length}: ${todoTitle(next)}`);
  revealTodo(next);
}

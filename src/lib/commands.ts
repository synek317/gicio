import { focusChat, plan, selectionAnchor, startOver } from './actions';
import { activityLog } from './activity-log.svelte';
import { storedSessions } from './stored-sessions.svelte';
import { api } from './api';
import { implementRequirements, needsWork } from './intent-actions';
import { ACTIONS } from './keymap';
import { runAction } from './hotkeys';
import { leaveReview } from './nav';
import { currentFilePath } from './current-file';
import { offeredCommands, runProjectCommand } from './project-commands';
import { touchesCSharp, touchesRust } from './project-tools';
import { settings } from './app-settings.svelte';
import { syncComments } from './pull-request-comments';
import { requestKind } from './request-kind';
import { exportReview, reviewWithAi, runTool } from './review-actions';
import { app } from './state.svelte';
import type { ThemeChoice } from './themes/catalog';
import { themeCommands } from './themes/theme-commands';
import { aiCount, handToAi } from './todo-actions';

/** One entry of the command palette. `keys`: shortcut combos to show next to it. */
export interface Command {
  id: string;
  group: string;
  label: string;
  keys?: readonly string[];
  /** A theme entry: the palette shows this theme while the entry is selected. */
  theme?: ThemeChoice;
  run: () => void;
}

const err = (e: unknown) => app.fail(e);

/** Everything the app can do right now: every keyboard action, and what used to live in menus. */
export function commands(keybindings: Record<string, readonly string[]>): Command[] {
  const s = app.snap;
  if (!s) return [];
  const step = app.view?.kind === 'chunk' ? app.view.id : null;
  const lines = app.selection.length ? selectionAnchor() : null;
  const rust = touchesRust(s.files);
  const csharp = touchesCSharp(s.files);
  const unmet = s.requirements.filter(needsWork);
  const file = currentFilePath();
  const out: (Command | false)[] = [
    { id: 'finish', group: 'Review', label: 'Finish: stage, commit or amend what is accepted…', run: () => (app.showFinish = true) },
    app.aiOn && { id: 'description', group: 'Review', label: 'Description: what the change should do, and the check against it…', run: () => (app.descriptionOpen = true) },
    { id: 'reviewSettings', group: 'Review', label: 'Review settings… (base, staging, steps, AI)', run: () => (app.reviewSettingsOpen = true) },
    !s.planning && { id: 'replanSteps', group: 'Review', label: 'Re-plan steps… (marks and discussions stay with their code)', run: () => (app.replanOpen = true) },
    app.aiOn && s.plannedByAi && !s.planning && { id: 'replan', group: 'Review', label: 'Re-plan remaining steps', run: () => plan(true, s.stepCount) },
    { id: 'activityLog', group: 'Review', label: 'Activity log: what runs in the background (AI, gh/glab, git…)', run: () => activityLog.toggle() },
    { id: 'sessions', group: 'Review', label: 'Sessions: kept reviews and clones, disk usage, cleaning up…', run: () => storedSessions.show(app.snap ? { repo: app.snap.repo, url: app.snap.pullRequest?.url ?? null } : null) },
    { id: 'export', group: 'Review', label: 'Export review as markdown…', run: exportReview },
    !!s.pullRequest && { id: 'syncComments', group: 'Review', label: `Get new comments from the ${requestKind()}`, run: () => syncComments() },
    { id: 'startOver', group: 'Review', label: 'Start over…', run: startOver },
    { id: 'openRepo', group: 'Review', label: 'Open another repository…', run: leaveReview },
    !!step && { id: 'aiReviewStep', group: 'AI', label: 'AI review of this step', run: () => reviewWithAi({ kind: 'chunk', id: step! }) },
    !!file && { id: 'aiReviewFile', group: 'AI', label: `AI review of the current file (${file})`, run: () => reviewWithAi({ kind: 'file', path: file! }) },
    !!lines && { id: 'aiReviewLines', group: 'AI', label: 'AI review of the selected lines', run: () => reviewWithAi({ kind: 'lines', ...lines! }) },
    { id: 'aiReviewAll', group: 'AI', label: 'AI review of everything', run: () => reviewWithAi({ kind: 'all' }) },
    { id: 'summary', group: 'AI', label: 'Summarize the whole change', run: () => (focusChat(), api.summarize().catch(err)) },
    !!s.intent && !s.checkingIntent && { id: 'checkIntent', group: 'AI', label: 'Check the change against the description', run: () => api.checkIntent().then((n) => app.applySnapshot(n), err) },
    unmet.length > 0 && { id: 'implement', group: 'AI', label: `Implement what the description still needs (${unmet.length})`, run: () => implementRequirements(unmet) },
    aiCount(app.todo) > 0 && { id: 'handToAi', group: 'AI', label: `Let the AI handle To do (${aiCount(app.todo)})`, run: () => handToAi(app.todo) },
    { id: 'aiSettings', group: 'AI', label: app.aiOn ? 'Change AI, model and reasoning…' : 'Turn on an AI…', run: () => (app.reviewSettingsOpen = true) },
    rust && { id: 'fmt', group: 'Tools', label: 'cargo fmt', run: () => runTool('fmt') },
    rust && { id: 'clippy', group: 'Tools', label: 'cargo clippy → findings', run: () => runTool('clippy') },
    rust && { id: 'clippyFix', group: 'Tools', label: 'cargo clippy --fix', run: () => runTool('clippyFix') },
    csharp && { id: 'dotnetFormat', group: 'Tools', label: 'dotnet format', run: () => runTool('dotnetFormat') },
    csharp && { id: 'dotnetBuild', group: 'Tools', label: 'dotnet build → findings', run: () => runTool('dotnetBuild') },
    ...offeredCommands(s.files).map((c): Command => ({ id: `command:${c.name}`, group: 'Tools', label: `${c.name} → findings`, run: () => runProjectCommand(c.name) })),
    { id: 'editCommands', group: 'Tools', label: 'Your commands (tests, linters)…', run: () => ((settings.tab = 'commands'), (settings.open = true)) },
    ...themeCommands(),
    ...ACTIONS.filter((a) => a.id !== 'palette').map((a): Command => ({ id: a.id, group: 'Keyboard', label: a.label, keys: keybindings[a.id], run: () => runAction(a.id) })),
  ];
  // Without AI only the command that turns one on is left of the AI group.
  return out.filter((c): c is Command => !!c && (app.aiOn || c.group !== 'AI' || c.id === 'aiSettings'));
}

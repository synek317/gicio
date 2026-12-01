import { api } from './api';
import { toAppError } from './app-error';
import { settings } from './app-settings.svelte';
import { globMatches } from './glob';
import { app } from './state.svelte';
import type { FileDiff, ProjectCommand } from './types';

/** The commands worth offering for this change: those whose globs match a changed file. */
export function offeredCommands(files: FileDiff[]): ProjectCommand[] {
  return settings.value.commands.filter((c) => !c.touches.length || files.some((f) => c.touches.some((t) => globMatches(t, f.path))));
}

/** Commands as saved: blank ones and blank globs left out. */
export function cleanCommands(list: ProjectCommand[]): ProjectCommand[] {
  return list
    .map((c) => ({ name: c.name.trim(), run: c.run.trim(), touches: c.touches.map((t) => t.trim()).filter(Boolean) }))
    .filter((c) => c.name && c.run);
}

/** Runs a command of the reviewer's; what its output locates in changed files lands in To do. */
export async function runProjectCommand(name: string) {
  app.toast(`${name} started. Its output is in the status bar under AI ▾; findings go to To do.`, 'info', 5000);
  try {
    const r = await api.runProjectCommand(name);
    app.toast(r.message, r.passed ? 'info' : 'error', r.passed ? undefined : 15000);
  } catch (e) {
    if (/stopped/.test(toAppError(e).headline)) app.toast(`${name} stopped`);
    else app.fail(e, { retry: () => runProjectCommand(name) });
  }
}

import { api, inTauri } from './api';
import { settings } from './app-settings.svelte';
import { touchesCSharp, touchesRust } from './project-tools';
import { app } from './state.svelte';
import type { Snapshot, Tool } from './types';

/** Reviews the checks already ran for in this run of gicio. */
const checked = new Set<string>();

/** Runs the project's linters (cargo clippy, dotnet build) in the background once a review opens, so
 *  their warnings are waiting in To do. Tools that change code (fmt, --fix) stay a choice of their own. */
export function runBackgroundChecks(s: Snapshot) {
  const key = `${s.repo}|${s.baseRef}`;
  if (!inTauri || !settings.value.prefs.autoChecks || !s.files.length || checked.has(key)) return;
  checked.add(key);
  const tools: Tool[] = [...(touchesRust(s.files) ? (['clippy'] as const) : []), ...(touchesCSharp(s.files) ? (['dotnetBuild'] as const) : [])];
  for (const t of tools) api.runTool(t).then((msg) => app.toast(msg), (e) => app.toast(String(e), 'error'));
}

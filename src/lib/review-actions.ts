import { api, inTauri } from './api';
import { currentChunkId, run } from './actions';
import { retryJob } from './retry';
import { app } from './state.svelte';
import type { Finding, ReviewScope, Tool } from './types';

export async function reviewWithAi(scope: ReviewScope, focus: string | null = null) {
  try {
    const job = await api.aiReview(scope, focus);
    retryJob(job, () => reviewWithAi(scope, focus));
    app.toast('AI review started. Findings will appear next to the code and in To do.');
  } catch (e) {
    app.toast(String(e), 'error');
  }
}

/** Writes the code the AI suggested for a finding; like the reviewer's own edit, it counts as accepted. */
export async function applySuggestion(f: Finding) {
  if (await run(api.applySuggestion(f.id, currentChunkId()))) app.toast('Suggestion applied. The lines it wrote count as accepted.');
}

export async function runTool(tool: Tool) {
  try {
    const msg = await api.runTool(tool);
    app.toast(msg);
  } catch (e) {
    app.toast(String(e), 'error');
  }
}

/** Copies the review as markdown and, in the app, offers to save it as a file. */
export async function exportReview() {
  try {
    const md = await api.exportReview();
    await navigator.clipboard.writeText(md).catch(() => {});
    if (inTauri) {
      const { save } = await import('@tauri-apps/plugin-dialog');
      const path = await save({ defaultPath: 'review.md', filters: [{ name: 'Markdown', extensions: ['md'] }] });
      if (path) {
        await api.writeTextFile(path, md);
        return app.toast(`Saved to ${path} (also copied to the clipboard)`);
      }
    }
    app.toast('Review copied to the clipboard as markdown.');
  } catch (e) {
    app.toast(String(e), 'error');
  }
}

export async function resolveLater() {
  if (await run(api.resolveLater())) app.toast('The AI is working through everything you left for later.');
}

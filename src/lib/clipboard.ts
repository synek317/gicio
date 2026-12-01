import { app } from './state.svelte';

/** Copies `text` and says so; `what` names it in the toast (e.g. "Path"). */
export async function copyText(text: string, what: string) {
  try {
    await navigator.clipboard.writeText(text);
    app.toast(`${what} copied: ${text}`);
  } catch (e) {
    app.fail(e, { prefix: `Could not copy the ${what.toLowerCase()}` });
  }
}

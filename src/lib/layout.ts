import { settings } from './app-settings.svelte';
import { app } from './state.svelte';

export type Layout = 'split' | 'unified';

/** Switches the diff layout and remembers it for the next reviews. */
export function setLayout(layout: Layout) {
  app.layout = layout;
  if (settings.value.prefs.layout === layout) return;
  settings.save({ ...settings.value, prefs: { ...settings.value.prefs, layout } }).catch((e) => app.toast(String(e), 'error'));
}

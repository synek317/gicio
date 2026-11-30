<script lang="ts">
  import { settings } from '../app-settings.svelte';
  import { prettyCombo } from '../keymap';
  import { setLayout } from '../layout';
  import { app } from '../state.svelte';

  /** One button for the diff layout: it names the layout on screen and switches to the other one. */
  const split = $derived(app.layout === 'split');
  const key = $derived(settings.value.keybindings.toggleLayout?.[0]);
  const hint = $derived(key ? ` (${prettyCombo(key)})` : '');
</script>

<button
  class="ghost layout-toggle"
  onclick={() => setLayout(split ? 'unified' : 'split')}
  title={(split ? 'Side by side. Click to show the old and new lines in one column (unified)' : 'Unified: old and new lines in one column. Click to show them side by side') + hint}
  aria-label={split ? 'Layout: side by side; switch to unified' : 'Layout: unified; switch to side by side'}
>
  <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
    <rect x="1.5" y="2.5" width="13" height="11" rx="1.5" fill="none" stroke="currentColor" />
    {#if split}<line x1="8" y1="3" x2="8" y2="13" stroke="currentColor" />{:else}<line x1="4" y1="6" x2="12" y2="6" stroke="currentColor" /><line x1="4" y1="10" x2="12" y2="10" stroke="currentColor" />{/if}
  </svg>
  {split ? 'Split' : 'Unified'}
</button>

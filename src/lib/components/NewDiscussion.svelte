<script lang="ts">
  import { settings } from '../app-settings.svelte';
  import { otherSendKey } from '../platform';
  import { app } from '../state.svelte';

  /** What the + tab shows: what a new discussion will be about (`label`, e.g. "Step 2.1", and
   *  `about`, e.g. "this step"), and how to start one. */
  let { label, about }: { label: string; about: string } = $props();
  const startsOnEnter = $derived(settings.value.prefs.sendMode === 'ask');
</script>

<div class="new-discussion">
  <div class="row">
    <strong>New discussion <span class="muted">· {label}</span></strong>
    <span class="spacer"></span>
    {#if app.composer}<button class="ghost small" onclick={() => (app.composer = null)} title="Not about these lines (Esc)">✕</button>{/if}
  </div>
  <p class="muted small">Write below about {about}.{#if about !== 'these lines'}{' '}To write about particular lines, select them in the gutter and write in the box next to them.{/if}</p>
  {#if app.aiOn}
    <p class="muted small">
      <strong>Start discussion</strong> (<kbd>{startsOnEnter ? '↵' : otherSendKey}</kbd>): the AI answers now.
      <strong>Leave comment</strong> (<kbd>{startsOnEnter ? otherSendKey : '↵'}</kbd>): it waits in To do, where the AI answers all comments at once.
      The arrow on the button picks which one <kbd>↵</kbd> does. <kbd>⇧↵</kbd> starts a new line. Every discussion not resolved is in To do.
    </p>
  {/if}
</div>

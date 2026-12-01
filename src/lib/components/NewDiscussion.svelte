<script lang="ts">
  import { commentKey } from '../platform';
  import { app } from '../state.svelte';

  /** What the + tab shows: what a new conversation will be about (`label`, e.g. "Step 2.1", and
   *  `about`, e.g. "this step"), and how to start one. */
  let { label, about }: { label: string; about: string } = $props();
</script>

<div class="new-discussion">
  <div class="row">
    <strong>New {app.aiOn ? 'conversation' : 'note'} <span class="muted">· {label}</span></strong>
    <span class="spacer"></span>
    {#if app.composer}<button class="ghost small" onclick={() => (app.composer = null)} title="Not about these lines (Esc)">✕</button>{/if}
  </div>
  <p class="muted small">Write below about {about}.{#if about !== 'these lines'}{' '}To write about particular lines, select them in the gutter and write in the box next to them.{/if}</p>
  {#if app.aiOn}<p class="muted small"><kbd>↵</kbd> starts a discussion (the AI answers now), <kbd>{commentKey}</kbd> leaves a comment (it waits in To do), <kbd>⇧↵</kbd> starts a new line. Every conversation not resolved is in To do.</p>{/if}
</div>

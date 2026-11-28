<script lang="ts">
  import { acceptRestAndNext, markView } from '../actions';
  import { previewOff, previewOn } from '../preview';
  import { reviewWithAi } from '../review-actions';
  import { app } from '../state.svelte';

  /** What can be done with the step on screen as a whole: an AI review of it and, while something in
   *  it is still pending, putting the rest off or accepting it. */
  let { chunkId, pending, small = false }: { chunkId: string; pending: number; small?: boolean } = $props();
</script>

{#if app.aiOn}
  <button class="ghost" class:small onclick={() => reviewWithAi({ kind: 'chunk', id: chunkId })} title="Let the AI review this step; findings appear next to the code and in To do">AI review</button>
{/if}
{#if pending}
  <button class:small onclick={() => markView('deferred')} title="Put everything still pending in this step off for later (To do)">Later</button>
  <button class="primary" class:small onmouseenter={() => previewOn(app.orderedKeys)} onmouseleave={previewOff} onclick={acceptRestAndNext} title="Accept everything still pending in this step (Shift+A)">Accept step</button>
{/if}

<script lang="ts">
  import { acceptRestAndNext, markView } from '../actions';
  import { previewOff, previewOn } from '../preview';
  import { app } from '../state.svelte';

  /** What can be done with the step on screen as a whole, while something in it is still pending. */
  let { pending, small = false }: { pending: number; small?: boolean } = $props();
</script>

{#if pending}
  <button class:small onclick={() => markView('deferred')} title="Put everything still pending in this step off for later (To do)">Later</button>
  <button class="primary" class:small onmouseenter={() => previewOn(app.orderedKeys)} onmouseleave={previewOff} onclick={acceptRestAndNext} title="Accept everything still pending in this step (Shift+A)">Accept step</button>
{/if}

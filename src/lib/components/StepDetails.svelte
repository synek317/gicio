<script lang="ts">
  import { renderMarkdown } from '../markdown';
  import { app } from '../state.svelte';
  import type { Chunk } from '../types';
  import StepActions from './StepActions.svelte';

  /** The selected step in the step list: what it is about (folded to a few lines) and what can be done
   *  with it as a whole. A step split by files has no description worth showing: its files follow. */
  let { chunk }: { chunk: Chunk } = $props();

  let expanded = $state(false);
  const summary = $derived(chunk.origin.kind === 'fallback' ? '' : chunk.summary.trim());
  const pending = $derived(app.chunkProgress(chunk).pending);
</script>

{#if summary || pending || app.aiOn}
  <div class="step-details">
    {#if summary}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="step-summary md small" class:expanded onclick={() => (expanded = !expanded)} title={expanded ? 'Fold' : 'Show all'}>{@html renderMarkdown(summary)}</div>
    {/if}
    {#if pending || app.aiOn}<div class="row step-actions"><StepActions chunkId={chunk.id} {pending} small /></div>{/if}
  </div>
{/if}

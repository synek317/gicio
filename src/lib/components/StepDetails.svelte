<script lang="ts">
  import { renderMarkdown } from '../markdown';
  import type { Chunk } from '../types';

  /** The selected step in the step list: what it is about, folded to a few lines. A step split by
   *  files has no description worth showing: its files follow. What can be done with the whole step
   *  is in the menu of its progress circle. */
  let { chunk }: { chunk: Chunk } = $props();

  let expanded = $state(false);
  const summary = $derived(chunk.origin.kind === 'fallback' ? '' : chunk.summary.trim());
</script>

{#if summary}
  <div class="step-details">
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="step-summary md small" class:expanded onclick={() => (expanded = !expanded)} title={expanded ? 'Fold' : 'Show all'}>{@html renderMarkdown(summary)}</div>
  </div>
{/if}

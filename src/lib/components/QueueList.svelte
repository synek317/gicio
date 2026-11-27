<script lang="ts">
  import { app } from '../state.svelte';
  import { stepEntries } from '../step-labels';
  import TodoStep from './TodoStep.svelte';
  import QueueGroup from './QueueGroup.svelte';
  import QueueItem from './QueueItem.svelte';

  const entries = $derived(stepEntries(app.snap?.chunks ?? []));
</script>

{#if app.snap?.planning}
  <div class="planning"><span class="spinner"></span> AI is planning the review order…<br /><span class="muted">Steps appear as they are planned. You can already start; marks are kept.</span></div>
{/if}
<ol class="queue">
  {#each entries as e (e.kind === 'step' ? e.chunk.id : `${e.label}|${e.title}`)}
    {#if e.kind === 'step'}<QueueItem chunk={e.chunk} label={e.label} />{:else}<QueueGroup title={e.title} label={e.label} steps={e.steps} />{/if}
  {/each}
  {#if entries.length}<TodoStep label={String(entries.length + 1)} />{/if}
</ol>

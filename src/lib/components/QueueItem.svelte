<script lang="ts">
  import { go } from '../actions';
  import { app } from '../state.svelte';
  import type { Chunk } from '../types';
  import ProgressBar from './ProgressBar.svelte';
  import StepDetails from './StepDetails.svelte';
  import StepFiles from './StepFiles.svelte';
  import StepMenu from './StepMenu.svelte';

  let { chunk: c, label }: { chunk: Chunk; label: string } = $props();

  const p = $derived(app.chunkProgress(c));
  const st = $derived(app.stepState(c));
  const discussions = $derived(app.snap?.discussions.filter((t) => t.chunk === c.id && t.status === 'open').length ?? 0);
  const active = $derived(app.view?.kind === 'chunk' && app.view.id === c.id);

  let item: HTMLElement | undefined = $state();
  $effect(() => {
    if (active) item?.scrollIntoView({ block: 'nearest' });
  });
</script>

<li class="qrow" bind:this={item}>
  <StepMenu chunk={c} {st} {p} />
  <button class="qitem {st}" class:active onclick={() => go({ kind: 'chunk', id: c.id })}>
    <span class="qicon" aria-hidden="true"></span>
    <span class="qtext">
      <span class="qtitle">{label}. {c.title}</span>
      {#if st !== 'done'}
        <span class="qmeta">{p.total} lines{#if discussions} · 💬 {discussions}{/if}{#if c.notes?.length} · ? {c.notes.length}{/if}{#if c.origin.kind === 'followUp'} · follow-up{/if}</span>
        <ProgressBar {p} thin />
      {/if}
    </span>
    {#if st === 'done'}<span class="stamp">Done</span>{/if}
  </button>
  {#if active}<StepDetails chunk={c} /><StepFiles chunk={c} />{/if}
</li>

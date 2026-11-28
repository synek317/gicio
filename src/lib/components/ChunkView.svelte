<script lang="ts">
  import { nextThing } from '../next-thing';
  import { panelVisible } from '../panels.svelte';
  import { hunksProgress } from '../progress';
  import { stepLabel } from '../step-labels';
  import { app } from '../state.svelte';
  import type { Hunk } from '../types';
  import FileBlock from './FileBlock.svelte';
  import StepBar from './StepBar.svelte';
  import SelectionPopover from './SelectionPopover.svelte';
  import TodoList from './TodoList.svelte';
  import { trackVisibleFiles, updateVisibleFiles } from '../files-nav';
  import { tick } from 'svelte';

  const v = $derived(app.view);
  const chunk = $derived(v?.kind === 'chunk' ? app.chunk(v.id) : undefined);
  const hunks = $derived(app.viewHunks);
  const prog = $derived(hunksProgress(hunks, app.marks));

  /** Consecutive hunks of one file form one block. */
  const groups = $derived.by(() => {
    const out: { path: string; hunks: Hunk[] }[] = [];
    for (const h of hunks) {
      const last = out[out.length - 1];
      if (last?.path === h.path) last.hunks.push(h);
      else out.push({ path: h.path, hunks: [h] });
    }
    return out;
  });

  let headH = $state(0);

  $effect(() => trackVisibleFiles());
  // Blocks appear, collapse or grow: recompute after the DOM settles.
  $effect(() => {
    void app.viewHunks;
    void app.collapsed;
    void app.expand;
    tick().then(updateVisibleFiles);
  });

  /** The step itself is described in the step list; over the diff there is only a thin bar, when that
   *  list is hidden, or for a single file. To do has just its title. */
  const head = $derived<'todo' | 'step' | 'file' | null>(
    v?.kind === 'todo' ? 'todo' : v?.kind === 'file' ? 'file' : chunk && !panelVisible('left') ? 'step' : null,
  );
  const title = $derived(chunk ? `${stepLabel(app.snap?.chunks ?? [], chunk.id) ?? ''}. ${chunk.group ? `${chunk.group} › ` : ''}${chunk.title}` : v?.kind === 'file' ? v.path : '');
</script>

<div class="chunk-view" style="--head-h:{head ? headH : 0}px">
  {#if head === 'todo'}
    <header class="chunk-head" bind:offsetHeight={headH}><h1>To do</h1></header>
  {:else if head}
    <header class="chunk-head step-head" bind:offsetHeight={headH}><StepBar {title} {prog} chunkId={head === 'step' ? chunk?.id : undefined} /></header>
  {/if}

  {#if v?.kind === 'todo'}<TodoList />{/if}

  {#if prog.total > 0 && prog.pending === 0 && v?.kind !== 'todo'}
    <div class="done-banner">
      Nothing pending here.
      <button class="primary" onclick={nextThing}>Next (Space)</button>
    </div>
  {/if}

  {#each groups as g, i (g.path + i)}
    <FileBlock path={g.path} hunks={g.hunks} />
  {:else}
    {#if v?.kind === 'todo'}
      {#if !app.todo.length}<p class="empty muted">{app.finished ? 'Nothing left to do. 🎉' : 'Nothing here yet.'}</p>{/if}
    {:else}
      <p class="empty muted">Nothing to show here.</p>
    {/if}
  {/each}
</div>

<SelectionPopover />

<script lang="ts">
  import { tick } from 'svelte';
  import { panelVisible } from '../panels.svelte';
  import { app } from '../state.svelte';
  import { stepLabel } from '../step-labels';
  import NewThread from './NewThread.svelte';
  import ThreadCard from './ThreadCard.svelte';
  import WholeChange from './WholeChange.svelte';
  import type { Thread } from '../types';

  /** Every conversation in one list, read like a chat: folded headers on top (the whole change,
   *  elsewhere, resolved), and at the bottom the conversations about what is on screen (oldest first),
   *  or the whole-change one when that is unfolded, with the box to write in under them. */
  const rank = { open: 0, deferred: 1, resolved: 2 };
  const byAge = (a: Thread, b: Thread) => Number(a.id.slice(1)) - Number(b.id.slice(1));
  const byStatus = (a: Thread, b: Thread) => rank[a.status] - rank[b.status] || Number(b.id.slice(1)) - Number(a.id.slice(1));
  let showOther = $state(false);
  let showResolved = $state(false);

  /** Conversations about the whole change: not tied to a step or to lines. */
  const isWhole = (t: Thread) => !t.chunk && !t.anchor;

  /** What "here" covers: the step on screen, To do, the file or an AI change. */
  const hereLabel = $derived.by(() => {
    const v = app.view;
    if (v?.kind === 'chunk') return `Step ${stepLabel(app.snap?.chunks ?? [], v.id) ?? ''}`;
    if (v?.kind === 'todo') return 'To do';
    if (v?.kind === 'file') return 'This file';
    if (v?.kind === 'change') return 'This change';
    return 'Here';
  });

  /** In To do the list itself has the conversations left for later, so only the one opened from it is here. */
  const sections = $derived.by(() => {
    const v = app.view;
    const paths = new Set(app.viewHunks.map((h) => h.path));
    const here = (t: Thread) =>
      v?.kind === 'chunk'
        ? t.chunk === v.id || (!t.chunk && !!t.anchor && paths.has(t.anchor.path))
        : v?.kind === 'todo'
          ? t.id === app.activeThread
          : v?.kind === 'change'
            ? app.snap?.changes.find((c) => c.id === v.id)?.thread === t.id
            : !!t.anchor && paths.has(t.anchor.path);
    // The one just resolved stays where it was until another one is picked.
    const live = (t: Thread) => t.status !== 'resolved' || t.id === app.activeThread;
    const all = app.snap?.threads ?? [];
    const parts = all.filter((t) => !isWhole(t));
    return {
      whole: all.filter((t) => isWhole(t) && live(t)).sort(byStatus),
      here: parts.filter((t) => here(t) && live(t)).sort(byAge),
      other: parts.filter((t) => !here(t) && t.status !== 'resolved').sort(byStatus),
      resolved: all.filter((t) => !live(t)).sort(byStatus),
    };
  });

  const wholeOpen = $derived(app.convScope === 'whole');
  const wholeCount = $derived((app.snap?.chat.length ?? 0) + sections.whole.length);

  // The newest conversation sits right above the box: keep it in view when one is added or the step changes.
  let body: HTMLElement | undefined = $state();
  $effect(() => {
    void sections.here.length;
    void app.view;
    void wholeOpen;
    void panelVisible('right');
    void app.snap?.chat.length;
    tick().then(() => body?.scrollTo({ top: body.scrollHeight }));
  });
</script>

<div class="conversations">
<div class="threads-body" bind:this={body}>
  <button class="conv-tile" class:open={wholeOpen} onclick={() => (app.convScope = wholeOpen ? 'here' : 'whole')} title="Show the summary and the conversation about the change as a whole at the bottom, instead of this step's (t)">
    {wholeOpen ? '▾' : '▸'} Whole change <span class="muted">{app.aiOn ? 'summary and conversation' : 'notes'}{wholeCount ? ` · ${wholeCount}` : ''}</span>{#if app.snap?.chatBusy} <span class="spinner"></span>{/if}
  </button>

  {#if sections.other.length}
    <button class="conv-tile" class:open={showOther} onclick={() => (showOther = !showOther)}>
      {showOther ? '▾' : '▸'} {app.view?.kind === 'chunk' ? 'Other steps' : 'Elsewhere'} <span class="muted">({sections.other.length})</span>
    </button>
    {#if showOther}
      {#each sections.other as t (t.id)}<ThreadCard thread={t} />{/each}
    {/if}
  {/if}
  {#if sections.resolved.length}
    <button class="conv-tile" class:open={showResolved} onclick={() => (showResolved = !showResolved)}>
      {showResolved ? '▾' : '▸'} Resolved <span class="muted">({sections.resolved.length})</span>
    </button>
    {#if showResolved}
      {#each sections.resolved as t (t.id)}<ThreadCard thread={t} />{/each}
    {/if}
  {/if}

  {#if wholeOpen}
    <WholeChange />
    {#each sections.whole as t (t.id)}<ThreadCard thread={t} />{/each}
  {:else}
  <h4 class="qhead conv-here">{hereLabel}</h4>
  {#each sections.here as t (t.id)}
    <ThreadCard thread={t} />
  {:else}
    {#if app.view?.kind === 'todo'}
      <p class="muted hint">Unresolved conversations are in the To do list; Open shows one here.</p>
    {:else}
      <p class="muted hint">No {app.aiOn ? 'conversations' : 'notes'} here yet. Write below about this step, or select lines in the gutter first to write about them.</p>
    {/if}
  {/each}
  {/if}

</div>
<NewThread whole={wholeOpen} />
</div>

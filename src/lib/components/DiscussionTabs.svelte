<script lang="ts">
  import { discussionTarget, showNewDiscussion, showWholeChange } from '../discussion-target';
  import { app } from '../state.svelte';
  import TabTip from './TabTip.svelte';
  import ThreadTab from './ThreadTab.svelte';

  /** The strip of small tabs along the conversations panel: the whole change (Δ), the open
   *  conversations, + for a new one, and at the bottom the closed (resolved) ones, folded away. */
  const target = $derived(discussionTarget());
  const threads = $derived(app.snap?.threads ?? []);
  const open = $derived(threads.filter((t) => t.status !== 'resolved'));
  const closed = $derived(threads.filter((t) => t.status === 'resolved'));
  const activeId = $derived(target.kind === 'thread' ? target.thread.id : null);
  let showClosed = $state(false);
  const closedShown = $derived(showClosed || (target.kind === 'thread' && target.thread.status === 'resolved'));
  let tip = $state<{ rect: DOMRect; text: string } | null>(null);
  const tipOn = (text: string) => (e: MouseEvent) => (tip = { rect: (e.currentTarget as HTMLElement).getBoundingClientRect(), text });
  const wholeCount = $derived(app.snap?.chat.length ?? 0);
</script>

<nav class="dtabs" aria-label="Conversations">
  <button class="dtab whole" class:on={target.kind === 'whole'} onclick={showWholeChange} onmouseenter={tipOn(`Whole change: ${app.aiOn ? 'the summary and the conversation about the change as a whole' : 'notes about the change as a whole'}${wholeCount ? ` · ${wholeCount} message${wholeCount === 1 ? '' : 's'}` : ''} (t)`)} onmouseleave={() => (tip = null)} aria-label="Whole change">
    {#if app.snap?.chatBusy}<span class="spinner"></span>{:else}Δ{/if}
  </button>
  <span class="dtabs-label">Open</span>
  {#each open as t (t.id)}<ThreadTab thread={t} active={t.id === activeId} />{/each}
  <button class="dtab plus" class:on={target.kind === 'new'} onclick={showNewDiscussion} onmouseenter={tipOn('New conversation about the step on screen; select lines first to write about them (c)')} onmouseleave={() => (tip = null)} aria-label="New conversation">+</button>
  {#if closed.length}
    <button class="dtabs-label closed" onclick={() => (showClosed = !closedShown)} title={closedShown ? 'Hide the resolved conversations' : 'Show the resolved conversations'}>
      Closed<br /><span class="closed-count">{closedShown ? '▾' : '▸'} {closed.length}</span>
    </button>
    {#if closedShown}
      {#each closed as t (t.id)}<ThreadTab thread={t} active={t.id === activeId} />{/each}
    {/if}
  {/if}
</nav>
{#if tip}<TabTip rect={tip.rect}>{tip.text}</TabTip>{/if}

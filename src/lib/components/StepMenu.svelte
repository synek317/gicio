<script lang="ts">
  import { markKeys, nextPendingChunk } from '../actions';
  import { settings } from '../app-settings.svelte';
  import { changedKeys } from '../keys';
  import { previewOff, previewOn } from '../preview';
  import { progressIcons, progressTooltip } from '../progress-icon';
  import type { Progress, ProgressState } from '../progress';
  import { app } from '../state.svelte';
  import type { Chunk } from '../types';

  /** The progress circle of a step in the step list; a click opens a small menu with what can be done
   *  with the whole step: accept or put off what is still pending, or take its acceptance back. */
  let { chunk, st, p, inline = false }: { chunk: Chunk; st: ProgressState; p: Progress; inline?: boolean } = $props();

  let open = $state(false);
  const keys = $derived(app.chunkHunks(chunk).flatMap(changedKeys));
  const pending = $derived(keys.filter((k) => !app.marks.has(k)));
  const accepted = $derived(keys.filter((k) => app.marks.get(k) === 'accepted'));
  const deferred = $derived(keys.filter((k) => app.marks.get(k) === 'deferred'));
  const active = $derived(app.view?.kind === 'chunk' && app.view.id === chunk.id);

  function act(f: () => unknown) {
    open = false;
    previewOff();
    f();
  }

  async function accept() {
    await markKeys(pending, 'accepted', false);
    if (active && settings.value.prefs.autoAdvance) nextPendingChunk();
  }
</script>

<span class="menu-anchor step-menu" class:inline>
  <button class="ghost qicon step-circle {st}" onclick={(e) => { e.stopPropagation(); open = !open; }} title="{progressTooltip(st, p)}. Click for what can be done with the whole step." aria-haspopup="menu" aria-expanded={open}>{progressIcons[st]}</button>
  {#if open}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="menu-bg" onclick={() => (open = false)}></div>
    <div class="menu dropdown step-dropdown" role="menu">
      <button disabled={!pending.length} onmouseenter={() => active && previewOn(pending)} onmouseleave={previewOff} onclick={() => act(accept)}>✓ Accept step <span class="muted">{pending.length ? `${pending.length} pending lines` : 'nothing pending'}</span></button>
      <button disabled={!pending.length} onclick={() => act(() => markKeys(pending, 'deferred', false))}>Later <span class="muted">put the pending lines in To do</span></button>
      {#if deferred.length}<button onclick={() => act(() => markKeys(deferred, null, false))}>Back to pending <span class="muted">{deferred.length} lines from To do</span></button>{/if}
      {#if accepted.length}<button onclick={() => act(() => markKeys(accepted, null, false))}>↺ Unaccept step <span class="muted">{accepted.length} accepted lines</span></button>{/if}
    </div>
  {/if}
</span>

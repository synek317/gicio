<script lang="ts">
  import { untrack } from 'svelte';
  import { api } from '../api';
  import { followNewest, relatedChanges } from '../change-siblings';
  import { go } from '../nav';
  import { app } from '../state.svelte';
  import type { FileDiff } from '../types';
  import ChangeActions from './ChangeActions.svelte';
  import ChangeFile from './ChangeFile.svelte';

  /** What one AI job changed, by itself (not the whole change under review), to keep or undo. When the
   *  AI changes more code in the same discussion, the view moves on to that, if it showed the newest. */
  let { id }: { id: string } = $props();

  const change = $derived(app.snap?.changes.find((c) => c.id === id));
  const related = $derived(relatedChanges(app.snap, change));
  const discussion = $derived(change?.discussion ? app.snap?.discussions.find((d) => d.id === change.discussion) : undefined);
  const editable = $derived(change?.status !== 'rejected');

  let files = $state<FileDiff[] | null>(null);
  let error = $state('');
  $effect(() => {
    const target = id;
    files = null;
    error = '';
    api.changeDiff(target).then(
      (f) => target === id && (files = f),
      (e) => target === id && (error = String(e)),
    );
  });

  // Follow the discussion: a new change of it replaces the newest one on screen, unless an edit is open.
  let newestBefore = untrack(() => related.at(-1)?.id);
  $effect(() => {
    const now = related;
    const next = followNewest(id, newestBefore, now);
    newestBefore = now.at(-1)?.id;
    if (next !== id && !untrack(() => app.editing)) {
      untrack(() => go({ kind: 'change', id: next }, false));
      app.toast('The AI changed more code in this discussion; showing that now.');
    }
  });
</script>

<div class="chunk-view">
  <header class="chunk-head">
    <h1><span class="muted feature">AI change ›</span> {change?.title ?? id}</h1>
    <p class="summary muted">By {change?.by}. Only what this job changed, not the whole change under review. <strong>Accept</strong> keeps it and counts the lines it wrote as reviewed; <strong>Reject</strong> puts the files back as they were before it.{#if editable} <strong>✎ Edit</strong> over a hunk changes the code in place.{/if}</p>
    {#if related.length > 1}
      <div class="row change-tabs" role="tablist" aria-label="Changes in this discussion">
        <span class="muted small">In this discussion:</span>
        {#each related as c, i (c.id)}
          <button class="small" class:primary-soft={c.id === id} role="tab" aria-selected={c.id === id} onclick={() => c.id !== id && go({ kind: 'change', id: c.id }, false)} title={c.title}>
            {i + 1}{#if c.status !== 'pending'} <span class="muted">· {c.status}</span>{/if}
          </button>
        {/each}
      </div>
    {/if}
    {#if discussion?.busy}<p class="muted small change-busy"><span class="spinner"></span> The AI is still working in this discussion; what it changes shows up here.</p>{/if}
    {#if change}<div class="head-actions"><span class="muted">{change.files.length} file(s)</span><span class="spacer"></span><ChangeActions {change} /></div>{/if}
  </header>
  {#if error}<p class="error">{error}</p>{/if}
  {#if files}
    {#each files as f (f.path)}<ChangeFile file={f} change={id} {editable} />{/each}
  {:else if !error}
    <p class="empty muted"><span class="spinner"></span></p>
  {/if}
</div>

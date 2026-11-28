<script lang="ts">
  import { go } from '../actions';
  import { renderMarkdown } from '../markdown';
  import { app } from '../state.svelte';

  /** What the AI reviewer concluded the last time it reviewed (part of) the change. */
  let { linkToTodo = false }: { linkToTodo?: boolean } = $props();
  const c = $derived(app.snap?.aiConclusions);
  const open = $derived(app.snap?.findings.filter((f) => f.source === 'ai' && f.status === 'open').length ?? 0);

  function openTodo() {
    app.todoFilter = 'finding';
    go({ kind: 'todo' });
  }
</script>

{#if c}
  <div class="card ai-conclusions">
    <div class="row">
      <strong>🔎 {c.title}</strong>
      <span class="spacer"></span>
      <span class="muted small">{c.findings} finding{c.findings === 1 ? '' : 's'}</span>
    </div>
    <div class="md small">{@html renderMarkdown(c.text)}</div>
    {#if linkToTodo && open}<button class="link small" onclick={openTodo}>{open} open finding{open === 1 ? '' : 's'} in To do</button>{/if}
  </div>
{/if}

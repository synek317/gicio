<script lang="ts">
  import { revealThread, run } from '../actions';
  import { api } from '../api';
  import { app } from '../state.svelte';
  import type { Thread } from '../types';

  /** A conversation not resolved yet (open, or left for later): what it is about, and the way to it. */
  let { thread: t }: { thread: Thread } = $props();
  const a = $derived(t.anchor);
  /** What the reviewer asked; the answers are in the conversation. */
  const question = $derived((t.messages.find((m) => m.author.kind === 'human') ?? t.messages[0])?.body ?? '');
</script>

<div class="todo-thread">
  <div class="row">
    <span class="sev">💬</span>
    <button class="link small" onclick={() => revealThread(t)} title="Open the conversation">
      {#if a}{a.path}:{a.side === 'old' ? '−' : '+'}{a.start}{a.end > a.start ? `–${a.end}` : ''}{:else if t.chunk}{app.chunk(t.chunk)?.title ?? 'step'}{:else}Whole change{/if}
    </button>
    {#if t.status === 'deferred'}<span class="badge st-deferred" title="Left for later">later</span>{/if}
    {#if a?.outdated}<span class="badge outdated">outdated</span>{/if}
    {#if t.busy}<span class="spinner"></span>{/if}
  </div>
  <p class="small todo-text">{question.slice(0, 220)}{#if question.length > 220}…{/if}</p>
  <div class="row">
    <button class="small" onclick={() => revealThread(t)}>Open</button>
    <button class="small resolve" onclick={() => run(api.setThreadStatus(t.id, 'resolved'))} title="Mark as done">✓ Resolve</button>
  </div>
</div>

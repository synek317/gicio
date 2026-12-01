<script lang="ts">
  import { revealThread, run } from '../actions';
  import { api } from '../api';
  import { awaitsAnswer } from '../awaits-answer';
  import { app } from '../state.svelte';
  import { threadWhere } from '../thread-where';
  import type { Thread } from '../types';
  import ThreadBadge from './ThreadBadge.svelte';

  /** A conversation not resolved yet: what it is about, and the way to it. */
  let { thread: t }: { thread: Thread } = $props();
  const a = $derived(t.anchor);
  /** What the reviewer asked; the answers are in the conversation. */
  const question = $derived((t.messages.find((m) => m.author.kind === 'human') ?? t.messages[0])?.body ?? '');
</script>

<div class="todo-thread">
  <div class="row">
    <ThreadBadge thread={t} size="sm" />
    <button class="link small" onclick={() => revealThread(t)} title="Open the conversation">{a ? threadWhere(t, app.snap?.chunks ?? []) : t.chunk ? (app.chunk(t.chunk)?.title ?? 'step') : 'Whole change'}</button>
    {#if app.aiOn && awaitsAnswer(t)}<span class="badge" title="A comment the AI has not answered yet; Let the AI handle them answers all such comments at once">comment</span>{/if}
    {#if a?.outdated}<span class="badge outdated">outdated</span>{/if}
    {#if t.busy}<span class="spinner"></span>{/if}
  </div>
  <p class="small todo-text">{question.slice(0, 220)}{#if question.length > 220}…{/if}</p>
  <div class="row">
    <button class="small" onclick={() => revealThread(t)}>Open</button>
    <button class="small resolve" onclick={() => run(api.setThreadStatus(t.id, 'resolved'))} title="Mark as done">✓ Resolve</button>
  </div>
</div>

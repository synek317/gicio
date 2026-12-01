<script lang="ts">
  import { revealDiscussion } from '../actions';
  import { deleteDiscussion, resolveDiscussion } from '../discussion-actions';
  import { awaitsAnswer } from '../awaits-answer';
  import { app } from '../state.svelte';
  import { discussionWhere } from '../discussion-where';
  import type { Discussion } from '../types';
  import DiscussionBadge from './DiscussionBadge.svelte';

  /** A discussion not resolved yet: what it is about, and the way to it. */
  let { discussion: t }: { discussion: Discussion } = $props();
  const a = $derived(t.anchor);
  /** What the reviewer asked; the answers are in the discussion. */
  const question = $derived((t.messages.find((m) => m.author.kind === 'human') ?? t.messages[0])?.body ?? '');
</script>

<div class="todo-discussion">
  <div class="row">
    <DiscussionBadge discussion={t} size="sm" />
    <button class="link small" onclick={() => revealDiscussion(t)} title="Open the discussion">{a ? discussionWhere(t, app.snap?.chunks ?? []) : t.chunk ? (app.chunk(t.chunk)?.title ?? 'step') : 'Whole change'}</button>
    {#if app.aiOn && awaitsAnswer(t)}<span class="badge" title="A comment the AI has not answered yet; Let the AI handle them answers all such comments at once">comment</span>{/if}
    {#if a?.outdated}<span class="badge outdated">outdated</span>{/if}
    {#if t.busy}<span class="spinner"></span>{/if}
  </div>
  <p class="small todo-text">{question.slice(0, 220)}{#if question.length > 220}…{/if}</p>
  <div class="row">
    <button class="small" onclick={() => revealDiscussion(t)}>Open</button>
    <button class="small resolve" onclick={() => resolveDiscussion(t)} title="Mark as done">✓ Resolve</button>
    <button class="small ghost danger-text" disabled={t.busy} onclick={() => deleteDiscussion(t)} title="Delete it with all its messages, e.g. an old comment that leads nowhere">Delete</button>
  </div>
</div>

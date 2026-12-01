<script lang="ts">
  import { revealDiscussion } from '../actions';
  import { deleteDiscussion, reopenDiscussion, resolveDiscussion } from '../discussion-actions';
  import { postToRequest } from '../pull-request-comments';
  import { requestKind } from '../request-kind';
  import { app } from '../state.svelte';
  import { discussionStep, discussionWhere } from '../discussion-where';
  import type { Discussion } from '../types';
  import Messages from './Messages.svelte';
  import DiscussionBadge from './DiscussionBadge.svelte';

  /** The discussion picked in the strip, in full; the box under the panel replies to it. Its header,
   *  with what to do with it, stays at the top while the messages scroll. A resolved one ends with a
   *  line that says so. */
  let { discussion: t }: { discussion: Discussion } = $props();
  let expanded = $state(false);
  const a = $derived(t.anchor);
  const chunks = $derived(app.snap?.chunks ?? []);
  const job = $derived(app.jobForDiscussion(t.id));
</script>

<div class="discussion {t.status}">
  <header class="disc-head">
    <DiscussionBadge discussion={t} size="lg" />
    <button class="link anchor" class:gone={a?.outdated} onclick={() => revealDiscussion(t)} title={a?.outdated ? 'This code has changed or been removed' : 'Show in the diff'}>{discussionWhere(t, chunks)}</button>
    {#if a?.outdated}<span class="badge outdated" title="The code this discussion was about has changed or been removed">outdated</span>{/if}
    <span class="spacer"></span>
    {#if t.status !== 'resolved'}
      <button class="small resolve" onclick={() => resolveDiscussion(t)} title="Mark as done">✓ Resolve</button>
    {:else}
      <button class="small ghost" onclick={() => reopenDiscussion(t)} title="Open it again: it goes back to To do">Reopen</button>
    {/if}
    <button class="small ghost danger-text" disabled={t.busy} onclick={() => deleteDiscussion(t)} title={t.busy ? 'The AI is working on it' : 'Delete this discussion with all its messages, e.g. an old comment that leads nowhere'}>Delete</button>
  </header>
  {#if discussionStep(t, chunks)}<span class="muted small">{discussionStep(t, chunks)}</span>{/if}
  {#if a?.excerpt}
    <button class="excerpt" class:expanded onclick={() => (expanded = !expanded)}><pre>{a.excerpt}</pre></button>
  {/if}
  <Messages messages={t.messages} busy={t.busy} {job} post={app.snap?.pullRequest ? (i) => postToRequest(t.id, i) : undefined} requestKind={requestKind()} busyText="{app.snap?.backend.engine.kind} is working{t.allowEdits ? ' (may edit code)' : ''}…" />
  {#if t.status === 'resolved'}
    <div class="resolved-end">
      <span>✓ Resolved</span>
      <span class="muted">· a reply below reopens it</span>
      <span class="spacer"></span>
      <button class="ghost small" onclick={() => reopenDiscussion(t)}>Reopen</button>
    </div>
  {/if}
</div>

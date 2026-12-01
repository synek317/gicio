<script lang="ts">
  import { revealThread, run } from '../actions';
  import { api } from '../api';
  import { postToRequest, requestKind } from '../pull-request-comments';
  import { app } from '../state.svelte';
  import { threadStep, threadWhere } from '../thread-where';
  import type { Thread } from '../types';
  import Messages from './Messages.svelte';
  import ThreadBadge from './ThreadBadge.svelte';

  /** The conversation picked in the strip, in full; the box under the panel replies to it. A resolved
   *  one ends with a line that says so. */
  let { thread: t }: { thread: Thread } = $props();
  let expanded = $state(false);
  const a = $derived(t.anchor);
  const chunks = $derived(app.snap?.chunks ?? []);
  const job = $derived(app.jobForThread(t.id));
  const setStatus = (status: Thread['status']) => run(api.setThreadStatus(t.id, status));
</script>

<div class="discussion {t.status}">
  <header class="disc-head">
    <ThreadBadge thread={t} size="lg" />
    <button class="link anchor" class:gone={a?.outdated} onclick={() => revealThread(t)} title={a?.outdated ? 'This code has changed or been removed' : 'Show in the diff'}>{threadWhere(t, chunks)}</button>
    {#if a?.outdated}<span class="badge outdated" title="The code this conversation was about has changed or been removed">outdated</span>{/if}
    <span class="spacer"></span>
    {#if t.status !== 'resolved'}<button class="small resolve" onclick={() => setStatus('resolved')} title="Mark as done">✓ Resolve</button>{/if}
  </header>
  {#if threadStep(t, chunks)}<span class="muted small">{threadStep(t, chunks)}</span>{/if}
  {#if a?.excerpt}
    <button class="excerpt" class:expanded onclick={() => (expanded = !expanded)}><pre>{a.excerpt}</pre></button>
  {/if}
  <Messages messages={t.messages} busy={t.busy} {job} post={app.snap?.pullRequest ? (i) => postToRequest(t.id, i) : undefined} requestKind={requestKind()} busyText="{app.snap?.backend.engine.kind} is working{t.allowEdits ? ' (may edit code)' : ''}…" />
  {#if t.status === 'resolved'}
    <div class="resolved-end">
      <span>✓ Resolved</span>
      <span class="muted">· a reply below reopens it</span>
      <span class="spacer"></span>
      <button class="ghost small" onclick={() => setStatus('open')}>Reopen</button>
    </div>
  {/if}
</div>

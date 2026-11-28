<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { api } from '../api';
  import { renderMarkdown } from '../markdown';
  import type { JobInfo, Message } from '../types';
  import { go } from '../nav';
  import { app } from '../state.svelte';
  import ChangeActions from './ChangeActions.svelte';
  import JobLog from './JobLog.svelte';

  /** One conversation: its messages and, while the AI works on it, what it is doing. With `post`
   *  (a review of a pull or merge request, `requestKind` being PR or MR) your messages and the AI's
   *  answers can be posted there. */
  let { messages, busy = false, busyText, job, post, requestKind = 'PR' }: { messages: Message[]; busy?: boolean; busyText: string; job?: JobInfo; post?: (index: number) => Promise<unknown>; requestKind?: string } = $props();
  let posting = $state<number | null>(null);

  function who(m: Message) {
    if (m.author.kind === 'remote') return `@${m.author.login}`;
    return m.author.kind === 'human' ? 'You' : m.author.kind === 'ai' ? m.author.backend : 'gicio';
  }

  const postable = (m: Message) => m.remote == null && m.kind === 'text' && (m.author.kind === 'human' || m.author.kind === 'ai');

  async function postAt(e: MouseEvent, index: number) {
    e.stopPropagation();
    posting = index;
    try {
      await post?.(index);
    } finally {
      posting = null;
    }
  }

  function links(e: MouseEvent) {
    const a = (e.target as HTMLElement).closest('a');
    if (!a || a.classList.contains('path-link')) return;
    e.preventDefault();
    if (/^https?:/.test(a.href)) openUrl(a.href);
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="messages" onclick={links}>
  {#each messages as m, i}
    <div class="msg {m.author.kind} {m.kind}">
      <div class="who row">
        <span>{who(m)}</span>
        {#if post && m.remote != null && m.author.kind !== 'remote'}<span class="muted" title="This message is on the {requestKind}">· on the {requestKind}</span>{/if}
        {#if post && postable(m)}
          <span class="spacer"></span>
          <button class="ghost small post-remote" disabled={posting !== null} onclick={(e) => postAt(e, i)} title="Post this message to the {requestKind} as your comment">{posting === i ? 'Posting…' : `Post to ${requestKind}`}</button>
        {/if}
      </div>
      <div class="md">{@html renderMarkdown(m.body)}</div>
      {#if m.change && app.snap?.changes.find((c) => c.id === m.change)}
        {@const change = app.snap.changes.find((c) => c.id === m.change)!}
        <div class="row change-links">
          <button class="small" onclick={(e) => (e.stopPropagation(), go({ kind: 'change', id: change.id }))} title="Show only what the AI changed here">Show changes</button>
          <span class="spacer"></span>
          <ChangeActions {change} small />
        </div>
      {/if}
    </div>
  {/each}
  {#if busy}
    <div class="msg ai busy">
      <div class="row">
        <span class="spinner"></span>
        {job?.status === 'queued' ? 'Waiting for earlier AI work…' : busyText}
        <span class="spacer"></span>
        {#if job}<button class="small danger" onclick={(e) => { e.stopPropagation(); api.cancelJob(job.id); }}>Stop</button>{/if}
      </div>
      {#if job?.status === 'running'}<JobLog {job} compact />{/if}
    </div>
  {/if}
</div>

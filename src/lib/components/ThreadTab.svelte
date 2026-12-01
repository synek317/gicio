<script lang="ts">
  import { revealThread } from '../actions';
  import { app } from '../state.svelte';
  import { threadStep, threadWhere } from '../thread-where';
  import type { Thread } from '../types';
  import TabTip from './TabTip.svelte';
  import ThreadBadge from './ThreadBadge.svelte';

  /** One conversation in the strip: its number; on hover what it is about. A click shows it, with its code. */
  let { thread: t, active }: { thread: Thread; active: boolean } = $props();
  let rect = $state<DOMRect | null>(null);
  const chunks = $derived(app.snap?.chunks ?? []);
  const first = $derived(t.messages[0]?.body ?? '');
  const status = { open: 'open', resolved: 'resolved' };
</script>

<button
  class="dtab"
  class:on={active}
  onclick={() => revealThread(t)}
  onmouseenter={(e) => (rect = (e.currentTarget as HTMLElement).getBoundingClientRect())}
  onmouseleave={() => (rect = null)}
  aria-label="Conversation #{app.threadNo.get(t.id)}: {threadWhere(t, chunks)}"
>
  <ThreadBadge thread={t} size="sm" />
</button>
{#if rect}
  <TabTip {rect}>
    <div class="row"><ThreadBadge thread={t} size="sm" /><span class="anchor" class:gone={t.anchor?.outdated}>{threadWhere(t, chunks)}</span></div>
    {#if threadStep(t, chunks)}<span class="muted">{threadStep(t, chunks)}</span>{/if}
    <span class="muted">{status[t.status]}{t.anchor?.outdated ? ', code changed' : ''} · {t.messages.length} message{t.messages.length === 1 ? '' : 's'}{t.busy ? ' · the AI is working' : ''}</span>
    {#if first}<span class="tip-text">{first.slice(0, 160)}{first.length > 160 ? '…' : ''}</span>{/if}
  </TabTip>
{/if}

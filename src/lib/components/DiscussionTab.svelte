<script lang="ts">
  import { revealDiscussion } from '../actions';
  import { app } from '../state.svelte';
  import { discussionStep, discussionWhere } from '../discussion-where';
  import type { Discussion } from '../types';
  import TabTip from './TabTip.svelte';
  import DiscussionBadge from './DiscussionBadge.svelte';

  /** One discussion in the strip: its number; on hover what it is about. A click shows it, with its code. */
  let { discussion: t, active }: { discussion: Discussion; active: boolean } = $props();
  let rect = $state<DOMRect | null>(null);
  const chunks = $derived(app.snap?.chunks ?? []);
  const first = $derived(t.messages[0]?.body ?? '');
  const status = { open: 'open', resolved: 'resolved' };
</script>

<button
  class="dtab"
  class:on={active}
  onclick={() => revealDiscussion(t)}
  onmouseenter={(e) => (rect = (e.currentTarget as HTMLElement).getBoundingClientRect())}
  onmouseleave={() => (rect = null)}
  aria-label="Discussion #{app.discussionNo.get(t.id)}: {discussionWhere(t, chunks)}"
>
  <DiscussionBadge discussion={t} size="sm" />
</button>
{#if rect}
  <TabTip {rect}>
    <div class="row"><DiscussionBadge discussion={t} size="sm" /><span class="anchor" class:gone={t.anchor?.outdated}>{discussionWhere(t, chunks)}</span></div>
    {#if discussionStep(t, chunks)}<span class="muted">{discussionStep(t, chunks)}</span>{/if}
    <span class="muted">{status[t.status]}{t.anchor?.outdated ? ', code changed' : ''} · {t.messages.length} message{t.messages.length === 1 ? '' : 's'}{t.busy ? ' · the AI is working' : ''}</span>
    {#if first}<span class="tip-text">{first.slice(0, 160)}{first.length > 160 ? '…' : ''}</span>{/if}
  </TabTip>
{/if}

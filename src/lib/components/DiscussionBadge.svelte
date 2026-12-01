<script lang="ts">
  import { app } from '../state.svelte';
  import type { Discussion } from '../types';

  /** A discussion's number, #N, colored by where it stands: open, resolved (green ✓, dashed), the AI working on it (AI color), its code changed or gone (dashed, muted). */
  let { discussion: t, size = 'md', selected = false }: { discussion: Discussion; size?: 'xs' | 'sm' | 'md' | 'lg'; selected?: boolean } = $props();
  const n = $derived(app.discussionNo.get(t.id) ?? '?');
</script>

<span class="tbadge {size} st-{t.status}" class:busy={t.busy} class:gone={t.anchor?.outdated} class:sel={selected}>{#if t.status === 'resolved'}<span class="ck">✓</span>{/if}<span class="hash">#</span>{n}</span>

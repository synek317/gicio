<script lang="ts">
  import { inTauri } from '../api';
  import { describeUnsaved, deletable, finished, formatAge, formatBytes, formatDate, hasUnsaved } from '../stored-format';
  import type { RequestState, StoredItem } from '../stored-sessions.svelte';

  // One kept session in the Sessions view: what it is, how far the review got, its size, and
  // whether deleting it would lose work.
  let { item, state, selected, toggle, remove }: { item: StoredItem; state: RequestState | null | undefined; selected: boolean; toggle: () => void; remove: () => void } = $props();

  const percent = $derived(item.progress && item.progress.total ? Math.round((100 * item.progress.marked) / item.progress.total) : null);
  const unsaved = $derived(hasUnsaved(item.unsaved));

  async function reveal() {
    if (!item.dir) return;
    const { revealItemInDir } = await import('@tauri-apps/plugin-opener');
    revealItemInDir(item.dir).catch(() => {});
  }
</script>

<li class="session-row" class:selected>
  <input type="checkbox" checked={selected} disabled={!deletable(item)} onchange={toggle} aria-label="Select {item.title}" />
  <div class="main">
    <div class="line">
      <strong title={item.url ?? item.dir ?? ''}>{item.title}</strong>
      {#if item.detail}<span class="muted detail">{item.detail}</span>{/if}
    </div>
    <div class="line tags">
      {#if item.open}<span class="tag accent">open now</span>{/if}
      {#if state === 'merged'}<span class="tag ok">merged</span>{:else if state === 'closed'}<span class="tag ok">closed</span>{:else if state === 'open'}<span class="tag">open on the forge</span>{:else if item.url && state === undefined}<span class="tag muted"><span class="spinner"></span> checking</span>{/if}
      {#if percent !== null}<span class="tag" class:ok={finished(item, null)} title="{item.progress?.marked} of {item.progress?.total} changed lines marked at the last save">{percent}% reviewed</span>{/if}
      {#if item.setAside}<span class="tag">moved aside</span>{/if}
      {#if item.location === 'legacy'}<span class="tag" title="Where versions before ~/.gicio kept it">old location</span>{/if}
      {#if item.kind === 'clone' && item.usedBy.length}<span class="tag" title={item.usedBy.join('\n')}>used by {item.usedBy.length} review cop{item.usedBy.length === 1 ? 'y' : 'ies'}</span>{/if}
      {#if unsaved}<span class="tag warn">⚠ {describeUnsaved(item.unsaved)}</span>{/if}
    </div>
    {#if item.dir}
      <div class="line path muted">
        <span title={item.paths.join('\n')}><bdi>{item.dir}</bdi></span>
        {#if inTauri}<button class="link" onclick={reveal}>Show in Finder</button>{/if}
      </div>
    {/if}
  </div>
  <div class="side">
    <span class="size">{formatBytes(item.size)}</span>
    <span class="muted age" title={item.modified ? `Last change: ${new Date(item.modified).toLocaleString()}` : ''}>changed {formatAge(item.modified)}</span>
    {#if item.created}<span class="muted age" title={`${item.kind === 'clone' ? 'Cloned' : 'Started'}: ${new Date(item.created).toLocaleString()}`}>{item.kind === 'clone' ? 'cloned' : 'started'} {formatDate(item.created)}</span>{/if}
    <button class="small danger" disabled={!deletable(item)} title={item.open ? 'The review open now cannot be deleted' : 'Delete…'} onclick={remove}>Delete</button>
  </div>
</li>

<style>
  .session-row { display: flex; gap: 10px; align-items: flex-start; padding: 8px 10px; border-bottom: 1px solid var(--border); }
  .session-row.selected { background: var(--sel); }
  .session-row input { flex: none; width: auto; margin-top: 3px; }
  .main { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
  .line { display: flex; gap: 6px; align-items: baseline; flex-wrap: wrap; min-width: 0; }
  .detail { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .tags { gap: 4px; }
  .tag { font-size: 11px; padding: 0 6px; border-radius: 8px; border: 1px solid var(--border); white-space: nowrap; }
  .tag.ok { color: var(--ok, #3a3); border-color: currentColor; }
  .tag.accent { color: var(--accent); border-color: currentColor; }
  .tag.warn { color: var(--err); border-color: currentColor; }
  .path { font-size: 11px; flex-wrap: nowrap; }
  .path span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; direction: rtl; text-align: left; }
  .path .link { font-size: 11px; white-space: nowrap; }
  .side { display: flex; flex-direction: column; align-items: flex-end; gap: 3px; flex: none; }
  .size { font-variant-numeric: tabular-nums; font-weight: 600; }
  .age { font-size: 11px; }
</style>

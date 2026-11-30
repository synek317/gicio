<script lang="ts">
  import { describeUnsaved, formatBytes, hasUnsaved } from '../stored-format';
  import type { StoredItem } from '../stored-sessions.svelte';

  // Asks before deleting kept sessions: what goes, how much space it frees, and loudly which of
  // them hold work that is not saved anywhere else (those go only when the reviewer says so).
  let { items, all, cancel, confirm }: { items: StoredItem[]; all: StoredItem[]; cancel: () => void; confirm: (ids: string[], acceptUnsaved: string[]) => void } = $props();

  let loseWork = $state(false);
  const risky = $derived(items.filter((i) => hasUnsaved(i.unsaved)));
  const going = $derived(loseWork ? items : items.filter((i) => !hasUnsaved(i.unsaved)));
  const freed = $derived(going.reduce((n, i) => n + i.size, 0));
  const ids = $derived(new Set(items.map((i) => i.id)));
  /** Clones whose review copies are not deleted with them stay. */
  const blocked = $derived(items.filter((i) => i.kind === 'clone' && i.usedBy.some((c) => !all.some((x) => x.dir === c && ids.has(x.id)))));
  const local = $derived(items.some((i) => i.kind === 'local'));
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && (e.stopPropagation(), cancel())} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="modal-bg confirm-bg" onclick={cancel}>
  <div class="modal delete-confirm" onclick={(e) => e.stopPropagation()}>
    <h2>Delete {items.length === 1 ? items[0].title : `${items.length} sessions`}?</h2>
    <ul class="what">
      {#each items as i (i.id)}<li><span>{i.title}{#if i.detail}<span class="muted">{` · ${i.detail}`}</span>{/if}</span><span class="muted">{formatBytes(i.size)}</span></li>{/each}
    </ul>
    <p class="muted note">
      Review copies, progress and clones made by gicio are deleted for good.
      {#if local}For reviews of local changes only gicio's saved progress goes; the repository itself stays as it is.{/if}
    </p>
    {#if risky.length}
      <div class="warning">
        <strong>⚠ Work not saved anywhere else</strong>
        <ul>{#each risky as i (i.id)}<li>{i.title}: {describeUnsaved(i.unsaved)}{#if i.dir}<span class="muted">{` in ${i.dir}`}</span>{/if}</li>{/each}</ul>
        <label class="toggle"><input type="checkbox" bind:checked={loseWork} /> Delete {risky.length === 1 ? 'it' : 'them'} too and lose that work</label>
        {#if !loseWork}<p class="muted">Without this, {risky.length === 1 ? 'it is' : 'they are'} kept.</p>{/if}
      </div>
    {/if}
    {#if blocked.length}
      <p class="muted note">{blocked.map((b) => b.title).join(', ')}: kept while review copies made from {blocked.length === 1 ? 'it' : 'them'} are still there.</p>
    {/if}
    <footer class="row">
      <span class="spacer"></span>
      <button onclick={cancel}>Cancel</button>
      <button class="danger" disabled={!going.length} onclick={() => confirm(going.map((i) => i.id), loseWork ? risky.map((i) => i.id) : [])}>Delete {going.length === items.length ? '' : `${going.length} of ${items.length} `}({formatBytes(freed)})</button>
    </footer>
  </div>
</div>

<style>
  .confirm-bg { z-index: 70; }
  .delete-confirm { width: 560px; display: flex; flex-direction: column; gap: 10px; }
  h2 { margin: 0; font-size: 16px; }
  .what { list-style: none; margin: 0; padding: 0; max-height: 200px; overflow: auto; border: 1px solid var(--border); border-radius: 6px; }
  .what li { display: flex; justify-content: space-between; gap: 10px; padding: 4px 8px; font-size: 12px; }
  .what li + li { border-top: 1px solid var(--border); }
  .note { margin: 0; font-size: 12px; line-height: 1.5; }
  .warning { border: 1px solid var(--err); border-radius: 6px; padding: 8px 10px; color: var(--fg); font-size: 12px; display: flex; flex-direction: column; gap: 6px; background: color-mix(in srgb, var(--err) 8%, transparent); }
  .warning strong { color: var(--err); }
  .warning ul { margin: 0; padding-left: 18px; }
  .warning p { margin: 0; }
  .warning input { flex: none; width: auto; }
</style>

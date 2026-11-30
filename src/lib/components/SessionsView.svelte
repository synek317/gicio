<script lang="ts">
  import { app } from '../state.svelte';
  import { deletable, finished, formatBytes, KIND_TITLE, olderThan } from '../stored-format';
  import { storedSessions as store, type StoredItem, type StoredKind } from '../stored-sessions.svelte';
  import SessionRow from './SessionRow.svelte';
  import SessionsDeleteConfirm from './SessionsDeleteConfirm.svelte';

  // Sessions: every review gicio keeps (requests and local changes, also where older versions kept
  // them) and gicio's clones, with the disk space each takes, to clean up one by one or in bulk.
  let selected = $state<string[]>([]);
  let days = $state(30);
  let confirming = $state<StoredItem[] | null>(null);
  let failures = $state<{ title: string; reason: string }[]>([]);
  let deleting = $state(false);

  const kinds: StoredKind[] = ['request', 'local', 'clone'];
  const groups = $derived(kinds.map((kind) => ({ kind, items: store.items.filter((i) => i.kind === kind) })).filter((g) => g.items.length));
  const total = $derived(store.items.reduce((n, i) => n + i.size, 0));
  const chosen = $derived(store.items.filter((i) => selected.includes(i.id)));
  const chosenSize = $derived(chosen.reduce((n, i) => n + i.size, 0));
  const sum = (items: StoredItem[]) => formatBytes(items.reduce((n, i) => n + i.size, 0));

  // What is gone from the list cannot stay selected.
  $effect(() => {
    const ids = new Set(store.items.filter(deletable).map((i) => i.id));
    if (selected.some((id) => !ids.has(id))) selected = selected.filter((id) => ids.has(id));
  });

  function toggle(id: string) {
    selected = selected.includes(id) ? selected.filter((x) => x !== id) : [...selected, id];
  }

  /** Adds to the selection everything that matches. */
  function pick(match: (i: StoredItem) => boolean) {
    selected = [...new Set([...selected, ...store.items.filter((i) => deletable(i) && match(i)).map((i) => i.id)])];
  }

  const presets: { label: string; title: string; match: (i: StoredItem) => boolean }[] = $derived([
    { label: 'Finished', title: 'Requests merged or closed, and reviews with every changed line marked', match: (i) => finished(i, i.url ? store.states[i.url] : null) },
    { label: `Not touched for ${days} days`, title: 'Not changed since', match: (i) => olderThan(i, days) },
    { label: 'Moved aside', title: 'Reviews set aside when one was started fresh', match: (i) => i.setAside },
    { label: 'Old location', title: 'What versions before ~/.gicio kept in the app data directory', match: (i) => i.location === 'legacy' },
  ]);

  async function remove(ids: string[], acceptUnsaved: string[]) {
    confirming = null;
    deleting = true;
    try {
      const report = await store.remove(ids, acceptUnsaved);
      failures = report.failed.map((f) => ({ title: f.title || f.id, reason: f.reason }));
      if (report.deleted.length) app.toast(`Deleted ${report.deleted.length} session${report.deleted.length === 1 ? '' : 's'}, freed ${formatBytes(report.freed)}.`, 'info', 6000);
    } catch (e) {
      failures = [{ title: 'Cleaning up', reason: String(e) }];
    } finally {
      deleting = false;
    }
  }

  const close = () => (store.open = false);
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && !confirming && close()} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="modal-bg" onclick={close}>
  <div class="modal sessions" onclick={(e) => e.stopPropagation()}>
    <header class="row">
      <h2>Sessions</h2>
      <span class="muted">{store.items.length} kept · {formatBytes(total)} on disk</span>
      <span class="spacer"></span>
      <button class="ghost small" disabled={store.loading} onclick={() => store.load()}>{#if store.loading}<span class="spinner"></span>{/if} Refresh</button>
      <button class="ghost small" onclick={close} title="Close (Esc)">✕</button>
    </header>

    <div class="toolbar row">
      <span class="muted">Select:</span>
      {#each presets as p}<button class="chip" title={p.title} onclick={() => pick(p.match)}>{p.label}</button>{/each}
      <select bind:value={days} aria-label="Days">{#each [7, 30, 90, 180] as d}<option value={d}>{d} days</option>{/each}</select>
      {#if selected.length}<button class="chip" onclick={() => (selected = [])}>None</button>{/if}
      <span class="spacer"></span>
      <button class="danger" disabled={!chosen.length || deleting} onclick={() => (confirming = chosen)}>{#if deleting}<span class="spinner"></span> Deleting…{:else}Delete selected{chosen.length ? ` (${chosen.length} · ${formatBytes(chosenSize)})` : ''}{/if}</button>
    </div>

    {#if failures.length}
      <div class="failures">
        <strong>Not deleted:</strong>
        <ul>{#each failures as f}<li>{f.title}: {f.reason}</li>{/each}</ul>
        <button class="ghost small" onclick={() => (failures = [])}>Dismiss</button>
      </div>
    {/if}
    {#if store.error}<div class="error">{store.error}</div>{/if}

    <div class="list">
      {#each groups as g (g.kind)}
        <section>
          <h3><span>{KIND_TITLE[g.kind]}</span><span class="muted">{g.items.length} · {sum(g.items)}</span></h3>
          <ul>
            {#each g.items as item (item.id)}
              <SessionRow {item} state={item.url ? store.states[item.url] : null} selected={selected.includes(item.id)} toggle={() => toggle(item.id)} remove={() => (confirming = [item])} />
            {/each}
          </ul>
        </section>
      {:else}
        <p class="muted empty">{store.loading ? 'Looking…' : 'Nothing kept: no reviews of requests, no clones, and no saved reviews in the repositories opened before.'}</p>
      {/each}
    </div>
    <p class="muted foot">Only what gicio made is deleted: review copies and clones in ~/.gicio (and where older versions kept them), and saved progress. Your own checkouts stay as they are. Local reviews are found in the repositories opened from the start screen.</p>
  </div>
</div>

{#if confirming}<SessionsDeleteConfirm items={confirming} all={store.items} cancel={() => (confirming = null)} confirm={remove} />{/if}

<style>
  .sessions { width: 860px; height: 80vh; display: flex; flex-direction: column; gap: 8px; padding: 0; }
  header { padding: 12px 14px 0; gap: 10px; }
  h2 { margin: 0; font-size: 16px; }
  .toolbar { padding: 0 14px; gap: 6px; flex-wrap: wrap; }
  .toolbar select { flex: none; width: auto; font-size: 12px; }
  .list { flex: 1; overflow: auto; border-top: 1px solid var(--border); }
  h3 { position: sticky; top: 0; z-index: 1; display: flex; justify-content: space-between; margin: 0; padding: 6px 10px; font-size: 11px; text-transform: uppercase; letter-spacing: 0.04em; background: var(--bg2, var(--bg)); border-bottom: 1px solid var(--border); }
  h3 .muted { text-transform: none; letter-spacing: 0; font-weight: 400; }
  ul { list-style: none; margin: 0; padding: 0; }
  .empty { padding: 24px 14px; margin: 0; }
  .foot { margin: 0; padding: 0 14px 12px; font-size: 11px; line-height: 1.5; }
  .failures { margin: 0 14px; padding: 6px 10px; border: 1px solid var(--err); border-radius: 6px; font-size: 12px; }
  .failures ul { margin: 4px 0; padding-left: 18px; list-style: disc; }
  .error { margin: 0 14px; }
</style>

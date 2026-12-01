<script lang="ts">
  import { formatBytes, KIND_TITLE } from '../stored-format';
  import { storedSessions as store, type StoredItem, type StoredKind } from '../stored-sessions.svelte';
  import SessionRow from './SessionRow.svelte';

  // Kept sessions grouped by kind (requests, local reviews, clones), each group with its count and size.
  let { items, selected, toggle, remove }: { items: StoredItem[]; selected: string[]; toggle: (id: string) => void; remove: (item: StoredItem) => void } = $props();

  const kinds: StoredKind[] = ['request', 'local', 'clone'];
  const groups = $derived(kinds.map((kind) => ({ kind, items: items.filter((i) => i.kind === kind) })).filter((g) => g.items.length));
  const sum = (items: StoredItem[]) => formatBytes(items.reduce((n, i) => n + i.size, 0));
</script>

{#each groups as g (g.kind)}
  <section>
    <h3><span>{KIND_TITLE[g.kind]}</span><span class="muted">{g.items.length} · {sum(g.items)}</span></h3>
    <ul>
      {#each g.items as item (item.id)}
        <SessionRow {item} state={item.url ? store.states[item.url] : null} selected={selected.includes(item.id)} toggle={() => toggle(item.id)} remove={() => remove(item)} />
      {/each}
    </ul>
  </section>
{/each}

<style>
  h3 { position: sticky; top: 0; z-index: 1; display: flex; justify-content: space-between; margin: 0; padding: 6px 10px; font-size: 11px; text-transform: uppercase; letter-spacing: 0.04em; background: var(--bg2, var(--bg)); border-bottom: 1px solid var(--border); }
  h3 .muted { text-transform: none; letter-spacing: 0; font-weight: 400; }
  ul { list-style: none; margin: 0; padding: 0; }
</style>

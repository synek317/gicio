<script lang="ts">
  import { deletable } from '../stored-format';
  import type { StoredItem } from '../stored-sessions.svelte';

  // Selects or unselects every item that can be deleted among `items` at once; half checked while
  // only some of them are selected.
  let { items, selected, set, label }: { items: StoredItem[]; selected: string[]; set: (ids: string[], on: boolean) => void; label: string } = $props();

  const ids = $derived(items.filter(deletable).map((i) => i.id));
  const count = $derived(ids.filter((id) => selected.includes(id)).length);
  const all = $derived(ids.length > 0 && count === ids.length);
</script>

<label class="select-all" title={all ? 'Unselect all of them' : 'Select all of them (except the review open now)'}>
  <input type="checkbox" checked={all} indeterminate={count > 0 && !all} disabled={!ids.length} onchange={() => set(ids, !all)} />
  {label}
</label>

<style>
  .select-all { display: inline-flex; align-items: center; gap: 6px; cursor: pointer; white-space: nowrap; }
  .select-all input { flex: none; width: auto; margin: 0; }
</style>

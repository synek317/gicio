<script lang="ts">
  import { notifications } from '../notifications.svelte';
  import NoticeCard from './NoticeCard.svelte';

  // Fresh messages show for a few seconds; the list behind the status bar icon keeps them after.
  const shown = $derived(notifications.open ? [] : notifications.list.filter((n) => n.popup));
</script>

<div class="notice-popups">
  {#each shown as n (n.id)}<NoticeCard notice={n} />{/each}
</div>

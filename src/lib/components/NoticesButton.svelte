<script lang="ts">
  import { notifications } from '../notifications.svelte';
  import NoticeCard from './NoticeCard.svelte';

  const count = $derived(notifications.list.length);
  const hasError = $derived(notifications.list.some((n) => n.kind === 'error'));
</script>

{#if count}
  <span class="menu-anchor">
    <button class="ghost small notices-btn" class:err={hasError} onclick={() => (notifications.open = !notifications.open)} title="Messages">
      🔔 {count}
    </button>
    {#if notifications.open}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="pop-bg" onclick={() => (notifications.open = false)}></div>
      <section class="notices-pop">
        <div class="row">
          <h4 class="muted">Messages</h4>
          <span class="spacer"></span>
          <button class="ghost small" onclick={() => notifications.dismissAll()}>Dismiss all</button>
        </div>
        {#each [...notifications.list].reverse() as n (n.id)}<NoticeCard notice={n} />{/each}
      </section>
    {/if}
  </span>
{/if}

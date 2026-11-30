<script lang="ts">
  import { notifications, type Notice } from '../notifications.svelte';

  let { notice }: { notice: Notice } = $props();

  function retry() {
    notifications.dismiss(notice.id);
    notice.retry?.();
  }
</script>

<div class="notice {notice.kind}">
  <span class="notice-text">{notice.text}</span>
  {#if notice.retry}<button class="small primary" onclick={retry} title="Run this step again, with the current AI and sign-ins">Retry</button>{/if}
  <button class="ghost small" onclick={() => notifications.dismiss(notice.id)}>Dismiss</button>
</div>

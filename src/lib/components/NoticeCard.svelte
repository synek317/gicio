<script lang="ts">
  import { notifications, type Notice } from '../notifications.svelte';

  let { notice }: { notice: Notice } = $props();
</script>

<div class="notice {notice.kind}">
  <span class="notice-text">{notice.text}</span>
  <button class="ghost small" onclick={() => notifications.dismiss(notice.id)}>Dismiss</button>
</div>

<script lang="ts">
  import { notifications, type Notice } from '../notifications.svelte';
  import ErrorDetails from './ErrorDetails.svelte';

  let { notice }: { notice: Notice } = $props();
  let open = $state(false);

  const error = $derived(notice.error);
  // The root cause, under what gicio was doing: usually what to fix.
  const cause = $derived(error?.root);

  function retry() {
    notifications.dismiss(notice.id);
    notice.retry?.();
  }

  function toggle() {
    open = !open;
    if (open) notifications.pin(notice.id);
  }
</script>

<div class="notice {notice.kind}">
  <div class="notice-body">
    <span class="notice-text">{notice.text}</span>
    {#if cause && !open}<span class="notice-cause">{cause}</span>{/if}
    {#if open && error}<ErrorDetails {error} />{/if}
  </div>
  {#if error?.hasDetails}<button class="ghost small" onclick={toggle} aria-expanded={open} title="What went wrong, in full">{open ? 'Less' : 'Details'}</button>{/if}
  {#if notice.retry}<button class="small primary" onclick={retry} title="Run this step again, with the current AI and sign-ins">Retry</button>{/if}
  <button class="ghost small" onclick={() => notifications.dismiss(notice.id)}>Dismiss</button>
</div>

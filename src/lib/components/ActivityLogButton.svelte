<script lang="ts">
  import { activityLog } from '../activity-log.svelte';

  // Opens the activity log. While programs run in the background it says how many, and which.
  activityLog.start();
  const running = $derived(activityLog.running);
  const title = $derived(running.length ? `Running in the background:\n${running.map((e) => e.command).join('\n')}` : 'Activity log: what gicio runs in the background');
</script>

<button class="ghost small" class:busy={running.length} onclick={() => activityLog.toggle()} {title}>
  {#if running.length}<span class="spinner"></span> {running.length} running{:else}Activity{/if}
</button>

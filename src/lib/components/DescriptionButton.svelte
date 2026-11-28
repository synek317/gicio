<script lang="ts">
  import { needsWork } from '../requirement-status';
  import { app } from '../state.svelte';

  /** The description of the change in the top bar (the window's title bar on macOS): its first line,
   *  and a click opens all of it with the check against it. */
  const s = $derived(app.snap!);
  const title = $derived(s.intent?.text.split('\n').find((l) => l.trim())?.replace(/^#+\s*/, '').trim() ?? null);
  const open = $derived(s.requirements.filter(needsWork).length);
</script>

<button class="ghost description-button" onclick={() => (app.descriptionOpen = true)} title="What the change should do, and whether it does: the description and the AI's check against it">
  <span class="description-label">Description</span>
  {#if title}<span class="description-title">{title}</span>{:else}<span class="muted">none yet, add one</span>{/if}
  {#if s.checkingIntent}<span class="spinner"></span>{:else if s.intentChecked && !s.intentStale}<span class="badge" class:follow={open > 0}>{open ? `${open} to deal with` : 'checked'}</span>{:else if s.intentStale}<span class="badge follow">outdated</span>{/if}
</button>

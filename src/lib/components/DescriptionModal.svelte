<script lang="ts">
  import { untrack } from 'svelte';
  import { app } from '../state.svelte';
  import TaskPanel from './TaskPanel.svelte';

  /** The description of the change and the AI's check against it, over the review. Going somewhere
   *  from it (To do, the code, a conversation) closes it. */
  const close = () => (app.descriptionOpen = false);
  const opened = untrack(() => ({ view: app.view, composer: app.composer }));
  $effect(() => {
    if (app.view !== opened.view || app.composer !== opened.composer) untrack(close);
  });
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && close()} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="modal-bg" onclick={close}>
  <div class="modal description-modal" onclick={(e) => e.stopPropagation()}>
    <header class="row">
      <h2>Description</h2>
      {#if app.snap?.checkingIntent}<span class="spinner"></span>{/if}
      <span class="spacer"></span>
      <button class="ghost" onclick={close} title="Close (Esc)">✕</button>
    </header>
    <TaskPanel />
  </div>
</div>

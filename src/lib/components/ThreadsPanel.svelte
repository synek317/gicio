<script lang="ts">
  import { panelVisible } from '../panels.svelte';
  import { app } from '../state.svelte';
  import Conversations from './Conversations.svelte';
  import TaskPanel from './TaskPanel.svelte';

  /** The right panel: every conversation, and the description of the change with its check. */
  // The description check needs an AI; without one the tab is gone.
  $effect(() => {
    if (!app.aiOn && app.rightTab === 'task') app.rightTab = 'conversations';
  });
  const conv = $derived(app.rightTab === 'conversations');
  const busy = $derived(!!app.snap?.chatBusy || !!app.snap?.threads.some((t) => t.busy));
</script>

<aside class="threads" class:panel-hidden={!panelVisible('right')}>
  <nav class="tabs">
    <button class:active={conv} onclick={() => (app.rightTab = 'conversations')} title="The conversations about what is on screen, the whole change and everything else">Conversations{#if busy} <span class="spinner"></span>{/if}</button>
    {#if app.aiOn}
      <button class:active={!conv} onclick={() => (app.rightTab = 'task')} title="What the change was supposed to do, and whether it does">Description{#if app.snap?.checkingIntent} <span class="spinner"></span>{/if}</button>
    {/if}
  </nav>
  {#if conv}<Conversations />{:else}<TaskPanel />{/if}
</aside>

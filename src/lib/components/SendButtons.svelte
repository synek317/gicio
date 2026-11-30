<script lang="ts">
  import { app } from '../state.svelte';
  import type { SendMode } from '../types';

  /** The two things a message can do: start (or continue) a conversation now, or wait for later.
   *  Without AI a message is a note, which stays open (and in To do) until resolved. */
  let { send, disabled = false, small = false, reply = false }: { send: (mode: SendMode) => void; disabled?: boolean; small?: boolean; reply?: boolean } = $props();
</script>

{#if app.aiOn}
  <button class:small onclick={() => send('later')} {disabled} title="Leave it for later, in To do (the last step), where the AI can take everything at once; you can also resolve items yourself.">{reply ? 'Later' : 'Add for later'}</button>
  <button class="primary" class:small onclick={() => send('ask')} {disabled} title="The AI answers now, in this conversation">{reply ? 'Send' : 'Start conversation'} <kbd>⌘↵</kbd></button>
{:else}
  <!-- Without AI every open note is in To do anyway, so putting one off for later would change nothing. -->
  <button class="primary" class:small onclick={() => send('note')} {disabled} title="Keep it as an open note; open notes are listed in To do until resolved">{reply ? 'Add' : 'Add note'} <kbd>⌘↵</kbd></button>
{/if}

<script lang="ts">
  import { run } from '../actions';
  import { api } from '../api';
  import { app } from '../state.svelte';
  import Messages from './Messages.svelte';
  import SummaryBox from './SummaryBox.svelte';

  /** The conversation about the change as a whole, with its summary; it is written to in the box at
   *  the bottom of the conversations. */
  const s = $derived(app.snap!);
  const job = $derived(app.jobs.findLast((j) => j.kind === 'chat' && j.status === 'running'));

</script>

<div class="card thread whole">
  {#if app.aiOn}
    <SummaryBox />
    {#if !s.chat.length && !s.chatBusy}
      <p class="muted small">Ask anything about the change as a whole: design, alternatives, what to check, how parts fit together. The AI sees the list of files, the review steps and your progress, and can read the code.</p>
    {/if}
  {:else if !s.chat.length}
    <p class="muted small">Notes about the change as a whole: design doubts, what to check, what to change. They end up in the exported review.</p>
  {/if}
  {#if s.chat.length || s.chatBusy}<Messages messages={s.chat} busy={s.chatBusy} {job} busyText="thinking…" />{/if}
  {#if s.chat.length}<button class="link small clear-chat" onclick={() => run(api.clearChat())} title="Forget this conversation">Clear conversation</button>{/if}
</div>

<script lang="ts">
  import { untrack } from 'svelte';
  import { run, startConversation, startThread, stepOnScreen } from '../actions';
  import { api } from '../api';
  import { app } from '../state.svelte';
  import { stepLabel } from '../step-labels';
  import type { SendMode } from '../types';
  import Composer from './Composer.svelte';

  /** The box at the bottom of the conversations, as in a chat. It starts a conversation about the lines
   *  picked for it (selection, `c`, Discuss), else continues the whole-change conversation when that is
   *  open, else starts one about the step on screen (or the whole change, outside a step). */
  let { whole }: { whole: boolean } = $props();

  const a = $derived(app.composer?.anchor);
  const step = $derived(app.composer ? app.composer.chunk : stepOnScreen());
  const target = $derived.by(() => {
    if (a) return `On ${a.path}:${a.side === 'old' ? '−' : '+'}${a.start}${a.end > a.start ? `–${a.end}` : ''}`;
    if (!app.composer && whole) return 'The whole change';
    if (step) return `About step ${stepLabel(app.snap?.chunks ?? [], step) ?? ''}`;
    return 'About the whole change';
  });

  // A prefilled text (Discuss on a finding or a requirement) starts the box over with it.
  let draft = $state('');
  let draftKey = $state(0);
  $effect(() => {
    const d = app.composerDraft;
    if (!d) return;
    untrack(() => {
      draft = d;
      draftKey++;
      app.composerDraft = '';
    });
  });

  // Picking lines for it, or opening the whole-change conversation (t), puts the cursor in it.
  let focus = $state(0);
  $effect(() => {
    if (app.composer) untrack(() => focus++);
  });
  $effect(() => {
    if (app.chatFocus) untrack(() => focus++);
  });

  function send(mode: SendMode, text: string, edits: boolean) {
    if (app.composer) return startThread(mode, text, edits);
    if (whole) return mode === 'ask' ? run(api.chatSend(text, edits)) : startConversation(null, null, mode, text, edits);
    return startConversation(step, null, mode, text, edits);
  }
</script>

<div class="conv-composer">
  <div class="row">
    <span class="anchor muted small">{target}</span>
    <span class="spacer"></span>
    {#if app.composer}<button class="ghost small" onclick={() => (app.composer = null)} title="Back to the step (Esc)">✕</button>{/if}
  </div>
  {#key draftKey}
    <Composer {send} initial={draft} {focus} rows={4} placeholder={app.aiOn ? 'Question, doubt or change request… (⌘↵ asks the AI)' : 'Note, doubt or change request…'} />
  {/key}
</div>

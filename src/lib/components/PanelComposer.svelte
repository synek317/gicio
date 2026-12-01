<script lang="ts">
  import { untrack } from 'svelte';
  import { run, startConversation, startThread } from '../actions';
  import { api } from '../api';
  import { showNewDiscussion, type DiscussionTarget } from '../discussion-target';
  import { app } from '../state.svelte';
  import type { SendMode } from '../types';
  import Composer from './Composer.svelte';

  /** The one box of the conversations panel, at its bottom as in a chat. It writes to what the panel
   *  shows above it (`target`): replies in the picked conversation, continues the whole-change one, or
   *  starts a new one. */
  let { target }: { target: DiscussionTarget } = $props();

  let body = $state('');
  let allowEdits = $state(true);
  let focus = $state(0);
  const thread = $derived(target.kind === 'thread' ? target.thread : null);
  const threadId = $derived(thread?.id ?? null);

  // A reply keeps the conversation's own setting for code edits; a new conversation starts with them allowed.
  $effect(() => {
    const id = threadId;
    untrack(() => (allowEdits = id ? (app.snap?.threads.find((t) => t.id === id)?.allowEdits ?? true) : true));
  });

  // A prefilled text (Discuss on a finding or a requirement) replaces what was typed.
  $effect(() => {
    const d = app.composerDraft;
    if (!d) return;
    untrack(() => {
      body = d;
      app.composerDraft = '';
      focus++;
    });
  });

  // Picking lines for it, or opening the whole-change conversation (t), puts the cursor in it.
  $effect(() => {
    if (app.composer) untrack(() => focus++);
  });
  $effect(() => {
    if (app.chatFocus) untrack(() => focus++);
  });

  const busy = $derived(thread?.busy || (target.kind === 'whole' && app.snap?.chatBusy) ? 'The AI is answering…' : null);
  const placeholder = $derived(
    thread
      ? `${app.aiOn ? 'Reply' : 'Add to the note'}${thread.status === 'resolved' ? ' (reopens it)' : ''}…`
      : app.aiOn
        ? 'Question, doubt or change request…'
        : 'Note, doubt or change request…',
  );

  function send(mode: SendMode, text: string, edits: boolean) {
    if (target.kind === 'thread') return run(api.sendMessage(target.thread.id, text, mode, edits));
    if (target.kind === 'whole') return mode === 'ask' ? run(api.chatSend(text, edits)) : startConversation(null, null, mode, text, edits);
    if (app.composer) return startThread(mode, text, edits);
    return startConversation(target.chunk, null, mode, text, edits);
  }

  /** Esc in the box: from a reply, or from lines picked for a new one, back to a plain new conversation. */
  function key(e: KeyboardEvent) {
    if (e.key !== 'Escape') return;
    if (app.composer) app.composer = null;
    else if (thread) showNewDiscussion();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="conv-composer" onkeydown={key}>
  <Composer {send} bind:body bind:allowEdits {placeholder} {busy} {focus} start={thread ? 'Send' : 'Start discussion'} />
</div>

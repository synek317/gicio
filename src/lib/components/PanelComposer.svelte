<script lang="ts">
  import { untrack } from 'svelte';
  import { reply, run, startDiscussion, startComposedDiscussion } from '../actions';
  import { api } from '../api';
  import { showNewDiscussion, type DiscussionTarget } from '../discussion-target';
  import { app } from '../state.svelte';
  import type { SendMode } from '../types';
  import Composer from './Composer.svelte';

  /** The one box of the discussions panel, at its bottom as in a chat. It writes to what the panel
   *  shows above it (`target`): replies in the picked discussion, continues the whole-change one, or
   *  starts a new one. */
  let { target }: { target: DiscussionTarget } = $props();

  let body = $state('');
  let allowEdits = $state(true);
  let focus = $state(0);
  const discussion = $derived(target.kind === 'discussion' ? target.discussion : null);
  const discussionId = $derived(discussion?.id ?? null);

  // A reply keeps the discussion's own setting for code edits; a new discussion starts with them allowed.
  $effect(() => {
    const id = discussionId;
    untrack(() => (allowEdits = id ? (app.snap?.discussions.find((t) => t.id === id)?.allowEdits ?? true) : true));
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

  // Picking lines for it, or opening the whole-change discussion (t), puts the cursor in it.
  $effect(() => {
    if (app.composer) untrack(() => focus++);
  });
  $effect(() => {
    if (app.chatFocus) untrack(() => focus++);
  });

  const busy = $derived(discussion?.busy || (target.kind === 'whole' && app.snap?.chatBusy) ? 'The AI is answering…' : null);
  const placeholder = $derived(
    discussion
      ? `${app.aiOn ? 'Reply' : 'Add a comment'}${discussion.status === 'resolved' ? ' (reopens it)' : ''}…`
      : app.aiOn
        ? 'Question, doubt or change request…'
        : 'Comment, doubt or change request…',
  );

  function send(mode: SendMode, text: string, edits: boolean) {
    if (target.kind === 'discussion') return reply(target.discussion.id, mode, text, edits);
    if (target.kind === 'whole') return mode === 'ask' ? run(api.chatSend(text, edits)) : startDiscussion(null, null, mode, text, edits);
    if (app.composer) return startComposedDiscussion(mode, text, edits);
    return startDiscussion(target.chunk, null, mode, text, edits);
  }

  /** Esc in the box: from a reply, or from lines picked for a new one, back to a plain new discussion. */
  function key(e: KeyboardEvent) {
    if (e.key !== 'Escape') return;
    if (app.composer) app.composer = null;
    else if (discussion) showNewDiscussion();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="conv-composer" onkeydown={key}>
  <Composer {send} bind:body bind:allowEdits {placeholder} {busy} {focus} start={discussion || (target.kind === 'whole' && app.snap?.chat.length) ? 'Reply' : 'Start discussion'} />
</div>

<script lang="ts">
  import { api } from '../api';
  import { requestKind, type HandBackDraft } from '../hand-back';
  import { app } from '../state.svelte';
  import type { HandBackInfo } from '../types';
  import HandBackFiles from './HandBackFiles.svelte';

  /** What the chosen way of wrapping up needs: a comment, or branch, commit message and title. */
  let { draft = $bindable(), info, busy }: { draft: HandBackDraft; info: HandBackInfo; busy: boolean } = $props();
  let writing = $state(false);
  const n = $derived(info.changes.length);

  async function writeMessage() {
    writing = true;
    try {
      draft.message = await api.suggestReviewCommitMessage();
    } catch (e) {
      app.fail(e);
    }
    writing = false;
  }
</script>

<div class="hand-back-section">
  {#if draft.kind === 'approve'}
    {#if n}
      <p class="warn-text small">The review copy has {n} changed file(s). Approving ignores them: they are not sent, and stay in the review copy.</p>
    {/if}
    <textarea rows="4" bind:value={draft.note} placeholder="Comment (optional)" disabled={busy}></textarea>
  {:else if draft.kind === 'suggest'}
    <p class="muted small">Each changed run of lines becomes a suggestion on those lines. What cannot go on lines goes into one general comment as a diff. {n} file(s):</p>
    <HandBackFiles changes={info.changes} />
    <textarea rows="3" bind:value={draft.note} placeholder="General comment (optional)" disabled={busy}></textarea>
  {:else}
    <p class="muted small">All {n} changed file(s) go into the commit:</p>
    <HandBackFiles changes={info.changes} />
    <label class="hand-back-field">New branch <input bind:value={draft.branch} disabled={busy} spellcheck="false" /></label>
    <textarea rows="4" bind:value={draft.message} placeholder="Commit message" disabled={busy || writing}></textarea>
    {#if app.aiOn}
      <div class="row"><button disabled={busy || writing} onclick={writeMessage}>{writing ? 'Writing…' : 'Write commit message with AI'}</button></div>
    {/if}
    <label class="hand-back-field">Title <input bind:value={draft.title} disabled={busy} /></label>
    <p class="muted small">The {requestKind(info)} goes into {info.details?.branch} and is assigned to {info.details?.author.username}.</p>
  {/if}
</div>

<script lang="ts">
  import type { HandBackDraft } from '../hand-back';
  import type { HandBackInfo, ReviewVerdict } from '../types';

  /** The verdict sent to the forge with the reviewer's comment. */
  let { draft = $bindable(), info, busy }: { draft: HandBackDraft; info: HandBackInfo; busy: boolean } = $props();

  const OPTIONS = $derived<{ id: ReviewVerdict | 'none'; label: string; hint: string }[]>([
    { id: 'approve', label: 'Approve', hint: 'the comment is optional' },
    {
      id: 'requestChanges',
      label: 'Request changes',
      hint: info.forge === 'github' ? 'with a comment saying what' : 'GitLab’s API has none: withdraws your approval and posts the comment',
    },
    { id: 'comment', label: 'Comment only', hint: 'no verdict' },
    { id: 'none', label: 'Nothing', hint: 'send no verdict' },
  ]);
</script>

<fieldset class="hand-back-section">
  <legend>Verdict on {info.label}</legend>
  {#each OPTIONS as o (o.id)}
    <label class="choice">
      <input type="radio" name="verdict" value={o.id} bind:group={draft.verdict} disabled={busy} />
      <span>{o.label} <span class="muted small">{o.hint}</span></span>
    </label>
  {/each}
  {#if draft.verdict !== 'none'}
    <textarea rows="4" bind:value={draft.note} placeholder={draft.verdict === 'approve' ? 'Comment (optional)' : 'Comment'} disabled={busy}></textarea>
  {/if}
</fieldset>

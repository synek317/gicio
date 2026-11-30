<script lang="ts">
  import { blocked, requestKind, type HandBackDraft, type HandBackKind } from '../hand-back';
  import type { HandBackInfo } from '../types';

  /** The three ways to wrap up the review of a request. */
  let { draft = $bindable(), info, busy }: { draft: HandBackDraft; info: HandBackInfo; busy: boolean } = $props();

  const OPTIONS = $derived<{ id: HandBackKind; label: string; hint: string }[]>([
    { id: 'approve', label: 'Approve', hint: `approve ${info.label}, with a comment if you like` },
    { id: 'suggest', label: 'Add comments with suggestions', hint: `your changes as suggestions on its lines, for ${info.details?.author.username ?? 'the author'} to apply` },
    { id: 'newRequest', label: `Create a new ${requestKind(info)}`, hint: `your changes on a new branch, into ${info.details?.branch ?? 'its branch'}` },
  ]);
</script>

<fieldset class="hand-back-section">
  {#each OPTIONS as o (o.id)}
    {@const why = blocked(o.id, info)}
    <label class="choice" class:disabled={!!why} title={why ?? ''}>
      <input type="radio" name="hand-back" value={o.id} bind:group={draft.kind} disabled={busy || !!why} />
      <span>{o.label} <span class="muted small">{why ?? o.hint}</span></span>
    </label>
  {/each}
</fieldset>

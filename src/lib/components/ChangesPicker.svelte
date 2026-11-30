<script lang="ts">
  import { newRequestBlocked, pushToSourceBlocked, type HandBackDraft } from '../hand-back';
  import type { HandBackInfo } from '../types';

  /** What happens to the changes made in the review copy (by the reviewer or the AI). */
  let { draft = $bindable(), info, busy }: { draft: HandBackDraft; info: HandBackInfo; busy: boolean } = $props();

  const kind = $derived(info.forge === 'github' ? 'pull request' : 'merge request');
  const branch = $derived(info.source?.branch ?? 'its branch');
  const toSource = $derived(pushToSourceBlocked(info));
  const toNew = $derived(newRequestBlocked(info));
  const OPTIONS = $derived([
    { id: 'keep', label: 'Keep them in the review copy', hint: 'nothing is pushed', blocked: null },
    { id: 'pushToSource', label: `Commit and push to ${branch}`, hint: `the branch of ${info.label}`, blocked: toSource },
    { id: 'newRequest', label: 'Commit to a new branch', hint: `and open a ${kind} into ${branch}`, blocked: toNew },
  ] as const);
</script>

<fieldset class="hand-back-section">
  <legend>Your changes</legend>
  {#if !info.changes.length}
    <p class="muted small">The review copy has no changes of yours or the AI’s on top of {info.label}.</p>
  {:else}
    <p class="muted small">{info.changes.length} file(s) changed on top of {info.label}; all of them go into the commit:</p>
    <ul class="hand-back-files">
      {#each info.changes as c (c.path)}<li><span class="muted">{c.kind}</span> {c.path}</li>{/each}
    </ul>
    {#each OPTIONS as o (o.id)}
      <label class="choice" class:disabled={!!o.blocked} title={o.blocked ?? ''}>
        <input type="radio" name="changes" value={o.id} bind:group={draft.changes} disabled={busy || !!o.blocked} />
        <span>{o.label} <span class="muted small">{o.blocked ?? o.hint}</span></span>
      </label>
    {/each}
    {#if draft.changes !== 'keep'}
      <textarea rows="3" bind:value={draft.message} placeholder="Commit message" disabled={busy}></textarea>
    {/if}
    {#if draft.changes === 'newRequest'}
      <label class="hand-back-field">New branch <input bind:value={draft.branch} disabled={busy} spellcheck="false" /></label>
      <label class="hand-back-field">Title <input bind:value={draft.title} disabled={busy} /></label>
    {/if}
  {/if}
</fieldset>

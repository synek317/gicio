<script lang="ts">
  import { onMount } from 'svelte';
  import { checkTarget, copyName, duplicateFile, renameFile } from '../file-actions';
  import { fileMenu, type FileDialog } from '../file-menu.svelte';

  /** Asks for the new path of a file to rename or duplicate, relative to the repository root. */
  const d: FileDialog = fileMenu.dialog!;
  const rename = d.kind === 'rename';
  let value = $state(rename ? d.path : copyName(d.path));
  let busy = $state(false);
  let touched = $state(false);
  let input: HTMLInputElement | undefined = $state();
  const checked = $derived(checkTarget(value, d.path));
  const error = $derived(touched && 'error' in checked ? checked.error : '');

  // The file name is selected, without its extension, as file managers do.
  onMount(() => {
    if (!input) return;
    input.focus();
    const slash = value.lastIndexOf('/') + 1;
    const dot = value.lastIndexOf('.');
    input.setSelectionRange(slash, dot > slash ? dot : value.length);
  });

  const close = () => (fileMenu.dialog = null);

  async function submit() {
    touched = true;
    if (busy || !('path' in checked)) return;
    busy = true;
    try {
      if (await (rename ? renameFile : duplicateFile)(d.path, checked.path)) close();
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && (e.stopPropagation(), close())} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="modal-bg" onclick={close}>
  <div class="modal rename-dialog" onclick={(e) => e.stopPropagation()}>
    <h2>{rename ? 'Rename' : 'Duplicate'} <code>{d.path}</code></h2>
    <p class="muted small">{rename ? 'New path' : 'Path of the copy'}, relative to the repository root. {rename ? 'Lines the move adds to the change' : 'The copy'} count{rename ? '' : 's'} as your own edit.</p>
    <input bind:this={input} bind:value oninput={() => (touched = true)} onkeydown={(e) => e.key === 'Enter' && submit()} spellcheck="false" disabled={busy} />
    {#if error}<p class="error small">{error}</p>{/if}
    <div class="row"><span class="spacer"></span><button onclick={close}>Cancel</button><button class="primary" disabled={busy || !('path' in checked)} onclick={submit}>{busy ? 'Working…' : rename ? 'Rename' : 'Duplicate'} <kbd>↵</kbd></button></div>
  </div>
</div>

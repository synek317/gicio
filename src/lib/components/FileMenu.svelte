<script lang="ts">
  import { editFile, markKeys } from '../actions';
  import { copyFullPath, copyRelativePath, deleteFile } from '../file-actions';
  import { fileMenu } from '../file-menu.svelte';
  import { anyChoice, keysUnder, lineCount, markChoices } from '../mark-choices';
  import { previewOff, previewOn } from '../preview';
  import { reviewWithAi } from '../review-actions';
  import { app } from '../state.svelte';
  import type { MarkStatus } from '../types';

  /** Right-click menu of a file (or folder) in the file list: its review marks (as the ✓ ⏸ buttons
   *  of its row, plus taking them back), the file itself, and what is on disk. */
  const m = $derived(fileMenu.open!);
  const inDiff = $derived(app.files.has(m.path));
  const what = $derived(inDiff ? 'file' : 'folder');
  const choices = $derived(markChoices(keysUnder(m.path)));
  const mark = (keys: string[], status: MarkStatus | null) => () => markKeys(keys, status, false);
  // The accept item highlights its lines while pointed at; closing the menu ends that.
  $effect(() => previewOff);
  let menuW = $state(220);
  let menuH = $state(0);

  /** Closes the menu first: the action may open a dialog of its own. */
  function act(f: (path: string) => unknown) {
    const path = m.path;
    fileMenu.open = null;
    f(path);
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && (e.stopPropagation(), (fileMenu.open = null))} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="menu-bg" onclick={() => (fileMenu.open = null)} oncontextmenu={(e) => { e.preventDefault(); fileMenu.open = null; }}>
  <div class="menu file-menu" role="menu" tabindex="-1" bind:offsetWidth={menuW} bind:offsetHeight={menuH} style="left:{Math.max(4, Math.min(m.x, window.innerWidth - menuW - 4))}px; top:{Math.max(4, Math.min(m.y, window.innerHeight - menuH - 4))}px" onclick={(e) => e.stopPropagation()}>
    <div class="muted small menu-note mono" title={m.path}>{m.path}</div>
    {#if anyChoice(choices)}
      {#if choices.accept.length}<button role="menuitem" onmouseenter={() => previewOn(choices.accept)} onmouseleave={previewOff} onclick={() => act(mark(choices.accept, 'accepted'))}>✓ Accept {what} <span class="muted">{lineCount(choices.accept.length)}</span></button>{/if}
      {#if choices.defer.length}<button role="menuitem" onclick={() => act(mark(choices.defer, 'deferred'))}>⏸ Later <span class="muted">put {lineCount(choices.defer.length)} in To do</span></button>{/if}
      {#if choices.undefer.length}<button role="menuitem" onclick={() => act(mark(choices.undefer, null))}>Back to pending <span class="muted">{lineCount(choices.undefer.length)} from To do</span></button>{/if}
      {#if choices.unaccept.length}<button role="menuitem" onclick={() => act(mark(choices.unaccept, null))}>↺ Unaccept {what} <span class="muted">{lineCount(choices.unaccept.length)}</span></button>{/if}
      <hr />
    {/if}
    {#if inDiff && app.aiOn}
      <button role="menuitem" onclick={() => act((path) => reviewWithAi({ kind: 'file', path }))}>AI review this file</button>
    {/if}
    {#if m.isFile}<button role="menuitem" onclick={() => act((path) => editFile(path))}>Open in editor</button>{/if}
    {#if (inDiff && app.aiOn) || m.isFile}<hr />{/if}
    <button role="menuitem" onclick={() => act(copyFullPath)}>Copy path</button>
    <button role="menuitem" onclick={() => act(copyRelativePath)}>Copy relative path</button>
    {#if m.isFile}
      <hr />
      <button role="menuitem" onclick={() => act((path) => (fileMenu.dialog = { kind: 'rename', path }))}>Rename…</button>
      <button role="menuitem" onclick={() => act((path) => (fileMenu.dialog = { kind: 'duplicate', path }))}>Duplicate…</button>
      <hr />
      <button role="menuitem" class="danger-item" onclick={() => act(deleteFile)}>Delete…</button>
    {/if}
  </div>
</div>

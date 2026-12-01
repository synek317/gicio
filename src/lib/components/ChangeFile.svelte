<script lang="ts">
  import { canEditChangeHunk, changeEditId, changeEditing, editChangeHunk } from '../change-edit.svelte';
  import { closeEditor } from '../actions';
  import { unifiedRows } from '../rows';
  import { app } from '../state.svelte';
  import type { FileDiff } from '../types';
  import CodeText from './CodeText.svelte';
  import InlineEditor from './InlineEditor.svelte';

  /** One file of an AI change: what the AI removed and wrote. A hunk can be edited in place, as the
   *  file is now (`editable`: not for a deleted file or an undone change). */
  let { file, change, editable }: { file: FileDiff; change: string; editable: boolean } = $props();

  const editing = (id: string) => app.editing?.hunk === id && changeEditing.hunk != null;
</script>

<div class="file-block">
  <header class="file-head">
    <span class="status s-{file.status}">{file.status}</span>
    <span class="path">{file.path}</span>
  </header>
  {#each file.hunks as hunk (hunk.id)}
    {@const id = changeEditId(change, hunk)}
    <section class="hunk" class:editing={editing(id)}>
      <header class="hunk-head">
        <span class="hdr">@@ -{hunk.oldStart},{hunk.oldLen} +{hunk.newStart},{hunk.newLen} @@</span>
        <span class="spacer"></span>
        {#if editing(id)}
          <button class="ghost close-editor" onclick={closeEditor} title="Close the editor (Esc); asks before discarding changes">✕</button>
        {:else if editable && file.status !== 'deleted' && canEditChangeHunk(hunk)}
          <button onclick={() => editChangeHunk(change, hunk)} title="Edit these lines in place, as the file is now">✎ Edit</button>
        {/if}
      </header>
      {#if editing(id)}
        <InlineEditor hunk={changeEditing.hunk!} reviewOld={false} />
      {:else}
        <div class="rows unified">
          {#each unifiedRows(hunk) as row, i (i)}
            <div class="line {row.cell.kind}">
              <span class="gutter"><span class="no">{row.oldNo ?? ''}</span><span class="no">{row.newNo ?? ''}</span><span class="mk">{row.cell.kind === 'added' ? '+' : row.cell.kind === 'removed' ? '−' : ''}</span></span>
              <span class="tmark"></span>
              <code class="code"><CodeText tokens={null} text={row.cell.text} hl={row.cell.hl} /></code>
            </div>
          {/each}
        </div>
      {/if}
    </section>
  {:else}
    <p class="muted small change-empty">No text changes (binary file, or only its mode changed).</p>
  {/each}
</div>

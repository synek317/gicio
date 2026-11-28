<script lang="ts">
  import CodeText from './CodeText.svelte';
  import { openLocation } from '../lsp';
  import { previewColors } from '../preview-colors.svelte';
  import type { SourceLocation } from '../types';

  let { title, locs }: { title: string; locs: SourceLocation[] } = $props();

  const groups = $derived.by(() => {
    const m = new Map<string, SourceLocation[]>();
    for (const l of locs) m.set(l.repoPath ?? l.absPath, [...(m.get(l.repoPath ?? l.absPath) ?? []), l]);
    return [...m];
  });
</script>

<div class="refs-view">
  <header class="chunk-head"><h1>{title}</h1><span class="muted">{locs.length} result(s) in {groups.length} file(s)</span></header>
  {#each groups as [file, items]}
    <div class="file-block">
      <header class="file-head"><span class="path">{file}</span></header>
      {#each items as l}
        <button class="ref-row" onclick={() => openLocation(l)}>
          <span class="no">{l.line + 1}</span><code><CodeText tokens={previewColors.tokens(l.preview ?? '', file)} text={l.preview ?? ''} /></code>
        </button>
      {/each}
    </div>
  {/each}
</div>

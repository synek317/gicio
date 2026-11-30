<script lang="ts">
  import type { LocalChange } from '../types';

  /** The files changed in the review copy. */
  let { changes }: { changes: LocalChange[] } = $props();
</script>

<ul class="hand-back-files">
  {#each changes as c (c.path)}<li><span class="muted">{c.kind}</span> {c.oldPath ? `${c.oldPath} → ` : ''}{c.path}</li>{/each}
</ul>

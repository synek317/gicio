<script lang="ts">
  /** A tooltip to the left of a tab of the conversations strip: `rect` is the tab's box on screen. */
  import type { Snippet } from 'svelte';
  let { rect, children }: { rect: DOMRect; children: Snippet } = $props();
  const top = $derived(Math.max(8, Math.min(rect.top - 6, window.innerHeight - 160)));
  const right = $derived(window.innerWidth - rect.left + 8);
</script>

<div class="tab-tip" style:top="{top}px" style:right="{right}px" role="tooltip">{@render children()}</div>

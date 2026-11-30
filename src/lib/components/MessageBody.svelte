<script lang="ts">
  import { renderMarkdown } from '../markdown';
  import { app } from '../state.svelte';

  /** A message's rendered markdown. A long one stops at 12 lines and scrolls; on hover a button
   *  copies the whole message (its markdown source) to the clipboard. */
  let { body }: { body: string } = $props();
  let copied = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function copy(e: MouseEvent) {
    e.stopPropagation();
    try {
      await navigator.clipboard.writeText(body);
    } catch {
      app.toast('Could not copy the message to the clipboard.', 'error');
      return;
    }
    copied = true;
    clearTimeout(timer);
    timer = setTimeout(() => (copied = false), 1500);
  }
</script>

<div class="message-body">
  <div class="md">{@html renderMarkdown(body)}</div>
  <button class="small copy" class:copied onclick={copy} title="Copy the whole message">{copied ? 'Copied' : 'Copy'}</button>
</div>

<style>
  .message-body { position: relative; }
  .md { max-height: 12lh; overflow-y: auto; overscroll-behavior: contain; }
  .copy {
    position: absolute; top: 0; right: 12px;
    font-size: 11px; padding: 1px 6px;
    background: var(--bg); border-color: var(--border);
    opacity: 0; pointer-events: none; transition: opacity 0.12s;
  }
  .message-body:hover .copy, .copy:focus-visible, .copy.copied { opacity: 1; pointer-events: auto; }
</style>

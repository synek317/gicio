<script lang="ts">
  import { lspName } from '../lsp';
  import { app } from '../state.svelte';
  import ActivityLogButton from './ActivityLogButton.svelte';
  import ActivityPanel from './ActivityPanel.svelte';
  import NoticesButton from './NoticesButton.svelte';
  import ProgressBar from './ProgressBar.svelte';

  const p = $derived(app.overall);
  const lspText = $derived.by(() => {
    const l = app.lsp;
    if (l.state === 'indexing') return `${lspName()}: ${l.detail || 'indexing'}`;
    if (l.state === 'failed') return `${lspName()} failed: ${l.detail}`;
    if (l.state === 'off') return 'LSP off';
    if (l.state === 'missing') return `${lspName()}: not installed`;
    if (l.state === 'installing') return `${lspName()}: installing…`;
    return `${lspName()}: ${l.state}`;
  });
</script>

<footer class="statusbar">
  <ProgressBar {p} thin />
  <span>{p.accepted}/{p.total} lines accepted · {p.deferred} in To do · {p.pending} pending</span>
  <span class="spacer"></span>
  {#if app.snap?.planning}<span><span class="spinner"></span> planning</span>{/if}
  <ActivityPanel />
  {#if app.lsp.state === 'missing' || app.lsp.state === 'failed'}
    <button class="ghost small lsp {app.lsp.state}" title="{lspText} — click for options" onclick={() => (app.lspPrompt = 'open')}>{lspText}</button>
  {:else if app.lsp.state !== 'off'}
    <span class="lsp {app.lsp.state}" title={lspText}>{lspText}</span>
  {/if}
  <ActivityLogButton />
  <NoticesButton />
</footer>

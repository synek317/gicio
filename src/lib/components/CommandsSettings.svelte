<script lang="ts">
  import { defaultCommands } from '../default-commands';
  import type { ProjectCommand } from '../types';

  /** The reviewer's own commands (tests, linters): what each runs and when Tools offers it. */
  let { commands = $bindable() }: { commands: ProjectCommand[] } = $props();

  const add = () => (commands = [...commands, { name: '', run: '', touches: [] }]);
  const remove = (i: number) => (commands = commands.filter((_, j) => j !== i));
  /** Names used twice: only the first of them runs. */
  const twice = $derived(new Set(commands.map((c) => c.name.trim()).filter((n, i, all) => n && all.indexOf(n) !== i)));
</script>

<h3>Your commands</h3>
<p class="muted small">
  Offered in Tools and the command palette, and run in the repository's root. Every line of their output that names a file and line of the
  change (compiler and linter messages, failed tests, stack traces) becomes a finding in To do and next to the code; running a command again
  replaces its findings. For linters, pick a one-line output format, e.g. <code>eslint --format unix</code>.
</p>
<div class="commands">
  <span class="muted small">Name</span>
  <span class="muted small">Command</span>
  <span class="muted small" title="Offered only when the change touches a matching file; always when empty">When the change touches</span>
  <span></span>
  {#each commands as c, i (i)}
    <input bind:value={c.name} placeholder="e.g. unit tests" class:bad={twice.has(c.name.trim())} title={twice.has(c.name.trim()) ? 'Another command has this name; only the first runs' : ''} />
    <input class="mono" bind:value={c.run} placeholder="e.g. cargo test" />
    <input class="mono" value={c.touches.join(', ')} oninput={(e) => (c.touches = e.currentTarget.value.split(/\s*,\s*/))} placeholder="any file" title="Globs separated by commas; without / they match the file name anywhere" />
    <button class="small ghost" onclick={() => remove(i)} title="Remove this command" aria-label="Remove">✕</button>
  {/each}
</div>
<div class="row">
  <button class="small" onclick={add}>Add command</button>
  <button class="small ghost" onclick={() => (commands = defaultCommands())} title="cargo test, dotnet test, npm test, pytest, go test">Reset to presets</button>
</div>

<style>
  .commands { display: grid; grid-template-columns: 9rem 1fr 12rem auto; gap: 4px 6px; align-items: center; }
  .commands input { min-width: 0; }
  .bad { border-color: var(--danger, #c33); }
</style>

<script lang="ts">
  import { startOver } from '../actions';
  import { settings } from '../app-settings.svelte';
  import { currentFilePath } from '../current-file';
  import { prettyCombo } from '../keymap';
  import { togglePalette } from '../palette.svelte';
  import { offeredCommands, runProjectCommand } from '../project-commands';
  import { touchesCSharp, touchesRust } from '../project-tools';
  import { reviewWithAi, runTool } from '../review-actions';
  import { app } from '../state.svelte';
  import { stepLabel } from '../step-labels';

  /** The project's linters and formatters, the reviewer's own commands (tests), AI reviews, re-planning the steps, starting over, and the full command list. */
  let open = $state(false);
  const rust = $derived(touchesRust(app.snap!.files));
  const csharp = $derived(touchesCSharp(app.snap!.files));
  const commands = $derived(offeredCommands(app.snap!.files));
  /** Read when the menu opens: the file on screen changes while scrolling. */
  let file = $state<string | null>(null);
  /** The step on screen, if a step is shown. */
  const step = $derived(app.view?.kind === 'chunk' ? app.view.id : null);
  const stepNo = $derived(step ? stepLabel(app.snap!.chunks, step) : null);
  const paletteKey = $derived(prettyCombo(settings.value.keybindings.palette?.[0] ?? 'mod+k'));

  function toggle() {
    if (!open) file = currentFilePath();
    open = !open;
  }

  function act(f: () => void) {
    open = false;
    f();
  }
</script>

<div class="menu-anchor">
  <button onclick={toggle} title="Linters, formatters, your test and lint commands, AI reviews, re-planning the steps, starting over, all commands">Tools ▾</button>
  {#if open}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="menu-bg" onclick={() => (open = false)}></div>
    <div class="menu dropdown tools-menu">
      {#if rust}
        <button onclick={() => act(() => runTool('clippy'))}>cargo clippy (only check) <span class="muted">warnings go to To do</span></button>
        <button onclick={() => act(() => runTool('clippyFix'))}>cargo clippy and fix <span class="muted">clippy --fix</span></button>
        <button onclick={() => act(() => runTool('fmt'))}>cargo fmt</button>
      {/if}
      {#if csharp}
        {#if rust}<hr />{/if}
        <button onclick={() => act(() => runTool('dotnetBuild'))}>dotnet build (only check) <span class="muted">warnings go to To do</span></button>
        <button onclick={() => act(() => runTool('dotnetFormat'))}>dotnet format <span class="muted">fixes and formats</span></button>
      {/if}
      {#if !rust && !csharp}<span class="menu-note muted small">No Rust or C# in this change, so no cargo or dotnet tools.</span>{/if}
      <hr />
      {#each commands as c (c.name)}
        <button onclick={() => act(() => runProjectCommand(c.name))} title={`${c.run}\nWhat its output says about changed files goes to To do`}>{c.name} <span class="muted">→ findings</span></button>
      {/each}
      <button onclick={() => act(() => ((settings.tab = 'commands'), (settings.open = true)))} title="Your commands: tests, linters, anything whose output names files and lines">{commands.length ? 'Edit commands…' : 'Add a command… (tests, linters)'}</button>
      {#if app.aiOn}
        <hr />
        <button disabled={!step} onclick={() => act(() => step && reviewWithAi({ kind: 'chunk', id: step }))} title={step ? 'Let the AI review the step on screen' : 'No step on screen'}>AI review: this step <span class="muted">{stepNo ?? 'none on screen'}</span></button>
        <button disabled={!file} onclick={() => act(() => file && reviewWithAi({ kind: 'file', path: file }))} title={file ?? 'No changed file on screen'}>AI review: current file <span class="muted file-name">{file ? file.split('/').pop() : 'none on screen'}</span></button>
        <button onclick={() => act(() => reviewWithAi({ kind: 'all' }))} title="Let the AI look for bugs and problems in the whole change; findings appear next to the code and in To do">AI review: everything</button>
      {/if}
      <hr />
      <button disabled={app.snap!.planning} onclick={() => act(() => (app.replanOpen = true))} title="Split the change into steps again; accepted, later and pending lines and the conversations stay with their code">Re-plan steps… <span class="muted">keep marks and conversations</span></button>
      <button onclick={() => act(startOver)}>Start over… <span class="muted">discard marks and conversations</span></button>
      <hr />
      <button onclick={() => act(() => togglePalette(false))}>All commands… <kbd>{paletteKey}</kbd></button>
    </div>
  {/if}
</div>

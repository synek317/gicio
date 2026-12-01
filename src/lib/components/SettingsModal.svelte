<script lang="ts">
  import { untrack } from 'svelte';
  import { DEFAULT_SKIP, settings, type AppSettings, type SettingsTab } from '../app-settings.svelte';
  import { cleanCommands } from '../project-commands';
  import { app } from '../state.svelte';
  import { theme } from '../themes/theme.svelte';
  import CommandsSettings from './CommandsSettings.svelte';
  import ShortcutEditor from './ShortcutEditor.svelte';
  import ThemePicker from './ThemePicker.svelte';

  /** Every change is saved on its own (shortly after the last keystroke), so there is nothing to
   *  confirm or cancel: the modal only closes. */
  const SAVE_DELAY_MS = 400;

  let draft = $state<AppSettings>($state.snapshot(settings.value) as AppSettings);
  let tab = $state<SettingsTab>(settings.tab ?? 'ai');
  let pending: ReturnType<typeof setTimeout> | null = null;

  /** The draft as it is stored: blank skip patterns and unfinished commands left out. */
  function cleaned(): AppSettings {
    const s = $state.snapshot(draft) as AppSettings;
    return { ...s, skipPatterns: s.skipPatterns.map((p) => p.trim()).filter(Boolean), commands: cleanCommands(s.commands) };
  }

  function saveNow() {
    if (pending) clearTimeout(pending);
    pending = null;
    settings.save(cleaned()).catch((e) => app.fail(e, { prefix: 'Settings not saved', retry: saveNow }));
  }

  // Any change to the draft is saved after a short pause; the first run is the opened state.
  let first = true;
  $effect(() => {
    JSON.stringify(draft);
    if (first) return void (first = false);
    untrack(() => {
      if (pending) clearTimeout(pending);
      pending = setTimeout(saveNow, SAVE_DELAY_MS);
    });
  });

  // The theme being picked shows right away, before it is saved.
  $effect(() => {
    theme.preview = draft.prefs.theme;
    return () => (theme.preview = null);
  });

  function close() {
    if (pending) saveNow();
    settings.open = false;
    settings.tab = null;
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && !settings.capturing && close()} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="modal-bg" onclick={close}>
  <div class="modal settings" onclick={(e) => e.stopPropagation()}>
    <header class="row">
      <h2>Settings</h2>
      <span class="spacer"></span>
      <nav class="seg">
        <button class:active={tab === 'ai'} onclick={() => (tab = 'ai')}>AI</button>
        <button class:active={tab === 'prefs'} onclick={() => (tab = 'prefs')}>Preferences</button>
        <button class:active={tab === 'commands'} onclick={() => (tab = 'commands')}>Commands</button>
        <button class:active={tab === 'look'} onclick={() => (tab = 'look')}>Appearance</button>
        <button class:active={tab === 'keys'} onclick={() => (tab = 'keys')}>Shortcuts</button>
      </nav>
      <button class="ghost" onclick={close} title="Close (Esc); changes are saved as you make them" aria-label="Close">✕</button>
    </header>

    <div class="settings-body">
      {#if tab === 'ai'}
        <h3>Files not worth an AI review</h3>
        <label class="toggle"><input type="checkbox" bind:checked={draft.skipLowValue} /> Leave lock files and generated code out of AI planning, AI reviews and summaries</label>
        {#if draft.skipLowValue}
          <p class="muted small">One pattern per line. Without a <code>/</code> it matches the file name anywhere. These files still get reviewed by you; planning puts them in a last step of their own.</p>
          <textarea rows="5" class="mono" value={draft.skipPatterns.join('\n')} oninput={(e) => (draft.skipPatterns = e.currentTarget.value.split('\n'))}></textarea>
          <button class="small ghost" onclick={() => (draft.skipPatterns = [...DEFAULT_SKIP])}>Reset to defaults</button>
        {/if}
        <h3>Your instructions for the AI</h3>
        <p class="muted small">Added to every prompt (planning, answers, to-dos, chat, summaries), on top of the project's CLAUDE.md / AGENTS.md etc.</p>
        <textarea rows="7" bind:value={draft.aiInstructions} placeholder="e.g. Prefer newtypes over raw strings. Point out missing tests. Never suggest unwrap() in library code."></textarea>
      {:else if tab === 'prefs'}
        <h3>Reviewing</h3>
        <div class="prefs">
          <label class="toggle"><input type="checkbox" bind:checked={draft.prefs.autoAdvance} /> After “Accept step”, go to the next step automatically</label>
          <label><span>When only blank or bracket-only lines (<code>{'}'}</code>, <code>{'{'}</code>, <code>{'});'}</code>) are left unaccepted in a file</span>
            <select bind:value={draft.prefs.blankLines}>
              <option value="ask">Ask whether to accept the whole file</option>
              <option value="accept">Accept them automatically</option>
              <option value="never">Do nothing</option>
            </select>
          </label>
          <label>After a rename, lines you had already accepted
            <select bind:value={draft.prefs.renameAccepted}>
              <option value="ask">Ask each time</option>
              <option value="keep">Stay accepted</option>
              <option value="review">Need another look</option>
            </select>
          </label>
          <label class="toggle"><input type="checkbox" bind:checked={draft.prefs.notesExpanded} /> Show AI notes (?) expanded</label>
          <label class="toggle"><input type="checkbox" bind:checked={draft.prefs.confirmStartOver} /> Ask before “Start over”</label>
          <label class="toggle"><input type="checkbox" bind:checked={draft.prefs.offerLspInstall} /> Offer to install a missing language server (rust-analyzer, csharp-ls)</label>
          <label class="toggle" title="Off: a comment stays in gicio until you post it with Post to PR / MR on the message. Either way it also waits in To do until resolved."><input type="checkbox" bind:checked={draft.prefs.autoPostComments} /> Reviewing a pull or merge request: post each comment you leave to it right away</label>
          <label class="toggle"><input type="checkbox" bind:checked={draft.prefs.autoChecks} /> Run cargo clippy / dotnet build in the background when a review opens (warnings go to To do)</label>
          <label>Language server hover delay (ms)
            <input type="number" min="100" max="3000" step="50" bind:value={draft.prefs.hoverDelayMs} />
          </label>
        </div>
      {:else if tab === 'commands'}
        <CommandsSettings bind:commands={draft.commands} />
      {:else if tab === 'look'}
        <h3>Theme</h3>
        <p class="muted small">Colours of the whole app, the code in the diff and the editors included. Also in the command palette (⌘K, “Theme”).</p>
        <ThemePicker bind:value={draft.prefs.theme} />
      {:else}
        <ShortcutEditor bind:keys={draft.keybindings} />
      {/if}
    </div>

  </div>
</div>

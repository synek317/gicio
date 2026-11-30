<script lang="ts">
  import type { BackendForm } from '../backend-form';
  import { api } from '../api';
  import type { BackendKind } from '../types';
  import AiPicker from './AiPicker.svelte';
  import LanguagePicker from './LanguagePicker.svelte';

  let { form = $bindable() }: { form: BackendForm } = $props();

  /** Known models, for when the CLI says nothing; whatever the installed CLI names comes first. */
  const MODELS: Record<Exclude<BackendKind, 'none'>, string[]> = {
    claude: ['fable', 'opus', 'sonnet', 'haiku'],
    codex: ['gpt-6.1-sol', 'gpt-6-astra', 'gpt-6.1-terra', 'gpt-6-sol', 'gpt-6-luna', 'gpt-5.6-sol', 'gpt-5.6-terra', 'gpt-5.6-luna'],
    copilot: ['auto', 'claude-sonnet-5.5', 'claude-opus-5.5', 'gpt-6.1-sol', 'gpt-5.6-sol'],
    custom: [],
  };
  let detected = $state<Partial<Record<BackendKind, string[]>>>({});
  $effect(() => {
    const kind = form.kind;
    if (kind === 'custom' || kind === 'none' || detected[kind]) return;
    api.aiModels(kind).then((m) => (detected = { ...detected, [kind]: m })).catch(() => {});
  });
  // Codex (the list for the account) and Copilot (the list in its settings help) give every model
  // they accept, so models they dropped must not linger; the help of Claude only names examples.
  const FULL_LIST: BackendKind[] = ['codex', 'copilot'];
  const models = $derived.by(() => {
    if (form.kind === 'none') return [];
    const found = detected[form.kind] ?? [];
    if (FULL_LIST.includes(form.kind) && found.length) return found;
    return [...new Set([...found, ...MODELS[form.kind]])];
  });

  /** How to get each CLI; they sign in with your own account (Codex: your ChatGPT plan). */
  const INSTALL: Record<string, { cmd: string; login: string }> = {
    claude: { cmd: 'npm install -g @anthropic-ai/claude-code', login: 'then run `claude` once and log in' },
    codex: { cmd: 'npm install -g @openai/codex', login: 'then `codex login` and choose “Sign in with ChatGPT” (or install the ChatGPT desktop app: gicio uses the Codex inside it automatically)' },
    copilot: { cmd: 'npm install -g @github/copilot', login: 'then run `copilot` once and log in with GitHub (or install the GitHub Copilot desktop app: gicio uses the CLI it downloads)' },
  };
  let installed = $state<Record<string, boolean> | null>(null);
  api.aiTools().then((t) => (installed = t)).catch(() => {});
  const missing = $derived(installed && form.kind in INSTALL && installed[form.kind] === false ? INSTALL[form.kind] : null);
</script>

<div class="ai-row">
  <AiPicker bind:form {models} {installed} />
  {#if form.kind !== 'none'}<LanguagePicker bind:value={form.language} />{/if}
</div>
{#if missing}
  <div class="tool-missing">
    <strong>{form.kind}</strong> is not installed. gicio runs the AI through its command-line tool, signed in with your own account. Install it with
    <code>{missing.cmd}</code>, {missing.login}. If it is installed somewhere unusual, set <code>GICIO_{form.kind.toUpperCase()}_BIN</code>.
  </div>
{/if}

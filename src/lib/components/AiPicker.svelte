<script lang="ts">
  import { effortApplies, type BackendForm } from '../backend-form';
  import type { PickerOption } from '../picker';
  import type { BackendKind, Effort } from '../types';
  import PickerColumn from './PickerColumn.svelte';
  import PickerField from './PickerField.svelte';

  /** CLI, model and reasoning in one field; it opens the three as columns side by side, each picked
   *  on its own. Another CLI clears the model, since every CLI names its models differently. */
  let { form = $bindable(), models, installed }: { form: BackendForm; models: string[]; installed: Record<string, boolean> | null } = $props();

  const KINDS: { kind: BackendKind; label: string; command: string }[] = [
    { kind: 'claude', label: 'Claude Code', command: 'claude -p' },
    { kind: 'codex', label: 'OpenAI Codex / ChatGPT', command: 'codex exec' },
    { kind: 'copilot', label: 'GitHub Copilot CLI', command: 'copilot -p' },
    { kind: 'custom', label: 'Custom command', command: 'prompt on stdin' },
    { kind: 'none', label: 'No AI', command: '' },
  ];
  const EFFORTS: Effort[] = ['low', 'medium', 'high', 'xhigh', 'max'];

  const label = $derived(KINDS.find((k) => k.kind === form.kind)!.label);
  const custom = $derived(form.kind === 'custom');
  const none = $derived(form.kind === 'none');
  const kinds = $derived<PickerOption[]>(KINDS.map((k) => ({ value: k.kind, label: k.label, badge: installed && k.kind !== 'custom' && k.kind !== 'none' && installed[k.kind] === false ? 'not installed' : undefined })));
  const modelOptions = $derived<PickerOption[]>([{ value: '', label: 'CLI default' }, ...models.map((m) => ({ value: m, label: m }))]);
  const effortOptions: PickerOption[] = [{ value: '', label: 'CLI default' }, ...EFFORTS.map((e) => ({ value: e, label: e }))];
  const reasoning = $derived(effortApplies(form.kind, form.model));
  const detail = $derived(none ? 'you review on your own, AI features are off' : custom ? form.command.trim() || 'no command yet' : `${form.model.trim() || 'default model'}${reasoning ? ` · ${form.effort || 'default reasoning'}` : ''}`);

  function pickKind(kind: string) {
    if (kind === form.kind) return;
    form.kind = kind as BackendKind;
    form.model = '';
  }
</script>

<PickerField title="{label} · {detail}" wide>
  {#snippet summary()}<strong>{label}</strong> · {detail}{/snippet}
  {#snippet panel()}
    <PickerColumn heading="CLI" options={kinds} value={form.kind} pick={pickKind} />
    {#if none}
      <PickerColumn heading="Without an AI" options={[]} value="" pick={() => {}} note="You review on your own: discussions hold your own comments, and planning steps, the description check, AI reviews and fixes are off. Everything else works as usual." />
    {:else if custom}
      <PickerColumn heading="Command" options={[]} value={form.command} pick={(v) => (form.command = v)} note="Any command that reads the prompt on stdin and prints the answer." other="ollama run qwen3-coder" />
      <PickerColumn heading="Reasoning" options={[]} value="" pick={() => {}} note="Not supported for custom commands." />
    {:else}
      <PickerColumn heading="Model" options={modelOptions} value={form.model} pick={(v) => (form.model = v)} other="other model…" />
      {#if reasoning}
        <PickerColumn heading="Reasoning" options={effortOptions} value={form.effort} pick={(v) => (form.effort = v as Effort | '')} />
      {:else}
        <PickerColumn heading="Reasoning" options={[]} value="" pick={() => {}} note="With the auto model, Copilot picks the reasoning itself." />
      {/if}
    {/if}
  {/snippet}
</PickerField>

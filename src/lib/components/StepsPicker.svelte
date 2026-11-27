<script lang="ts">
  import { settings } from '../app-settings.svelte';
  import type { BackendForm } from '../backend-form';
  import { FILE_SPLITS } from '../file-split';
  import type { PickerOption } from '../picker';
  import { DEFAULT_STEP_COUNT, MAX_STEP_WISH, STEP_PRESETS } from '../step-count';
  import type { FileSplit, StepCount } from '../types';
  import PickerColumn from './PickerColumn.svelte';
  import PickerField from './PickerField.svelte';

  /** How the review is split, in one field like the AI one: steps planned by the AI (of a size, or as
   *  the reviewer describes them), or file by file (alone or grouped by directory or library) with the
   *  AI still there for questions and work, or without any AI. Picking turns the AI on or off. */
  let { order = $bindable(), steps = $bindable(), split = $bindable(), form = $bindable() }: { order: 'ai' | 'files'; steps: StepCount; split: FileSplit; form: BackendForm } = $props();

  const noAi = $derived(form.kind === 'none');
  /** The AI to come back to after No AI. */
  const fallback = settings.value.defaultBackend.kind === 'none' ? 'claude' : settings.value.defaultBackend.kind;
  let lastAi = $state<BackendForm>(form.kind === 'none' ? { ...form, kind: fallback } : { ...form });
  $effect(() => {
    if (form.kind !== 'none') lastAi = $state.snapshot(form);
  });

  function useAi(on: boolean) {
    if (on && noAi) form = { ...lastAi, language: form.language };
    if (!on && !noAi) form = { ...form, kind: 'none' };
  }

  const aiOptions: PickerOption[] = STEP_PRESETS.map((p) => ({ value: p.kind, label: p.label, hint: p.hint }));
  const fileOptions: PickerOption[] = FILE_SPLITS.map((s) => ({ value: s.id, label: s.label, hint: s.hint }));
  /** A custom wish is not among the options, so it shows up in the column's free field. */
  const aiValue = $derived(order !== 'ai' ? '' : steps.kind === 'custom' ? steps.wish : steps.kind);
  const kind = $derived(order === 'ai' ? 'Planned by AI' : noAi ? 'File by file · No AI' : 'File by file · with AI');
  const detail = $derived.by(() => {
    if (order === 'files') return FILE_SPLITS.find((s) => s.id === split)?.label ?? split;
    if (steps.kind === 'custom') return steps.wish.trim() ? `“${steps.wish.trim()}”` : 'describe the steps…';
    const kind = steps.kind;
    return STEP_PRESETS.find((p) => p.kind === kind)?.label ?? kind;
  });

  function pickPlanned(value: string) {
    useAi(true);
    order = 'ai';
    const preset = STEP_PRESETS.find((p) => p.kind === value);
    steps = preset ? { kind: preset.kind } : value.trim() ? { kind: 'custom', wish: value.slice(0, MAX_STEP_WISH) } : DEFAULT_STEP_COUNT;
  }

  function pickFiles(withAi: boolean, value: string) {
    useAi(withAi);
    order = 'files';
    split = value as FileSplit;
  }
</script>

<PickerField title="{kind} · {detail}">
  {#snippet summary()}<strong>{kind}</strong> · {detail}{/snippet}
  {#snippet panel()}
    <PickerColumn heading="Planned by AI" options={aiOptions} value={aiValue} pick={pickPlanned} other="own words, e.g. 10 steps" />
    <PickerColumn heading="File by file · with AI" options={fileOptions} value={order === 'files' && !noAi ? split : ''} pick={(v) => pickFiles(true, v)} />
    <PickerColumn heading="File by file · No AI" options={fileOptions} value={order === 'files' && noAi ? split : ''} pick={(v) => pickFiles(false, v)} />
  {/snippet}
</PickerField>

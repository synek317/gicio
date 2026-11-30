<script lang="ts">
  import { FILE_SPLITS } from '../file-split';
  import type { PickerOption } from '../picker';
  import { DEFAULT_STEP_COUNT, MAX_STEP_WISH, STEP_PRESETS } from '../step-count';
  import type { FileSplit, StepCount } from '../types';
  import PickerColumn from './PickerColumn.svelte';
  import PickerField from './PickerField.svelte';

  /** How the review is split, in one field like the AI one: steps planned by the AI (of a size, or as
   *  the reviewer describes them), or file by file (alone or grouped by directory or library). Whether
   *  there is an AI at all is chosen only in the AI field; without one, planning is not offered. */
  let { order = $bindable(), steps = $bindable(), split = $bindable(), noAi = false }: { order: 'ai' | 'files'; steps: StepCount; split: FileSplit; noAi?: boolean } = $props();

  const aiOptions: PickerOption[] = STEP_PRESETS.map((p) => ({ value: p.kind, label: p.label, hint: p.hint }));
  const fileOptions: PickerOption[] = FILE_SPLITS.map((s) => ({ value: s.id, label: s.label, hint: s.hint }));
  /** A custom wish is not among the options, so it shows up in the column's free field. */
  const aiValue = $derived(order !== 'ai' ? '' : steps.kind === 'custom' ? steps.wish : steps.kind);
  const kind = $derived(order === 'ai' ? 'Planned by AI' : 'File by file');
  const detail = $derived.by(() => {
    if (order === 'files') return FILE_SPLITS.find((s) => s.id === split)?.label ?? split;
    if (steps.kind === 'custom') return steps.wish.trim() ? `“${steps.wish.trim()}”` : 'describe the steps…';
    const kind = steps.kind;
    return STEP_PRESETS.find((p) => p.kind === kind)?.label ?? kind;
  });

  function pickPlanned(value: string) {
    order = 'ai';
    const preset = STEP_PRESETS.find((p) => p.kind === value);
    steps = preset ? { kind: preset.kind } : value.trim() ? { kind: 'custom', wish: value.slice(0, MAX_STEP_WISH) } : DEFAULT_STEP_COUNT;
  }

  function pickFiles(value: string) {
    order = 'files';
    split = value as FileSplit;
  }
</script>

<PickerField title="{kind} · {detail}">
  {#snippet summary()}<strong>{kind}</strong> · {detail}{/snippet}
  {#snippet panel()}
    {#if noAi}
      <PickerColumn heading="Planned by AI" options={[]} value="" pick={() => {}} note="Needs an AI: choose one in the AI field." />
    {:else}
      <PickerColumn heading="Planned by AI" options={aiOptions} value={aiValue} pick={pickPlanned} other="own words, e.g. 10 steps" />
    {/if}
    <PickerColumn heading="File by file" options={fileOptions} value={order === 'files' ? split : ''} pick={pickFiles} />
  {/snippet}
</PickerField>

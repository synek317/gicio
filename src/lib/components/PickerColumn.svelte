<script lang="ts">
  import type { PickerOption } from '../picker';

  /** One column of a PickerField panel: a heading, options to click and optionally a field for any
   *  other value. A value that is not among the options shows up in that field. */

  let {
    heading,
    options,
    value,
    pick,
    other = null,
    note = '',
  }: {
    heading: string;
    options: PickerOption[];
    value: string;
    pick: (value: string) => void;
    /** Placeholder of the free-text field; no field without it. */
    other?: string | null;
    /** Shown instead of the options, e.g. when the column does not apply. */
    note?: string;
  } = $props();

  const known = $derived(options.some((o) => o.value === value));
</script>

<div class="picker-col" role="listbox" aria-label={heading}>
  <div class="picker-head">{heading}</div>
  {#if note}
    <p class="picker-note">{note}</p>
  {:else}
    {#each options as o (o.value)}
      <button class="picker-opt" class:current={o.value === value} role="option" aria-selected={o.value === value} title={o.hint} onclick={() => pick(o.value)}>
        <span class="picker-tick">{o.value === value ? '✓' : ''}</span><span class="picker-label">{o.label}</span>{#if o.badge}<span class="picker-badge">{o.badge}</span>{/if}
      </button>
    {/each}
  {/if}
  {#if other !== null}
    <input class="picker-free" class:current={!known && !!value} spellcheck="false" placeholder={other} value={known ? '' : value} oninput={(e) => pick(e.currentTarget.value)} />
  {/if}
</div>

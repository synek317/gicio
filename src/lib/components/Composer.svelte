<script lang="ts">
  import { commentKey, isMac } from '../platform';
  import { app } from '../state.svelte';
  import type { SendMode } from '../types';
  import EditHint from './EditHint.svelte';

  /** A text box to write in a conversation: the one of the conversations panel, and the one next to
   *  the selected lines. ↵ sends (`start` names it: the AI answers now), ⌘↵ / Ctrl↵ leaves a comment
   *  the AI does not answer now (it waits in To do; without AI that is all ↵ does), ⇧↵ starts a new line. `body` is what is typed, kept while the box changes where
   *  it writes to. `compact` starts as one line and shows the buttons once typed into. Bumping `focus`
   *  puts the cursor in it. */
  let {
    send,
    body = $bindable(''),
    allowEdits = $bindable(true),
    placeholder,
    busy = null,
    focus = 0,
    compact = false,
    start = 'Send',
  }: {
    send: (mode: SendMode, text: string, allowEdits: boolean) => Promise<unknown> | void;
    body?: string;
    allowEdits?: boolean;
    placeholder: string;
    /** Why nothing can be sent now (the AI is still answering here), or null. It only disables the
     *  buttons (shown as their tooltip): the conversation itself shows that the AI is working. */
    busy?: string | null;
    focus?: number;
    compact?: boolean;
    /** What ↵ does with AI: "Start discussion" for a new one, "Send" for a reply. */
    start?: string;
  } = $props();

  let sending = $state(false);
  let input: HTMLTextAreaElement | undefined = $state();
  const disabled = $derived(sending || !!busy);
  const open = $derived(!compact || !!body.trim());

  $effect(() => {
    if (focus) input?.focus();
  });

  async function submit(mode: SendMode) {
    if (!body.trim() || disabled) return;
    sending = true;
    const text = body;
    body = '';
    try {
      await send(mode, text, allowEdits);
    } finally {
      sending = false;
    }
  }

  function key(e: KeyboardEvent) {
    if (e.key !== 'Enter' || e.shiftKey || e.altKey || e.isComposing) return;
    e.preventDefault();
    e.stopPropagation();
    const mod = isMac ? e.metaKey : e.ctrlKey;
    submit(app.aiOn && !mod ? 'ask' : 'note');
  }
</script>

<textarea bind:this={input} bind:value={body} onkeydown={key} rows={open ? 3 : 1} {placeholder}></textarea>
{#if open}<div class="send-row">
  {#if app.aiOn}<EditHint bind:checked={allowEdits} />{/if}
  <span class="spacer"></span>
  {#if app.aiOn}
    <button class="ghost small send-comment" onclick={() => submit('note')} {disabled} title={busy ?? 'The AI does not answer now: it waits in To do, where the AI can answer all such comments at once'}>Leave comment <kbd>{commentKey}</kbd></button>
    <button class="primary small" onclick={() => submit('ask')} {disabled} title={busy ?? 'The AI answers now (⇧↵ starts a new line)'}>{start} <kbd>↵</kbd></button>
  {:else}
    <button class="primary small" onclick={() => submit('note')} {disabled} title={busy ?? 'It waits in To do until resolved (⇧↵ starts a new line)'}>Leave comment <kbd>↵</kbd></button>
  {/if}
</div>{/if}

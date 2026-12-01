<script lang="ts">
  import { settings } from '../app-settings.svelte';
  import { autoPostsComments } from '../auto-post-comment';
  import { isMac } from '../platform';
  import { requestKind } from '../request-kind';
  import { app } from '../state.svelte';
  import type { SendMode } from '../types';
  import AiEditToggle from './AiEditToggle.svelte';
  import SendButton from './SendButton.svelte';

  /** A text box to write in a discussion: the one of the discussions panel, and the one next to the
   *  selected lines. With AI, ↵ sends the way on the send button (start a discussion the AI answers
   *  now, named by `start`, or leave a comment it answers later from To do) and ⌘↵ / Ctrl↵ the other
   *  way; without AI both leave a comment. ⇧↵ starts a new line. Under it, one line: whether the AI
   *  may edit code, and the send button. `body` is what is typed, kept while the box changes where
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
    start = 'Reply',
  }: {
    send: (mode: SendMode, text: string, allowEdits: boolean) => Promise<unknown> | void;
    body?: string;
    allowEdits?: boolean;
    placeholder: string;
    /** Why nothing can be sent now (the AI is still answering here), or null. It only disables the
     *  buttons (shown as their tooltip): the discussion itself shows that the AI is working. */
    busy?: string | null;
    focus?: number;
    compact?: boolean;
    /** The name of the way the AI answers now: "Start discussion" for a new one, "Reply" in one. */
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
    const other = isMac ? e.metaKey : e.ctrlKey;
    const main = settings.value.prefs.sendMode;
    submit(!app.aiOn ? 'note' : other ? (main === 'ask' ? 'note' : 'ask') : main);
  }
</script>

<textarea bind:this={input} bind:value={body} onkeydown={key} rows={open ? 3 : 1} {placeholder}></textarea>
{#if open}<div class="send-row">
  {#if app.aiOn}
    <AiEditToggle bind:checked={allowEdits} />
    <span class="spacer"></span>
    <SendButton {start} {disabled} {busy} {submit} />
  {:else}
    <span class="spacer"></span>
    <button class="primary small" onclick={() => submit('note')} {disabled} title={busy ?? `${autoPostsComments() ? `Posted to the ${requestKind()} right away; it` : 'It'} waits in To do until resolved (⇧↵ starts a new line)`}>Leave comment <kbd>↵</kbd></button>
  {/if}
</div>{/if}

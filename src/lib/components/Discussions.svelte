<script lang="ts">
  import { tick } from 'svelte';
  import { discussionTarget } from '../discussion-target';
  import { panelVisible } from '../panels.svelte';
  import { app } from '../state.svelte';
  import { anchorWhere } from '../discussion-where';
  import { stepLabel } from '../step-labels';
  import DiscussionTabs from './DiscussionTabs.svelte';
  import NewDiscussion from './NewDiscussion.svelte';
  import PanelComposer from './PanelComposer.svelte';
  import DiscussionView from './DiscussionView.svelte';
  import WholeChange from './WholeChange.svelte';

  /** The discussions panel: a strip of small tabs (one per discussion), the one picked, and under
   *  it the one box to write in, which writes to it. */
  const target = $derived(discussionTarget());

  /** Where a new discussion goes, for the + tab and the box. */
  const newPlace = $derived.by((): { label: string; about: string } => {
    if (target.kind !== 'new') return { label: '', about: '' };
    const a = target.anchor;
    if (a) return { label: anchorWhere(a), about: 'these lines' };
    if (target.chunk) return { label: `Step ${stepLabel(app.snap?.chunks ?? [], target.chunk) ?? ''}`, about: 'this step' };
    return { label: 'the whole change', about: 'the change as a whole' };
  });

  // The newest message sits right above the box: keep it in view when the discussion changes or grows.
  let body: HTMLElement | undefined = $state();
  $effect(() => {
    void (target.kind === 'discussion' ? `${target.discussion.id}:${target.discussion.messages.length}:${target.discussion.busy}` : target.kind);
    void panelVisible('right');
    void app.snap?.chat.length;
    tick().then(() => body?.scrollTo({ top: body.scrollHeight }));
  });
</script>

<div class="discussions">
  <DiscussionTabs />
  <div class="conv-main">
    <div class="discussions-body" bind:this={body}>
      {#if target.kind === 'discussion'}
        <DiscussionView discussion={target.discussion} />
      {:else if target.kind === 'whole'}
        <WholeChange />
      {:else}
        <NewDiscussion label={newPlace.label} about={newPlace.about} />
      {/if}
    </div>
    <PanelComposer {target} />
  </div>
</div>

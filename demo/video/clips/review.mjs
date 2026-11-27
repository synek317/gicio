// README clip 1: a big AI-written change becomes a review plan, and steps get accepted quickly.
import { fillStart } from './prepare.mjs';
import { ui } from './ui.mjs';

export const review = {
  name: 'review',
  project: 'shelf',
  title: 'From a big change to a review plan',
  prepare: fillStart,
  goal: 'Show how gicio turns a big change written by an AI agent into a plan of small review steps, and how quickly a step gets accepted.',
  beats: [
    'The start screen is filled in. Caption "A 340-line change by an AI agent" with detail "gicio plans how to review it", then click Start review.',
    'Caption "Steps grouped by feature" with detail "they stream in while the AI plans". Rest the pointer on the step list and wait until the planning message is gone.',
    'Open the step about the Tag type. Caption "Notes where something deserves a look" and open the AI note (the ? next to a line); pause about 2 s so it can be read.',
    'Caption "Accept a whole item at once…" and click the item chip "✓ struct Tag".',
    'Caption "…or the rest of the step" and click Accept step. End on the next step, with the first one marked done.',
  ],
  async shoot(d) {
    const { button, step } = ui(d.page);
    await d.caption('A 340-line change by an AI agent', 'gicio plans how to review it');
    await d.click(button('Start review'), { after: 300 });
    await d.caption('Steps grouped by feature', 'they stream in while the AI plans');
    await d.point(d.page.locator('.sidebar'), { x: 0.6, y: 0.35 });
    await d.page.waitForFunction(() => !document.querySelector('.planning'), null, { timeout: 60000 });
    await d.click(step('Tag type'), { after: 700 });
    await d.caption('Notes where something deserves a look');
    await d.click(d.page.locator('.note-dot').first(), { after: 2000 });
    await d.caption('Accept a whole item at once…');
    await d.click(d.page.locator('.item-chip', { hasText: 'struct Tag' }).first(), { after: 1300 });
    await d.caption('…or the rest of the step');
    await d.click(button('Accept step', d.page.locator('.step-actions')), { after: 1600 });
  },
};

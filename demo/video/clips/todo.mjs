// README clip 3 (C#): everything still open in one list, handed to the AI, its fix reviewed.
import { checkDescription, openReview } from './prepare.mjs';
import { ui } from './ui.mjs';

export const todo = {
  name: 'todo',
  project: 'warehouse',
  title: 'Nothing slips through',
  async prepare(d) {
    await openReview(d);
    await checkDescription(d);
  },
  goal: 'Show that nothing slips through: To do collects everything still open (compiler warnings, what the description still needs), the AI can take the findings on, and its fix comes back to be reviewed.',
  beats: [
    'Caption "To do: everything still open, in one place" with detail "dotnet build warnings, what the description still needs". Open the To do step (last in the step list) and pause about 1.5 s.',
    'Click the Findings filter. Rest the pointer on the CS8602 finding about DiscountPolicy.cs for about 1.5 s.',
    'Caption "Hand them to the AI" and click "Let the AI handle them". Wait until the "AI changes" filter appears.',
    'Caption "Its fix comes back to you" with detail "to review like the rest". Click the AI changes filter, click Show changes on the change, pause about 1.5 s, then click ✓ Accept.',
  ],
  async shoot(d) {
    const { button, todoFilter } = ui(d.page);
    await d.caption('To do: everything still open, in one place', 'dotnet build warnings, what the description still needs');
    await d.click(d.page.locator('.later-step'), { after: 1500 });
    await d.click(todoFilter('Findings'), { after: 500 });
    await d.point(d.page.locator('.todo-item', { hasText: 'CS8602' }).first(), { x: 0.4, y: 0.3 });
    await d.wait(1400);
    await d.caption('Hand them to the AI');
    await d.click(button('Let the AI handle', d.page.locator('.todo-list')), { after: 300 });
    await todoFilter('AI changes').waitFor({ timeout: 30000 });
    await d.caption('Its fix comes back to you', 'to review like the rest');
    await d.click(todoFilter('AI changes'), { after: 600 });
    await d.click(button('Show changes', d.page.locator('.todo-change')), { after: 1600 });
    await d.click(button('✓ Accept', d.page.locator('.head-actions')), { after: 1500 });
  },
};

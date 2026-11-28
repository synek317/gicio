// README video 2 (C#): nothing slips through. Compiler warnings next to the code, the change checked
// against its description, everything still open in To do, the findings handed to the AI and its fix
// reviewed.
import { openReview } from './prepare.mjs';
import { ui } from './ui.mjs';

export const todo = {
  name: 'todo',
  project: 'warehouse',
  title: 'Nothing slips through',
  seconds: 34,
  async prepare(d) {
    await openReview(d);
    await d.click(ui(d.page).step('Discounts and coupons'));
  },
  goal: 'Show that nothing slips through: compiler warnings appear next to the code, the change is checked against what it was supposed to do, everything still open collects in To do, and the AI takes the findings on and its fix comes back to be reviewed.',
  beats: [
    'The step about discounts and coupons is open. Caption "dotnet build runs by itself" with detail "its warnings show next to the code", then open the finding (!) on the line with coupon.ToUpperInvariant() in DiscountPolicy.cs; pause about 1.5 s.',
    'Caption "Does the change do what was asked?". Open the Description tab and click "Check the change against the description"; wait until the counts (done, partly, missing) are there.',
    'Caption "Done, partly done, missing" with detail "coupons.csv is never read, the inventory is not thread-safe". Scroll the right panel down a little so the missing requirements show; pause about 2 s.',
    'Caption "To do: everything still open, in one place". Open the To do step (last in the step list); pause about 1.5 s.',
    'Caption "Hand the findings to the AI". Click the Findings filter, then "Let the AI handle them", and wait until the "AI changes" filter appears.',
    'Caption "Its fix comes back to you" with detail "to review like the rest". Click the AI changes filter, click Show changes on the change, pause about 1.5 s, then click ✓ Accept.',
  ],
  async shoot(d) {
    const { button, row, rightTab, todoFilter } = ui(d.page);
    await d.caption('dotnet build runs by itself', 'its warnings show next to the code');
    await d.click(row('src/Warehouse/Orders/DiscountPolicy.cs', 'coupon.ToUpperInvariant()').locator('.finding-dot'), { after: 1600 });
    await d.caption('Does the change do what was asked?');
    await d.click(rightTab('Description'), { after: 600 });
    await d.click(button('Check the change against the description'), { after: 300 });
    await d.page.locator('.threads .task-counts').waitFor({ timeout: 30000 });
    await d.caption('Done, partly done, missing', 'coupons.csv is never read, the inventory is not thread-safe');
    await d.point(d.page.locator('.threads .task-panel'), { x: 0.5, y: 0.6 });
    await d.scroll(380);
    await d.wait(2000);
    await d.caption('To do: everything still open, in one place');
    await d.click(d.page.locator('.later-step'), { after: 1500 });
    await d.caption('Hand the findings to the AI');
    await d.click(todoFilter('Findings'), { after: 500 });
    await d.click(button('Let the AI handle', d.page.locator('.todo-list')), { after: 300 });
    await todoFilter('AI changes').waitFor({ timeout: 30000 });
    await d.caption('Its fix comes back to you', 'to review like the rest');
    await d.click(todoFilter('AI changes'), { after: 600 });
    await d.click(button('Show changes', d.page.locator('.todo-change')), { after: 1500 });
    await d.click(button('✓ Accept', d.page.locator('.head-actions')), { after: 1500 });
  },
};

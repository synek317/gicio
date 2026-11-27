// README clip 2: a question about selected lines, answered with a fix that is reviewed on its own.
import { openReview } from './prepare.mjs';
import { ui } from './ui.mjs';

export const ask = {
  name: 'ask',
  project: 'shelf',
  title: 'Asking about code',
  async prepare(d) {
    await openReview(d);
    await d.click(ui(d.page).step('Matching and ranking'));
  },
  goal: 'Show that you can ask the AI about any lines of the change, that it answers next to the code and can fix what it finds, and that its fix is reviewed on its own.',
  beats: [
    'The step with src/search.rs is open. Caption "Select lines and ask about them", then select the lines from "if results.len() > MAX_RESULTS" to "results.drain(" in src/search.rs.',
    'Type into the box next to the selection: "How many results does this keep when there are 25 matches?" Leave "AI may edit code" on and click Start conversation.',
    'Caption "The answer comes next to the code" with detail "“AI may edit code”: it fixes what it finds". Wait until the answer and its "Show changes" button are there; pause about 2 s so the answer can be read.',
    'Caption "Only what the AI changed, to keep or undo". Click Show changes, pause about 1.5 s, then click ✓ Accept.',
  ],
  async shoot(d) {
    const { gutter, selectionBox, button } = ui(d.page);
    await d.caption('Select lines and ask about them');
    await d.drag(gutter('src/search.rs', 'if results.len() > MAX_RESULTS'), gutter('src/search.rs', 'results.drain('));
    await d.click(selectionBox().locator('textarea'), { after: 150 });
    await d.type('How many results does this keep when there are 25 matches?', 18);
    await d.wait(400);
    await d.click(button('Start conversation', selectionBox()), { after: 300 });
    await d.caption('The answer comes next to the code', '“AI may edit code”: it fixes what it finds');
    await d.point(d.page.locator('.threads .msg.busy').first());
    await d.page.locator('.change-links').first().waitFor({ timeout: 30000 });
    await d.wait(2200);
    await d.caption('Only what the AI changed, to keep or undo');
    await d.click(button('Show changes', d.page.locator('.change-links')), { after: 1600 });
    await d.click(button('✓ Accept', d.page.locator('.head-actions')), { after: 1500 });
  },
};

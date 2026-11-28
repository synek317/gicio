// README video 1 (Rust): a whole review of a big AI-written change, from picking the AI to a change
// the AI made on request: planning, accepting lines, blocks, files and steps, code navigation, a
// rename followed by cargo fmt from the command palette, a question, work handed to the AI, and the
// panels hidden to focus on the code.
import { fillDescription } from './prepare.mjs';
import { ui } from './ui.mjs';

const SELECT_FROM = 'if results.len() > MAX_RESULTS';
const SELECT_TO = 'results.drain(';
const QUESTION = 'How many results does this keep when there are 25 matches?';
const REQUEST = 'Make the search ignore case, as the description asks.';

export const review = {
  name: 'review',
  project: 'shelf',
  title: 'Reviewing a big AI-written change',
  seconds: 105,
  prepare: fillDescription,
  goal: 'Show a whole review of a big change written by an AI agent: picking the AI and its effort, the plan of steps, accepting a line, a block, a file and a step, going to a definition and finding references, a rename followed by cargo fmt from the command palette, a question answered with a fix, work handed to the AI, and hiding the panels to focus on the code.',
  beats: [
    'Start screen (the description is filled in). Caption "Pick the AI, the model and the effort". Open the AI field, pick the model "opus" and the reasoning "high", press Escape.',
    'Caption "The AI plans the review" with detail "steps grouped by feature, streamed in as it plans". Click Start review, rest the pointer on the step list and wait until the planning message is gone.',
    'Open the step "Bookmarks carry tags…". Caption "Go to a definition…" and cmd_click the word Tag on the line "use crate::tag::Tag;" of src/bookmark.rs; pause about 1 s on the file that opens, then go back with the ← button in the top bar.',
    'Caption "…or find every use". Right-click the word Tag on the line "pub tags: Vec<Tag>," of src/bookmark.rs, choose Find references, pause about 1.5 s on the list, then go back with ←.',
    'Caption "Accept a single line…" and accept_line "pub tags: Vec<Tag>," in src/bookmark.rs. Caption "…a block…" and accept_block the block with "pub fn matches(&self, query: &str) -> bool {" in src/bookmark.rs. Caption "…a whole file…" and click "✓ Accept file" for file src/line.rs. Caption "…or the rest of the step" and click Accept step.',
    'Open the step "Tag list with counts". Caption "Rename across the project" with detail "the language server does it, in every file". Right-click the word tag_counts on the line "pub fn tag_counts" of src/tags_report.rs, choose Rename symbol…, type count_tags (the old name is selected, so typing replaces it) and press Enter.',
    'Open the step "`shelf stats` summary" (not the one about the commands). Caption "Every command is a keystroke away" with detail "⌘K → cargo fmt". Press Meta+k, type "cargo fmt", press Enter, and pause about 2 s while src/stats.rs gets formatted.',
    `Open the step "Matching and ranking search results". Caption "Ask about any lines". Select the lines from "${SELECT_FROM}" to "${SELECT_TO}" in src/search.rs, click the text box next to them, type "${QUESTION}" and click Start conversation.`,
    'Caption "The answer comes next to the code" with detail "“AI may edit code”: it fixes what it finds". Wait until the answer and its "Show changes" button are there; pause about 1.5 s. Caption "Only what the AI changed, to keep or undo". Click Show changes, pause about 1 s, click ✓ Accept.',
    `Open the step "Matching and ranking search results" again. Caption "Hand work to the AI". Click the box at the bottom of the conversations panel ("Question, doubt or change request…"), type "${REQUEST}" and click Start conversation. Wait until the answer is there; pause about 1.5 s.`,
    'Caption "Hide everything to focus on the code". Click the button that hides the left panel and the one that hides the right panel (at both ends of the top bar); pause about 2.5 s.',
  ],
  async shoot(d) {
    const { aiField, option, button, step, row, gutter, selectionBox } = ui(d.page);
    const code = async (path, text, word, how) => {
      const line = row(path, text);
      await line.scrollIntoViewIfNeeded();
      const at = await line.locator('code.code').first().evaluate((el, w) => {
        const walker = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
        for (let n = walker.nextNode(); n; n = walker.nextNode()) {
          const i = n.textContent.search(new RegExp(`\\b${w}\\b`));
          if (i < 0) continue;
          const r = document.createRange();
          r.setStart(n, i);
          r.setEnd(n, i + w.length);
          const b = r.getBoundingClientRect();
          return { x: b.left + b.width / 2, y: b.top + b.height / 2 };
        }
        return null;
      }, word);
      await d.moveTo(at.x, at.y);
      await d.wait(300);
      if (how === 'cmd') {
        await d.page.keyboard.down('Meta');
        await d.page.mouse.click(at.x, at.y);
        await d.page.keyboard.up('Meta');
      } else await d.page.mouse.click(at.x, at.y, { button: 'right' });
      await d.wait(600);
    };
    const back = () => d.click(d.page.locator('.topbar button', { hasText: '←' }), { after: 600 });

    await d.caption('Pick the AI, the model and the effort');
    await d.click(aiField(), { after: 600 });
    await d.click(option('opus'), { after: 300 });
    await d.click(d.page.locator('.picker-col[aria-label="Reasoning"] .picker-opt', { hasText: 'high' }).first(), { after: 500 });
    await d.key('Escape', 300);
    await d.caption('The AI plans the review', 'steps grouped by feature, streamed in as it plans');
    await d.click(button('Start review'), { after: 300 });
    await d.point(d.page.locator('.sidebar'), { x: 0.6, y: 0.35 });
    await d.page.waitForFunction(() => !document.querySelector('.planning'), null, { timeout: 60000 });

    await d.click(step('Bookmarks carry tags'), { after: 500 });
    await d.caption('Go to a definition…');
    await code('src/bookmark.rs', 'use crate::tag::Tag;', 'Tag', 'cmd');
    await d.wait(1000);
    await back();
    await d.caption('…or find every use');
    await code('src/bookmark.rs', 'pub tags: Vec<Tag>,', 'Tag', 'right');
    await d.click(d.page.locator('button', { hasText: 'Find references' }).first(), { after: 1500 });
    await back();

    await d.caption('Accept a single line…');
    await d.click(row('src/bookmark.rs', 'pub tags: Vec<Tag>,').locator('.toggle-mk'), { after: 700 });
    await d.caption('…a block…');
    await d.click(row('src/bookmark.rs', 'pub fn matches(&self, query: &str) -> bool {').locator('.block-bar'), { after: 700 });
    await d.caption('…a whole file…');
    await d.click(d.page.locator('.file-block[data-path="src/line.rs"] .file-head button', { hasText: 'Accept file' }), { after: 700 });
    await d.caption('…or the rest of the step');
    await d.click(button('Accept step', d.page.locator('.step-actions')), { after: 900 });

    await d.click(step('Tag list with counts'), { after: 500 });
    await d.caption('Rename across the project', 'the language server does it, in every file');
    await code('src/tags_report.rs', 'pub fn tag_counts', 'tag_counts', 'right');
    await d.click(d.page.locator('button', { hasText: 'Rename symbol' }).first(), { after: 500 });
    await d.type('count_tags', 40);
    await d.key('Enter', 1200);

    await d.click(step('summary'), { after: 500 });
    await d.caption('Every command is a keystroke away', '⌘K → cargo fmt');
    await d.key('Meta+k', 400);
    await d.type('cargo fmt', 50);
    await d.key('Enter', 2200);

    await d.click(step('Matching and ranking'), { after: 500 });
    await d.caption('Ask about any lines');
    await d.drag(gutter('src/search.rs', SELECT_FROM), gutter('src/search.rs', SELECT_TO));
    await d.click(selectionBox().locator('textarea'), { after: 150 });
    await d.type(QUESTION, 16);
    await d.click(button('Start conversation', selectionBox()), { after: 300 });
    await d.caption('The answer comes next to the code', '“AI may edit code”: it fixes what it finds');
    await d.page.locator('.change-links').first().waitFor({ timeout: 30000 });
    await d.wait(1500);
    await d.caption('Only what the AI changed, to keep or undo');
    await d.click(button('Show changes', d.page.locator('.change-links')), { after: 1000 });
    await d.click(button('✓ Accept', d.page.locator('.head-actions')), { after: 800 });

    await d.click(step('Matching and ranking'), { after: 500 });
    await d.caption('Hand work to the AI');
    await d.click(d.page.locator('.conv-composer textarea'), { after: 150 });
    await d.type(REQUEST, 16);
    await d.click(button('Start conversation', d.page.locator('.conv-composer')), { after: 300 });
    await d.page.waitForFunction(() => document.querySelectorAll('.threads .change-links').length > 1, null, { timeout: 30000 });
    await d.wait(1500);

    await d.caption('Hide everything to focus on the code');
    await d.click(d.page.locator('.topbar .panel-toggle').first(), { after: 300 });
    await d.click(d.page.locator('.topbar .panel-toggle').last(), { after: 2500 });
  },
};

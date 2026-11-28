// Takes the README screenshots on the same stage as the clips (demo projects, scripted AI), so they
// always show the current UI:
//
//   cd demo/video && npm run screenshots        # → docs/screenshots/*.png
//   node screenshots.mjs --only review,todo --out /tmp/shots
import path from 'node:path';
import { parseArgs } from 'node:util';
import { checkDescription, fillStart, openReview } from './clips/prepare.mjs';
import { ui } from './clips/ui.mjs';
import { Director } from './lib/director.mjs';
import { projects } from './lib/projects.mjs';
import { openStage } from './lib/stage.mjs';

const here = path.dirname(new URL(import.meta.url).pathname);
const { values: opt } = parseArgs({
  options: {
    out: { type: 'string', default: path.resolve(here, '../../docs/screenshots') },
    only: { type: 'string', default: '' },
    headed: { type: 'boolean', default: false },
  },
});

/** Asks the review's AI about lines of `path` and waits for the answer. */
async function ask(d, path, from, to, question) {
  const { gutter, selectionBox, button } = ui(d.page);
  await d.drag(gutter(path, from), gutter(path, to));
  await d.click(selectionBox().locator('textarea'));
  await d.type(question);
  await d.click(button('Start conversation', selectionBox()));
  await d.page.locator('.threads .msg.ai:not(.busy)').first().waitFor({ timeout: 30000 });
}

/** Every screenshot: its file name, the project and how to get there. */
const shots = [
  { name: 'start', project: 'shelf', take: fillStart },
  {
    name: 'start-ai',
    project: 'shelf',
    async take(d) {
      await fillStart(d);
      await d.click(ui(d.page).aiField());
    },
  },
  {
    name: 'start-steps',
    project: 'shelf',
    async take(d) {
      await fillStart(d);
      await d.click(ui(d.page).stepsField());
    },
  },
  {
    name: 'review',
    project: 'shelf',
    async take(d) {
      await openReview(d);
      await d.click(ui(d.page).step('Matching and ranking'));
      await d.click(d.page.locator('.note-dot').first());
      await ask(d, 'src/search.rs', 'if results.len() > MAX_RESULTS', 'results.drain(', 'How many results does this keep when there are 25 matches?');
      await d.page.evaluate(() => document.getElementById('diff-scroll')?.scrollTo({ top: 0 }));
    },
  },
  {
    name: 'change',
    project: 'shelf',
    async take(d) {
      await openReview(d);
      await d.click(ui(d.page).step('Matching and ranking'));
      await ask(d, 'src/search.rs', 'if results.len() > MAX_RESULTS', 'results.drain(', 'How many results does this keep when there are 25 matches?');
      await d.page.locator('.change-links').first().waitFor({ timeout: 30000 });
      await d.click(ui(d.page).button('Show changes', d.page.locator('.change-links')));
    },
  },
  {
    name: 'description',
    project: 'warehouse',
    async take(d) {
      await openReview(d);
      await checkDescription(d);
      await d.click(ui(d.page).rightTab('Description'));
      await d.page.evaluate(() => document.querySelector('.threads .task-panel')?.scrollTo({ top: 260 }));
    },
  },
  {
    name: 'todo',
    project: 'warehouse',
    async take(d) {
      await openReview(d);
      await checkDescription(d);
      await d.click(d.page.locator('.later-step'));
    },
  },
  {
    name: 'files',
    project: 'shelf',
    async take(d) {
      await openReview(d);
      await d.click(ui(d.page).step('Bookmarks carry tags'));
      await d.click(d.page.locator('.sidebar .tabs button', { hasText: 'Files' }));
      await d.click(d.page.locator('.topbar .seg button', { hasText: 'Unified' }));
      await d.page.evaluate(() => document.getElementById('diff-scroll')?.scrollTo({ top: 0 }));
    },
  },
  {
    name: 'file',
    project: 'shelf',
    async take(d) {
      await openReview(d);
      await d.click(ui(d.page).step('Tag type'));
      await d.click(d.page.locator('button', { hasText: 'Open file' }).first());
      await d.wait(1200);
    },
  },
  {
    name: 'palette',
    project: 'shelf',
    async take(d) {
      await openReview(d);
      await d.key('Meta+k');
      await d.type('ai');
    },
  },
  {
    name: 'no-ai',
    project: 'warehouse',
    async take(d) {
      const { aiField, option, button, step, gutter, selectionBox } = ui(d.page);
      await d.click(aiField());
      await d.click(option('No AI'));
      await d.key('Escape');
      await d.click(button('Start review'));
      await d.click(step('OrderLine.cs'));
      const line = gutter('src/Warehouse/Domain/OrderLine.cs', 'int.Parse(parts[1])');
      await d.drag(line, line);
      await d.click(selectionBox().locator('textarea'));
      await d.type('Throws on KBD-001 without a quantity.');
      await d.click(button('Add note', selectionBox()));
    },
  },
  {
    name: 'settings',
    project: 'shelf',
    async take(d) {
      await openReview(d);
      await d.key('Meta+,');
      await d.click(d.page.locator('.settings .seg button', { hasText: 'Shortcuts' }));
    },
  },
];

const wanted = opt.only ? opt.only.split(',').map((s) => s.trim()) : shots.map((s) => s.name);
const stage = await openStage({ headed: opt.headed });
let failed = false;
try {
  await stage.warmUp(shots.filter((s) => wanted.includes(s.name)).map((s) => s.project));
  for (const shot of shots.filter((s) => wanted.includes(s.name))) {
    const page = await stage.freshPage(shot.project);
    const d = new Director(page);
    d.project = projects[shot.project];
    try {
      await d.offCamera(true);
      await shot.take(d);
      // No pointer, no leftover pop-up messages, nothing half-drawn.
      await d.clearNotices();
      await page.addStyleTag({ content: '#demo-cursor, .demo-ring { display: none !important; }' });
      await page.mouse.move(735, 30);
      await d.wait(700);
      await page.waitForTimeout(700);
      await page.screenshot({ path: path.join(opt.out, `${shot.name}.png`) });
      console.log(`  ${shot.name}.png`);
    } catch (e) {
      failed = true;
      await page.screenshot({ path: path.join(stage.work, `${shot.name}-failure.png`) }).catch(() => {});
      console.error(`  ${shot.name} failed: ${e.message.split('\n')[0]}`);
    } finally {
      await page.context().close();
    }
  }
} finally {
  await stage.close(failed);
}
process.exitCode = failed ? 1 : 0;

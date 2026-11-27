// Records the three README clips of gicio (15-20 s each, one goal each) reviewing made-up projects in
// Rust and C# (demo/):
//
//   cd demo/video && npm install && npm run record           # → out/01-review.mp4, 02-ask.mp4, 03-todo.mp4
//   node record.mjs --clip ask --driver script --headed
//
// gicio's frontend runs on a Vite dev server with a stand-in for the Tauri backend (page/): the diff is
// the real change of the project as gicio-core reads it, and every answer of gicio's AI is scripted in
// page/<project>-script.js, so the content is the same every time. On camera, Claude Code (the AI
// director, lib/agent.mjs) follows each clip's goal and beats; its thinking between actions is cut
// out. `--driver script` plays the clip's fixed shot list instead, for free. What a clip needs before
// it starts is done off camera. Needs Node, cargo, ffmpeg, Google Chrome and, for the AI director,
// Claude Code signed in.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { parseArgs } from 'node:util';
import { chromium } from 'playwright-core';
import { createServer } from 'vite';
import { clips } from './clips/index.mjs';
import { direct } from './lib/agent.mjs';
import { startControl } from './lib/control.mjs';
import { Director } from './lib/director.mjs';
import { encode } from './lib/encode.mjs';
import { fixtures } from './lib/fixture.mjs';
import { displayRepo, projects } from './lib/projects.mjs';
import { startScreencast } from './lib/screencast.mjs';

const here = path.dirname(new URL(import.meta.url).pathname);
const repoRoot = path.resolve(here, '../..');
const { values: opt } = parseArgs({
  options: {
    out: { type: 'string', default: path.join(here, 'out') },
    clip: { type: 'string', default: '' },
    width: { type: 'string', default: '2190' },
    pace: { type: 'string', default: '1' },
    driver: { type: 'string', default: 'ai' },
    model: { type: 'string', default: 'claude-opus-5-5' },
    effort: { type: 'string', default: 'medium' },
    budget: { type: 'string', default: '3' },
    headed: { type: 'boolean', default: false },
    'keep-frames': { type: 'boolean', default: false },
  },
});
const VIEW = { width: 1460, height: 950 };
const SCALE = 2;
/** Loaded into the page before gicio; `SCRIPT` is the project's script of the AI. */
const PAGE_SCRIPTS = ['tauri-shim.js', 'line-diff.js', 'SCRIPT', 'ai-edits.js', 'demo-backend.js', 'overlay.js', 'look.js'];
if (!['ai', 'script'].includes(opt.driver)) throw new Error('--driver is ai or script');

const wanted = opt.clip ? opt.clip.split(',').map((c) => c.trim()) : clips.map((c) => c.name);
const unknown = wanted.filter((w) => !clips.some((c) => c.name === w));
if (unknown.length) throw new Error(`unknown clip(s): ${unknown.join(', ')}; there are: ${clips.map((c) => c.name).join(', ')}`);

const work = fs.mkdtempSync(path.join(os.tmpdir(), 'gicio-video-'));
console.log('· demo repositories and fixtures');
const fixture = fixtures(repoRoot, work);

console.log('· frontend');
// SvelteKit finds its files relative to the working directory.
process.chdir(repoRoot);
const server = await createServer({
  root: repoRoot,
  configFile: path.join(repoRoot, 'vite.config.js'),
  cacheDir: path.join(work, 'vite'),
  logLevel: 'error',
  server: { port: 1437, strictPort: false, host: '127.0.0.1', hmr: false, watch: null },
});
await server.listen();
const browser = await chromium.launch({ channel: 'chrome', headless: !opt.headed });

/** A fresh window of gicio on its start screen, about the project named `name`. */
async function freshPage(name) {
  const project = projects[name];
  const context = await browser.newContext({ viewport: VIEW, deviceScaleFactor: SCALE, colorScheme: 'dark', locale: 'en-US' });
  await context.addInitScript({ content: `window.__demoFixture = ${JSON.stringify(fixture[name])}; window.__demoPace = ${Number(opt.pace)}; window.__demoTrace = ${!!process.env.DEMO_TRACE};` });
  for (const file of PAGE_SCRIPTS) await context.addInitScript({ path: path.join(here, 'page', file === 'SCRIPT' ? project.script : file) });
  const page = await context.newPage();
  page.on('pageerror', (e) => console.error('page error:', e.message));
  page.on('console', (m) => (m.type() === 'error' || m.type() === 'warning' || m.text().startsWith('demo trace')) && /demo/.test(m.text()) && console.error('page:', m.text()));
  await page.goto(`${server.resolvedUrls.local[0]}?repo=${encodeURIComponent(displayRepo(project))}&since=${project.base}&fresh`);
  await page.getByRole('button', { name: /Start review/ }).waitFor({ timeout: 120000 });
  return page;
}

/** A short still at either end of a clip. */
async function hold(d, ms) {
  const from = Date.now() / 1000;
  await d.wait(ms);
  return [from, Date.now() / 1000];
}

/** The clip's fixed shot list, filmed as it runs. */
async function scripted(clip, d) {
  const from = Date.now() / 1000;
  await d.wait(400);
  await clip.shoot(d);
  await d.caption(null);
  await d.wait(700);
  return [[from, Date.now() / 1000]];
}

/** The AI director follows the clip's goal and beats; only its actions are filmed. */
async function directed(clip, d) {
  const control = await startControl(d);
  try {
    const start = await hold(d, 400);
    const report = await direct(clip, control.url, { model: opt.model, effort: opt.effort, budget: Number(opt.budget) });
    const cost = report.cost ? ` (${report.cost.toFixed(2)} USD)` : '';
    console.log(`  director: ${report.text.trim().split('\n')[0]}${cost}`);
    await d.page.evaluate(() => (window.__demoLive = undefined));
    await d.caption(null);
    return [start, ...control.takes, await hold(d, 700)];
  } finally {
    await control.close();
  }
}

async function record(clip, index) {
  const file = path.resolve(opt.out, `${String(index + 1).padStart(2, '0')}-${clip.name}.mp4`);
  const page = await freshPage(clip.project);
  const d = new Director(page);
  d.project = projects[clip.project];
  d.pace = Number(opt.pace);
  try {
    await d.offCamera(true);
    await clip.prepare?.(d);
    await d.clearNotices();
    await d.offCamera(false);
    await d.wait(600);
    const cast = await startScreencast(page, path.join(work, clip.name), VIEW.width * SCALE, VIEW.height * SCALE);
    let frames;
    let takes;
    try {
      takes = opt.driver === 'ai' ? await directed(clip, d) : await scripted(clip, d);
    } finally {
      frames = await cast.stop();
    }
    const seconds = encode(frames, takes, file, Number(opt.width));
    console.log(`  ${path.basename(file)}: ${seconds.toFixed(1)} s`);
  } catch (e) {
    const shot = path.join(work, `${clip.name}-failure.png`);
    await page.screenshot({ path: shot }).catch(() => {});
    console.error(`  ${clip.name} failed, the page at that moment: ${shot}`);
    throw e;
  } finally {
    await page.context().close();
  }
}

let failed = false;
try {
  // A first load lets Vite prepare the dependencies, so it does not reload a page while recording.
  console.log('· warming up');
  for (const name of new Set(clips.filter((c) => wanted.includes(c.name)).map((c) => c.project))) await (await freshPage(name)).context().close();
  for (const [i, clip] of clips.entries()) {
    if (!wanted.includes(clip.name)) continue;
    console.log(`· ${clip.name}: ${clip.title}`);
    await record(clip, i).catch((e) => {
      failed = true;
      console.error(`  ${e.message.split('\n')[0]}`);
    });
  }
} finally {
  await browser.close();
  await server.close();
}
if (!opt['keep-frames'] && !failed) fs.rmSync(work, { recursive: true, force: true });
else console.log(`  frames and screenshots kept in ${work}`);
process.exitCode = failed ? 1 : 0;

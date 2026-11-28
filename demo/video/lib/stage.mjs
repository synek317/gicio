// The stage the clips and screenshots are made on: the demo repositories and their fixtures, gicio's
// frontend on a Vite dev server and headless Chrome, with the stand-in backend of page/ loaded.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { chromium } from 'playwright-core';
import { createServer } from 'vite';
import { fixtures } from './fixture.mjs';
import { displayRepo, projects } from './projects.mjs';

const here = path.dirname(new URL(import.meta.url).pathname);
const repoRoot = path.resolve(here, '../../..');
export const VIEW = { width: 1460, height: 950 };
export const SCALE = 2;
/** Loaded into the page before gicio; `SCRIPT` is the project's script of the AI. */
const PAGE_SCRIPTS = ['tauri-shim.js', 'line-diff.js', 'SCRIPT', 'ai-edits.js', 'fake-lsp.js', 'demo-backend.js', 'overlay.js', 'look.js'];

/** Sets the stage up; `close()` takes it down (and the work directory, unless `keep`). */
export async function openStage({ headed = false, pace = 1 } = {}) {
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
  const browser = await chromium.launch({ channel: 'chrome', headless: !headed });

  /** A fresh window of gicio on its start screen, about the project named `name`. */
  async function freshPage(name) {
    const project = projects[name];
    const context = await browser.newContext({ viewport: VIEW, deviceScaleFactor: SCALE, colorScheme: 'dark', locale: 'en-US' });
    await context.addInitScript({ content: `window.__demoFixture = ${JSON.stringify(fixture[name])}; window.__demoPace = ${pace}; window.__demoTrace = ${!!process.env.DEMO_TRACE};` });
    for (const file of PAGE_SCRIPTS) await context.addInitScript({ path: path.join(here, '../page', file === 'SCRIPT' ? project.script : file) });
    const page = await context.newPage();
    page.on('pageerror', (e) => console.error('page error:', e.message));
    page.on('console', (m) => (m.type() === 'error' || m.type() === 'warning' || m.text().startsWith('demo trace')) && /demo/.test(m.text()) && console.error('page:', m.text()));
    await page.goto(`${server.resolvedUrls.local[0]}?repo=${encodeURIComponent(displayRepo(project))}&since=${project.base}&fresh`);
    await page.getByRole('button', { name: /Start review/ }).waitFor({ timeout: 120000 });
    return page;
  }

  /** Loads every project once, so Vite prepares its dependencies before anything is filmed. */
  async function warmUp(names) {
    console.log('· warming up');
    for (const name of new Set(names)) await (await freshPage(name)).context().close();
  }

  async function close(keep) {
    await browser.close();
    await server.close();
    if (keep) console.log(`  frames and screenshots kept in ${work}`);
    else fs.rmSync(work, { recursive: true, force: true });
  }

  return { work, freshPage, warmUp, close };
}

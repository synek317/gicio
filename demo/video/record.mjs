// Records the README videos of gicio reviewing made-up projects in Rust and C# (demo/), the same
// way every time:
//
//   cd demo/video && npm run record                  # plays the saved takes → out/01-review.mp4, out/02-todo.mp4
//   node record.mjs --direct codex --clip review     # an AI acts the clip once and saves the take, then it is filmed
//   node record.mjs --script                         # the clips' fixed shot lists instead of takes
//
// gicio's frontend runs on a Vite dev server with a stand-in for the Tauri backend (page/): the diff is
// the real change of the project as gicio-core reads it, and every answer of gicio's AI is scripted in
// page/<project>-script.js. What the pointer does comes from a take (clips/takes/<clip>.json): the
// steps an AI director (the local Claude Code or Codex CLI, lib/drivers/) took while following the
// clip's goal and beats, saved once and played back without the AI. A take can be edited by hand.
// Needs Node, cargo, ffmpeg, Google Chrome and, to make a take, the CLI of the director.
import path from 'node:path';
import { parseArgs } from 'node:util';
import { clips } from './clips/index.mjs';
import { startControl } from './lib/control.mjs';
import { Director } from './lib/director.mjs';
import { directors } from './lib/drivers/index.mjs';
import { encode } from './lib/encode.mjs';
import { projects } from './lib/projects.mjs';
import { playTake, saveTake, takeFile } from './lib/replay.mjs';
import { startScreencast } from './lib/screencast.mjs';
import { openStage, SCALE, VIEW } from './lib/stage.mjs';

const here = path.dirname(new URL(import.meta.url).pathname);
const { values: opt } = parseArgs({
  options: {
    out: { type: 'string', default: path.join(here, 'out') },
    clip: { type: 'string', default: '' },
    width: { type: 'string', default: '2190' },
    pace: { type: 'string', default: '1' },
    direct: { type: 'string' },
    script: { type: 'boolean', default: false },
    model: { type: 'string' },
    effort: { type: 'string', default: 'medium' },
    seconds: { type: 'string' },
    headed: { type: 'boolean', default: false },
    'keep-frames': { type: 'boolean', default: false },
  },
});
const out = path.resolve(opt.out);
if (opt.direct && !directors[opt.direct]) throw new Error(`--direct takes one of: ${Object.keys(directors).join(', ')}`);
const wanted = opt.clip ? opt.clip.split(',').map((c) => c.trim()) : clips.map((c) => c.name);
const unknown = wanted.filter((w) => !clips.some((c) => c.name === w));
if (unknown.length) throw new Error(`unknown clip(s): ${unknown.join(', ')}; there are: ${clips.map((c) => c.name).join(', ')}`);

/** A fresh window of gicio, prepared off camera for `clip`. */
async function preparedPage(stage, clip) {
  const page = await stage.freshPage(clip.project);
  const d = new Director(page);
  d.project = projects[clip.project];
  d.pace = Number(opt.pace);
  await d.offCamera(true);
  await clip.prepare?.(d);
  await d.clearNotices();
  await d.offCamera(false);
  await d.wait(600);
  return d;
}

/** The AI director acts the clip once, off camera, and its steps are saved as the clip's take. */
async function makeTake(stage, clip, by) {
  const director = directors[by];
  const d = await preparedPage(stage, clip);
  const control = await startControl(d);
  try {
    const target = opt.seconds ? { ...clip, seconds: Number(opt.seconds) } : clip;
    const answer = await director.direct(target, control.url, { model: opt.model ?? director.defaultModel, effort: opt.effort });
    saveTake(clip, control.steps, `${by}${opt.model ? ` ${opt.model}` : ''}, effort ${opt.effort}`);
    console.log(`  director: ${answer}; ${control.steps.length} steps saved to ${path.relative(process.cwd(), takeFile(clip))}`);
  } finally {
    await control.close();
    await d.page.context().close();
  }
}

/** Films the clip: its take (or, with --script, its fixed shot list), from start to end. */
async function film(stage, clip, index) {
  const file = path.join(out, `${String(index + 1).padStart(2, '0')}-${clip.name}.mp4`);
  const d = await preparedPage(stage, clip);
  try {
    const capture = Number(process.env.DEMO_CAPTURE ?? 1);
    const cast = await startScreencast(d.page, path.join(stage.work, clip.name), VIEW.width * SCALE * capture, VIEW.height * SCALE * capture);
    const from = Date.now() / 1000;
    let frames;
    try {
      await d.wait(500);
      if (opt.script) await clip.shoot(d);
      else await playTake(clip, d);
      await d.caption(null);
      await d.wait(900);
    } finally {
      frames = await cast.stop();
    }
    const seconds = encode(frames, [[from, Date.now() / 1000]], file, Number(opt.width));
    console.log(`  ${path.basename(file)}: ${seconds.toFixed(1)} s`);
  } catch (e) {
    const shot = path.join(stage.work, `${clip.name}-failure.png`);
    await d.page.screenshot({ path: shot }).catch(() => {});
    console.error(`  ${clip.name} failed, the page at that moment: ${shot}`);
    throw e;
  } finally {
    await d.page.context().close();
  }
}

const stage = await openStage({ headed: opt.headed, pace: Number(opt.pace) });
let failed = false;
try {
  await stage.warmUp(clips.filter((c) => wanted.includes(c.name)).map((c) => c.project));
  for (const [i, clip] of clips.entries()) {
    if (!wanted.includes(clip.name)) continue;
    console.log(`· ${clip.name}: ${clip.title}`);
    try {
      if (opt.direct) await makeTake(stage, clip, opt.direct);
      await film(stage, clip, i);
    } catch (e) {
      failed = true;
      console.error(`  ${e.message.split('\n')[0]}`);
    }
  }
} finally {
  await stage.close(opt['keep-frames'] || failed);
}
process.exitCode = failed ? 1 : 0;

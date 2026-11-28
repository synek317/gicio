// Recorded takes: what an AI director did on camera, saved after a successful run and played back
// later, step by step, without the AI and without cuts. Every playback is the same, costs nothing,
// and the file can be edited by hand (a caption, a pause, a typed text).
import fs from 'node:fs';
import path from 'node:path';
import { tools } from './tools.mjs';

const dir = path.resolve(path.dirname(new URL(import.meta.url).pathname), '../clips/takes');
export const takeFile = (clip) => path.join(dir, `${clip.name}.json`);

/** Saves the steps of a successful directed run of `clip`. */
export function saveTake(clip, steps, by) {
  fs.mkdirSync(dir, { recursive: true });
  const take = { clip: clip.name, project: clip.project, recordedWith: by, recordedAt: new Date().toISOString(), steps };
  fs.writeFileSync(takeFile(clip), `${JSON.stringify(take, null, 2)}\n`);
}

/** Plays the saved take of `clip` on camera. */
export async function playTake(clip, d) {
  const file = takeFile(clip);
  if (!fs.existsSync(file)) throw new Error(`no recorded take of ${clip.name}: record one with --driver codex (or claude) first`);
  const { steps } = JSON.parse(fs.readFileSync(file, 'utf8'));
  for (const [i, step] of steps.entries()) {
    const tool = tools.find((t) => t.name === step.tool);
    if (!tool) throw new Error(`step ${i + 1}: no tool ${step.tool}`);
    try {
      await tool.run(d, step.args);
    } catch (e) {
      throw new Error(`step ${i + 1} (${step.tool}): ${e.message.split('\n')[0]}`);
    }
  }
}

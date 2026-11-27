// The AI director: Claude Code, run headless with only the gicio tools (lib/mcp-server.mjs), follows a
// clip's goal and beats on screen. Its thinking between calls is cut out of the clip (lib/control.mjs).
import { spawn } from 'node:child_process';
import path from 'node:path';

const here = path.dirname(new URL(import.meta.url).pathname);

/** What the director is told for one clip. */
export function directions(clip) {
  return [
    'You are filming a short demo clip of gicio, a desktop app for reviewing big code changes written by AI agents. It goes in the README, so it must look deliberate and calm.',
    'You act only through the gicio tools. Only acting tools are filmed (caption, click, point, select_lines, type, press, pause, wait_for); look and read are free and not filmed, and the time you spend thinking between calls is cut out. So find things with look before acting: on camera there are no exploratory clicks and no mistakes.',
    `The clip should be about ${clip.seconds ?? 18} seconds of filmed time, never over 22; every acting tool tells you how much has been filmed. Use pause only where a viewer needs time to read.`,
    'The data and every answer of gicio\'s own AI are fixed for this recording; just follow the beats. If something does not work as described, do not improvise on camera: call finish and say what went wrong.',
    '',
    `Goal: ${clip.goal}`,
    '',
    'Beats, in order:',
    ...clip.beats.map((b, i) => `${i + 1}. ${b}`),
    '',
    'Use the caption texts exactly as given. When the last beat is done, call finish.',
    'Then answer with one line: "OK" if every beat was shown, otherwise "FAILED: " and what went wrong.',
  ].join('\n');
}

/** Runs the director for `clip` against the bridge at `controlUrl`; resolves with its final report. */
export function direct(clip, controlUrl, { model, effort, budget }) {
  const mcp = { mcpServers: { gicio: { command: process.execPath, args: [path.join(here, 'mcp-server.mjs')], env: { GICIO_DEMO_CONTROL: controlUrl } } } };
  const args = [
    '-p', directions(clip),
    '--model', model,
    '--effort', effort,
    '--tools', '',
    '--mcp-config', JSON.stringify(mcp),
    '--strict-mcp-config',
    '--allowedTools', 'mcp__gicio',
    '--max-budget-usd', String(budget),
    '--no-session-persistence',
    '--output-format', 'json',
  ];
  return new Promise((resolve, reject) => {
    const child = spawn('claude', args, { stdio: ['ignore', 'pipe', 'inherit'] });
    let out = '';
    child.stdout.on('data', (c) => (out += c));
    child.on('error', reject);
    child.on('close', (code) => {
      let report;
      try {
        report = JSON.parse(out);
      } catch {
        return reject(new Error(`claude exited with ${code}: ${out.slice(0, 400)}`));
      }
      if (report.is_error || !/^OK\b/.test(String(report.result).trim())) return reject(new Error(`the director failed: ${report.result ?? report.subtype}`));
      resolve({ text: report.result, cost: report.total_cost_usd });
    });
  });
}

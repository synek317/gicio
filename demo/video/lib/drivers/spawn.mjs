// Runs a CLI to its end, with a time limit, and returns what it printed.
import { spawn } from 'node:child_process';

const LIMIT_MS = 15 * 60 * 1000;

/** Runs `program` with `args`; resolves with its stdout when it exits with 0. */
export function run(program, args, { cwd } = {}) {
  return new Promise((resolve, reject) => {
    const child = spawn(program, args, { cwd, stdio: ['ignore', 'pipe', 'inherit'] });
    let out = '';
    const timer = setTimeout(() => child.kill(), LIMIT_MS);
    child.stdout.on('data', (c) => (out += c));
    child.on('error', (e) => reject(new Error(`cannot run ${program}: ${e.message}`)));
    child.on('close', (code) => {
      clearTimeout(timer);
      if (code === 0) resolve(out);
      else reject(new Error(`${program} exited with ${code ?? 'a signal'}: ${out.slice(-400)}`));
    });
  });
}

// Turns the screencast frames into an H.264 MP4 at 60 fps. Only the filmed stretches (`takes`) go in,
// joined back to back, each frame shown for as long as it was on screen within them.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

/** The frames to show, with their durations, for the stretches `takes` ([from, to] in seconds). */
export function cut(frames, takes) {
  const shown = [];
  for (const [from, to] of takes) {
    // What is on screen when the stretch starts is the last frame drawn before it.
    let i = Math.max(0, frames.findLastIndex((f) => f.t <= from));
    let at = from;
    while (at < to) {
      const next = frames[i + 1]?.t ?? Infinity;
      const until = Math.min(next, to);
      if (until > at) shown.push({ file: frames[i].file, duration: until - at });
      at = until;
      if (next <= to) i++;
    }
  }
  // Neighbours showing the same frame (across a cut) become one.
  return shown.reduce((out, s) => (out.at(-1)?.file === s.file ? (out.at(-1).duration += s.duration) : out.push({ ...s }), out), []);
}

/** Encodes the filmed `takes` of `frames` (from screencast.mjs) into `out`, `width` pixels wide; returns the length in seconds. */
export function encode({ frames }, takes, out, width) {
  if (!frames.length) throw new Error('no frames were recorded');
  const shown = cut(frames, takes);
  const list = path.join(path.dirname(frames[0].file), 'frames.txt');
  const lines = shown.flatMap((s) => [`file '${s.file}'`, `duration ${Math.max(s.duration, 0.001).toFixed(4)}`]);
  // The concat demuxer needs the last file twice for its duration to count.
  fs.writeFileSync(list, [...lines, `file '${shown.at(-1).file}'`, ''].join('\n'));
  fs.mkdirSync(path.dirname(out), { recursive: true });
  execFileSync(
    'ffmpeg',
    ['-loglevel', 'error', '-y', '-f', 'concat', '-safe', '0', '-i', list, '-vf', `scale=${width}:-2:flags=lanczos,format=yuv420p`, '-r', '60', '-c:v', 'libx264', '-crf', '20', '-preset', 'slow', '-movflags', '+faststart', out],
    { stdio: 'inherit' },
  );
  return shown.reduce((sum, s) => sum + s.duration, 0);
}

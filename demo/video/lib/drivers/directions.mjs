// What an AI director is told for one clip, and how its last answer is read. The same for every CLI.

/** The prompt for the director of `clip`. */
export function directions(clip) {
  return [
    'You are filming a short demo clip of gicio, a desktop app for reviewing big code changes written by AI agents. It goes in the README, so it must look deliberate and calm.',
    'You act only through the tools of the "gicio" MCP server; use no other tool. Only acting tools are filmed (caption, click, point, scroll, select_lines, accept_line, accept_block, code, type, press, pause, wait_for); look and read are free and not filmed, and the time you spend thinking between calls is cut out. So find things with look before acting: on camera there are no exploratory clicks and no mistakes.',
    `The clip should be about ${clip.seconds ?? 18} seconds of filmed time, never over ${(clip.seconds ?? 18) + 6}; every acting tool tells you how much has been filmed. Keep pauses short and use them only where a viewer needs time to read.`,
    "The data and every answer of gicio's own AI are fixed for this recording; just follow the beats. If something does not work as described, do not improvise on camera: call finish and say what went wrong.",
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

/** The director's last answer, or an error when it did not show every beat. */
export function verdict(answer) {
  const line = String(answer ?? '').trim().split('\n').at(-1) ?? '';
  if (!/^OK\b/.test(line)) throw new Error(`the director did not finish: ${line || '(no answer)'}`);
  return line;
}

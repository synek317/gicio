// Sample runs for the activity log when the UI runs in a browser (`npm run dev`), without the backend.
import type { ActivityEntry } from './activity-log.svelte';

export function mockActivity(): ActivityEntry[] {
  const now = Date.now();
  const entry = (id: number, e: Partial<ActivityEntry> & Pick<ActivityEntry, 'kind' | 'command'>): ActivityEntry =>
    ({ id, dir: null, started: now, ended: now, outcome: { state: 'succeeded' }, output: [], omittedLines: 0, ...e });
  return [
    entry(1, { kind: 'shell', command: "zsh -lc 'printf %s \"$PATH\"'", started: now - 95_000, ended: now - 94_400 }),
    entry(2, { kind: 'forge', command: 'gh pr view https://github.com/acme/shop/pull/42 --json title,body,baseRefName', started: now - 90_000, ended: now - 88_700 }),
    entry(3, { kind: 'git', command: 'git -C /Users/me/src/shop fetch -q --no-tags origin refs/pull/42/head', started: now - 88_600, ended: now - 61_000, outcome: { state: 'failed', reason: 'exit code 128' }, output: ['fatal: unable to access \'https://github.com/acme/shop/\': Could not resolve host: github.com'] }),
    entry(4, { kind: 'git', command: 'git -C /Users/me/src/shop add -A -- .', started: now - 60_000, ended: now - 58_200 }),
    entry(5, { kind: 'ai', command: "claude -p --output-format stream-json --verbose --model sonnet --allowedTools Read Grep Glob LS Skill", dir: '/Users/me/src/shop', started: now - 47_000, ended: null, outcome: { state: 'running' }, output: ['Read src/cart/checkout.rs', 'Grep "apply_discount"', 'Read src/cart/discount.rs'] }),
    entry(6, { kind: 'tool', command: 'cargo clippy --workspace --all-targets --message-format=json', dir: '/Users/me/src/shop', started: now - 12_000, ended: null, outcome: { state: 'running' } }),
  ];
}

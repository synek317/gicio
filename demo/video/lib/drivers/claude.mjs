// The AI director as the local Claude Code (`claude -p`, signed in with your own account), with only
// the gicio tools.
import path from 'node:path';
import { directions, verdict } from './directions.mjs';
import { run } from './spawn.mjs';

const mcpServer = path.resolve(path.dirname(new URL(import.meta.url).pathname), '../mcp-server.mjs');

export const claude = {
  defaultModel: 'claude-opus-5-5',
  async direct(clip, controlUrl, { model, effort }) {
    const mcp = { mcpServers: { gicio: { command: process.execPath, args: [mcpServer], env: { GICIO_DEMO_CONTROL: controlUrl } } } };
    const out = await run(process.env.GICIO_CLAUDE_BIN ?? 'claude', [
      '-p', directions(clip),
      '--model', model,
      '--effort', effort,
      '--tools', '',
      '--mcp-config', JSON.stringify(mcp),
      '--strict-mcp-config',
      '--allowedTools', 'mcp__gicio',
      '--no-session-persistence',
      '--output-format', 'json',
    ]);
    const report = JSON.parse(out);
    if (report.is_error) throw new Error(`claude failed: ${report.result ?? report.subtype}`);
    return verdict(report.result);
  },
};

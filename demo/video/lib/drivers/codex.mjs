// The AI director as the local OpenAI Codex CLI (`codex exec`, signed in with your own account), with
// the gicio tools approved up front. Found on the PATH, in $GICIO_CODEX_BIN or inside the ChatGPT app,
// as gicio itself finds it.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { directions, verdict } from './directions.mjs';
import { run } from './spawn.mjs';

const mcpServer = path.resolve(path.dirname(new URL(import.meta.url).pathname), '../mcp-server.mjs');
const BUNDLED = ['/Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex', path.join(os.homedir(), 'Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex')];

function program() {
  if (process.env.GICIO_CODEX_BIN) return process.env.GICIO_CODEX_BIN;
  const onPath = (process.env.PATH ?? '').split(path.delimiter).map((d) => path.join(d, 'codex')).find((p) => fs.existsSync(p));
  return onPath ?? BUNDLED.find((p) => fs.existsSync(p)) ?? 'codex';
}

const toml = (value) => JSON.stringify(value);

export const codex = {
  defaultModel: null,
  async direct(clip, controlUrl, { model, effort }) {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'gicio-codex-'));
    const last = path.join(dir, 'last-message.txt');
    try {
      await run(program(), [
        'exec',
        '--color', 'never',
        '--skip-git-repo-check',
        '--ephemeral',
        '--sandbox', 'read-only',
        '--cd', dir,
        '--output-last-message', last,
        ...(model ? ['--model', model] : []),
        '-c', `model_reasoning_effort=${toml(effort)}`,
        '-c', `mcp_servers.gicio.command=${toml(process.execPath)}`,
        '-c', `mcp_servers.gicio.args=[${toml(mcpServer)}]`,
        '-c', `mcp_servers.gicio.env={ GICIO_DEMO_CONTROL = ${toml(controlUrl)} }`,
        '-c', 'mcp_servers.gicio.default_tools_approval_mode="approve"',
        '-c', 'mcp_servers.gicio.tool_timeout_sec=60',
        directions(clip),
      ]);
      return verdict(fs.readFileSync(last, 'utf8'));
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  },
};

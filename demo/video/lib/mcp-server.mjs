#!/usr/bin/env node
// A minimal MCP server over stdio (newline-delimited JSON-RPC) that hands the AI director's tool calls
// to the recorder's bridge (lib/control.mjs) at $GICIO_DEMO_CONTROL. Claude Code starts it.
import readline from 'node:readline';

const control = process.env.GICIO_DEMO_CONTROL;
const send = (msg) => process.stdout.write(`${JSON.stringify({ jsonrpc: '2.0', ...msg })}\n`);

async function handle(msg) {
  switch (msg.method) {
    case 'initialize':
      return { protocolVersion: msg.params?.protocolVersion ?? '2025-06-18', capabilities: { tools: {} }, serverInfo: { name: 'gicio-demo', version: '1.0.0' } };
    case 'ping':
      return {};
    case 'tools/list': {
      const list = await (await fetch(`${control}/tools`)).json();
      return { tools: list.map((t) => ({ name: t.name, description: t.description, inputSchema: { type: 'object', properties: t.input, additionalProperties: false } })) };
    }
    case 'tools/call': {
      const res = await fetch(`${control}/call`, { method: 'POST', body: JSON.stringify({ name: msg.params.name, args: msg.params.arguments ?? {} }) });
      const { text, error } = await res.json();
      return { content: [{ type: 'text', text }], isError: !!error };
    }
    default:
      throw Object.assign(new Error(`method not found: ${msg.method}`), { code: -32601 });
  }
}

for await (const line of readline.createInterface({ input: process.stdin })) {
  if (!line.trim()) continue;
  const msg = JSON.parse(line);
  if (msg.id === undefined) continue; // notifications need no answer
  try {
    send({ id: msg.id, result: await handle(msg) });
  } catch (e) {
    send({ id: msg.id, error: { code: e.code ?? -32603, message: String(e.message ?? e) } });
  }
}

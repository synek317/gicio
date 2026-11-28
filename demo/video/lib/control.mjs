// The bridge between the AI director (through lib/mcp-server.mjs) and the page: a local HTTP server
// that runs the tools of lib/tools.mjs. It keeps the stretches of time that are filmed, so the time
// the AI spends thinking between calls is cut out of the clip.
import http from 'node:http';
import { tools } from './tools.mjs';

/** Starts the bridge for director `d`; `takes` collects the filmed stretches as [from, to] in seconds,
 *  `steps` every filmed call, to be played again later (lib/replay.mjs). */
export async function startControl(d) {
  const takes = [];
  const steps = [];
  let resolveFinished;
  const finished = new Promise((r) => (resolveFinished = r));
  const filmed = () => takes.reduce((sum, [a, b]) => sum + (b - a), 0);
  const live = (on) => d.page.evaluate((v) => (window.__demoLive = v), on);
  await live(false);

  async function call(name, args) {
    const tool = tools.find((t) => t.name === name);
    if (!tool) throw new Error(`no tool ${name}`);
    if (!tool.camera) {
      const out = await tool.run(d, args);
      if (name === 'finish') resolveFinished();
      return String(out ?? 'done');
    }
    // A ref only means something until the next look: the step keeps how to find the element again.
    const { ref, ...rest } = args;
    const step = { tool: name, args: ref ? { ...rest, target: await d.page.evaluate((r) => window.__demoDescribe(r), ref) } : rest };
    await live(true);
    const from = Date.now() / 1000;
    try {
      await tool.run(d, args);
      steps.push(step);
    } finally {
      takes.push([from, Date.now() / 1000]);
      await live(false);
    }
    return `done (filmed so far: ${filmed().toFixed(1)} s)`;
  }

  const server = http.createServer(async (req, res) => {
    let body = '';
    for await (const chunk of req) body += chunk;
    const reply = (status, data) => res.writeHead(status, { 'content-type': 'application/json' }).end(JSON.stringify(data));
    if (req.method === 'GET' && req.url === '/tools') return reply(200, tools.map(({ name, description, input }) => ({ name, description, input })));
    if (req.method !== 'POST' || req.url !== '/call') return reply(404, {});
    const { name, args } = JSON.parse(body || '{}');
    try {
      reply(200, { text: await call(name, args ?? {}) });
    } catch (e) {
      reply(200, { text: String(e.message ?? e).split('\n')[0], error: true });
    }
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  return {
    url: `http://127.0.0.1:${server.address().port}`,
    takes,
    steps,
    finished,
    close: () => new Promise((r) => server.close(r)),
  };
}

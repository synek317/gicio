// Records the page with Chrome's screencast: a JPEG for every frame Chrome draws, with its time, so
// the video keeps the real pace. Unlike Playwright's own video, this keeps code text sharp.
import fs from 'node:fs/promises';
import path from 'node:path';

/** Starts recording `page` (of `width`×`height` device pixels) into `dir`; `stop()` returns the frames. */
export async function startScreencast(page, dir, width, height) {
  await fs.mkdir(dir, { recursive: true });
  const cdp = await page.context().newCDPSession(page);
  const frames = [];
  const writes = [];
  cdp.on('Page.screencastFrame', ({ data, metadata, sessionId }) => {
    const file = path.join(dir, `f${String(frames.length).padStart(6, '0')}.jpg`);
    frames.push({ file, t: metadata.timestamp ?? Date.now() / 1000 });
    writes.push(fs.writeFile(file, Buffer.from(data, 'base64')));
    cdp.send('Page.screencastFrameAck', { sessionId }).catch(() => {});
  });
  await cdp.send('Page.startScreencast', { format: 'jpeg', quality: Number(process.env.DEMO_JPEG ?? 92), maxWidth: width, maxHeight: height, everyNthFrame: 1 });
  return {
    async stop() {
      const end = Date.now() / 1000;
      await cdp.send('Page.stopScreencast');
      await Promise.all(writes);
      await cdp.detach().catch(() => {});
      return { frames, end };
    },
  };
}

// The tools the AI director gets: looking at gicio (off camera, free) and acting on it (on camera,
// with the pointer gliding like a person's). Each acting tool reports how much has been filmed.
const ref = (d, r) => d.page.locator(`[data-demo-ref="${r}"]`).first();
/** The element a call names: by `ref` (from look) or, in a recorded take, by `target` (see look.js). */
async function target(d, a) {
  if (!a.target) return ref(d, a.ref);
  for (let i = 0; i < 100; i++) {
    const found = await d.page.evaluate((desc) => window.__demoFind(desc), a.target);
    if (found) return ref(d, found);
    await new Promise((r) => setTimeout(r, 200));
  }
  throw new Error(`not on screen: ${a.target.key}`);
}
/** The changed or context line on the new side of `path` containing `text`. */
const line = (d, path, text) => d.page.locator(`.line[data-line^="${path}|new|"]`).filter({ hasText: text }).first();
const str = (description) => ({ type: 'string', description });
const num = (description) => ({ type: 'number', description });

/** `camera`: whether the call is filmed. */
export const tools = [
  {
    name: 'look',
    camera: false,
    description: 'Lists what is on screen to act on, each with a ref like e12, plus the current caption. Not filmed. Refs change after every look, so look again after the screen changes.',
    input: {},
    run: (d) => d.page.evaluate(() => window.__demoLook()),
  },
  {
    name: 'read',
    camera: false,
    description: 'Returns the text of one panel: "steps" (step list), "main" (the diff or the start screen), "right" (conversations or description), "status" (status bar). Not filmed.',
    input: { area: { type: 'string', enum: ['steps', 'main', 'right', 'status'] } },
    run: (d, a) => d.page.evaluate((area) => window.__demoRead(area), a.area),
  },
  {
    name: 'caption',
    camera: true,
    description: 'Shows a caption at the bottom of the video (text, optional smaller detail line), or hides it when text is empty.',
    input: { text: str('the caption; empty hides it'), detail: str('optional second, smaller line') },
    run: (d, a) => d.caption(a.text || null, a.detail ?? ''),
  },
  {
    name: 'click',
    camera: true,
    description: 'Moves the pointer to the element with this ref (from look) and clicks it.',
    input: { ref: str('e.g. e12') },
    run: async (d, a) => d.click(await target(d, a), { after: 450 }),
  },
  {
    name: 'point',
    camera: true,
    description: 'Moves the pointer onto the element with this ref without clicking, to draw the eye.',
    input: { ref: str('e.g. e12') },
    run: async (d, a) => d.point(await target(d, a)),
  },
  {
    name: 'scroll',
    camera: true,
    description: 'Moves the pointer onto the element with this ref and scrolls the panel it is in by the given pixels (positive scrolls down).',
    input: { ref: str('e.g. e12'), pixels: num('e.g. 300 or -200') },
    run: async (d, a) => {
      await d.point(await target(d, a));
      await d.scroll(Number(a.pixels) || 300);
    },
  },
  {
    name: 'select_lines',
    camera: true,
    description: 'Selects lines of a file in the diff by dragging over their line numbers: from the line containing `from` to the line containing `to` (the same text selects one line). A box to ask about them opens next to the selection.',
    input: { path: str('file path as shown, e.g. src/search.rs'), from: str('text on the first line'), to: str('text on the last line') },
    run: async (d, a) => {
      const gutter = (text) => d.page.locator(`.line[data-line^="${a.path}|new|"]`).filter({ hasText: text }).first().locator('.gutter .no').last();
      await d.drag(gutter(a.from), gutter(a.to));
    },
  },
  {
    name: 'accept_line',
    camera: true,
    description: 'Accepts one changed line by clicking its status dot in the gutter: the line of `path` containing `text`.',
    input: { path: str('file path as shown, e.g. src/tag.rs'), text: str('text on the line') },
    run: (d, a) => d.click(line(d, a.path, a.text).locator('.toggle-mk'), { after: 500 }),
  },
  {
    name: 'accept_block',
    camera: true,
    description: 'Accepts a whole block of changed lines by clicking the bar at its left edge: the block with the line of `path` containing `text`.',
    input: { path: str('file path as shown'), text: str('text on a line of the block') },
    run: (d, a) => d.click(line(d, a.path, a.text).locator('.block-bar'), { after: 500 }),
  },
  {
    name: 'code',
    camera: true,
    description: 'Puts the pointer on a word in the code of the diff (the line of `path` containing `text`) and then: "hover" shows what the language server knows; "cmd_click" goes to the definition; "right_click" opens the menu with Go to definition, Find references and Rename symbol.',
    input: { path: str('file path as shown'), text: str('text on the line'), word: str('the word to point at, e.g. Tag'), action: { type: 'string', enum: ['hover', 'cmd_click', 'right_click'] } },
    run: async (d, a) => {
      const row = line(d, a.path, a.text);
      await row.waitFor({ state: 'visible', timeout: 20000 });
      await row.scrollIntoViewIfNeeded();
      const at = await row.locator('code.code').first().evaluate((code, word) => {
        const walker = document.createTreeWalker(code, NodeFilter.SHOW_TEXT);
        for (let n = walker.nextNode(); n; n = walker.nextNode()) {
          const i = n.textContent.search(new RegExp(`\\b${word}\\b`));
          if (i < 0) continue;
          const r = document.createRange();
          r.setStart(n, i);
          r.setEnd(n, i + word.length);
          const b = r.getBoundingClientRect();
          return { x: b.left + b.width / 2, y: b.top + b.height / 2 };
        }
        return null;
      }, a.word);
      if (!at) throw new Error(`no "${a.word}" on that line`);
      await d.moveTo(at.x, at.y);
      await d.wait(a.action === 'hover' ? 900 : 250);
      if (a.action === 'cmd_click') {
        await d.page.keyboard.down('Meta');
        await d.page.mouse.click(at.x, at.y);
        await d.page.keyboard.up('Meta');
      } else if (a.action === 'right_click') await d.page.mouse.click(at.x, at.y, { button: 'right' });
      await d.wait(600);
    },
  },
  {
    name: 'type',
    camera: true,
    description: 'Types text, key by key, into whatever has the focus (click a text box first).',
    input: { text: str('the text') },
    run: async (d, a) => d.type(a.text, (await d.page.locator('.palette').count()) ? 75 : 24),
  },
  {
    name: 'press',
    camera: true,
    description: 'Presses a key or combination, e.g. Escape, Enter, Meta+k.',
    input: { key: str('e.g. Escape') },
    run: async (d, a) => {
      // The command palette stays on screen long enough to be read before a key acts on it.
      if (await d.page.locator('.palette').count()) await d.wait(900);
      await d.key(a.key, /^(Meta|Control)\+k$/i.test(a.key) ? 700 : 400);
    },
  },
  {
    name: 'pause',
    camera: true,
    description: 'Lets the viewer read what is on screen, for up to 4 seconds.',
    input: { seconds: num('0.3 to 4') },
    run: (d, a) => d.wait(Math.min(4, Math.max(0.3, Number(a.seconds) || 1)) * 1000),
  },
  {
    name: 'wait_for',
    camera: true,
    description: 'Waits (filmed, up to 30 s) until text appears on screen, or disappears with gone=true. Use it while gicio or its AI is working.',
    input: { text: str('text to wait for'), gone: { type: 'boolean', description: 'wait until it is gone instead' } },
    run: (d, a) =>
      d.page.waitForFunction(([t, gone]) => document.body.innerText.includes(t) !== gone, [a.text, !!a.gone], { timeout: 30000 }).then(() => d.wait(200)),
  },
  {
    name: 'finish',
    camera: false,
    description: 'Ends the recording. Call it once the goal has been shown.',
    input: {},
    run: () => 'finished',
  },
];

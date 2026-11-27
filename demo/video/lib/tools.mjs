// The tools the AI director gets: looking at gicio (off camera, free) and acting on it (on camera,
// with the pointer gliding like a person's). Each acting tool reports how much has been filmed.
const ref = (d, r) => d.page.locator(`[data-demo-ref="${r}"]`).first();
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
    run: (d, a) => d.click(ref(d, a.ref), { after: 350 }),
  },
  {
    name: 'point',
    camera: true,
    description: 'Moves the pointer onto the element with this ref without clicking, to draw the eye.',
    input: { ref: str('e.g. e12') },
    run: (d, a) => d.point(ref(d, a.ref)),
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
    name: 'type',
    camera: true,
    description: 'Types text, key by key, into whatever has the focus (click a text box first).',
    input: { text: str('the text') },
    run: (d, a) => d.type(a.text, 20),
  },
  {
    name: 'press',
    camera: true,
    description: 'Presses a key or combination, e.g. Escape, Enter, Meta+k.',
    input: { key: str('e.g. Escape') },
    run: (d, a) => d.key(a.key, 300),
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

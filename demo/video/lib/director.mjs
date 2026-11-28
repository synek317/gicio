// Acts like a person in front of gicio, at a pace a viewer can follow: the pointer glides to what it
// clicks, text is typed, and captions say what is going on. Off camera (`fast`), the same actions run
// as quickly as gicio allows, to prepare the state a clip starts from.
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const ease = (t) => (t < 0.5 ? 2 * t * t : 1 - (-2 * t + 2) ** 2 / 2);

export class Director {
  constructor(page) {
    this.page = page;
    this.x = 730;
    this.y = 520;
    this.fast = false;
  }

  /** Off camera: no gliding, no typing, short waits, and the "AI" answers almost at once. */
  async offCamera(on) {
    this.fast = on;
    await this.page.evaluate((pace) => (window.__demoPace = pace), on ? 0.05 : (this.pace ?? 1));
  }

  wait(ms) {
    return sleep(this.fast ? Math.min(ms, 60) : ms);
  }

  /** Glides the pointer to (x, y). */
  async moveTo(x, y) {
    if (this.fast) {
      await this.page.mouse.move(x, y);
      [this.x, this.y] = [x, y];
      return;
    }
    const dist = Math.hypot(x - this.x, y - this.y);
    const ms = Math.min(850, 260 + dist * 0.45);
    // The drawn pointer glides in the page (overlay.js); the real one follows in a few steps, so
    // hover effects and drags along the way still happen.
    const glide = this.page.evaluate(([gx, gy, gms]) => window.__demoGlide(gx, gy, gms), [x, y, ms]);
    const [x0, y0] = [this.x, this.y];
    for (let i = 1; i <= 4; i++) {
      await sleep(ms / 4);
      const t = ease(i / 4);
      await this.page.mouse.move(x0 + (x - x0) * t, y0 + (y - y0) * t);
    }
    await glide;
    [this.x, this.y] = [x, y];
  }

  /** Brings `target` (a locator) into view and moves the pointer onto it; `at` picks the spot (0..1). */
  async point(target, at = { x: 0.5, y: 0.5 }) {
    await target.waitFor({ state: 'visible', timeout: 20000 });
    await target.scrollIntoViewIfNeeded();
    let box = await target.boundingBox();
    if (!box) throw new Error(`not on screen: ${target}`);
    // A pop-up message over the target would take the click: close the messages first.
    const covered = await this.page.evaluate(([x, y]) => !!document.elementFromPoint(x, y)?.closest('.notice-popups'), [box.x + box.width * at.x, box.y + box.height * at.y]);
    if (covered) {
      await this.clearNotices();
      await sleep(250);
      box = (await target.boundingBox()) ?? box;
    }
    await this.moveTo(box.x + box.width * at.x, box.y + box.height * at.y);
    return box;
  }

  async click(target, { at, after = 400 } = {}) {
    await this.point(target, at);
    // A short rest on the target before and after the press reads as a deliberate click.
    await this.wait(220);
    await this.page.mouse.down();
    await this.wait(110);
    await this.page.mouse.up();
    await this.wait(after);
  }

  /** Presses on `from` and lets go on `to` (gutter selection of lines). */
  async drag(from, to) {
    await this.point(from);
    await this.wait(100);
    await this.page.mouse.down();
    await this.wait(100);
    await this.point(to);
    await this.wait(100);
    await this.page.mouse.up();
    await this.wait(250);
  }

  async type(text, delay = 22) {
    if (this.fast) await this.page.keyboard.insertText(text);
    else await this.page.keyboard.type(text, { delay });
  }

  /** Inserts `text` at once, as a paste would. */
  async paste(text) {
    await this.page.keyboard.insertText(text);
  }

  async key(combo, after = 300) {
    await this.page.keyboard.press(combo);
    await this.wait(after);
  }

  async scroll(dy, steps = 12) {
    for (let i = 0; i < steps; i++) {
      await this.page.mouse.wheel(0, dy / steps);
      await this.wait(22);
    }
  }

  caption(text, detail = '') {
    return this.page.evaluate(([t, d]) => window.__demoCaption(t, d), [text, detail]);
  }

  /** Closes the pop-up messages left over from preparing the clip. */
  async clearNotices() {
    await this.page.evaluate(() => document.querySelectorAll('.notice-popups button').forEach((b) => b.click()));
  }
}

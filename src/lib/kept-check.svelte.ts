// Asks about the reviews kept for what the start screen is about to review as soon as that is
// chosen (a short pause after the repository, its scope or the request URL last changed), so the
// reviewer decides before setting up the rest. Start review then goes by that choice, and asks only
// when nothing was chosen yet.
import { discardKeptReviews, keptReviews, type KeptChoice, type KeptReview, type ReviewTarget } from './kept-reviews';

/** How to open the review: continue a kept one (`resume`), or start anew next to the kept ones (`fresh`). */
export interface StartHow {
  fresh: boolean;
  resume: string | null;
}

/** What is known about one target: its kept reviews and, once the reviewer chose, how to start. */
export interface KeptStatus {
  reviews: KeptReview[];
  how: StartHow | null;
  /** The kept reviews were deleted to start anew. */
  replaced: boolean;
}

export interface KeptHandlers {
  /** The reviewer chose to continue a kept review: open it right away. */
  continueNow: (how: StartHow) => void;
  failed: (e: unknown) => void;
}

/** Long enough not to look up every keystroke of a path being typed. */
const PAUSE_MS = 600;
const NOTHING_KEPT: StartHow = { fresh: false, resume: null };

const keyOf = (t: ReviewTarget) => JSON.stringify(t);

export class KeptCheck {
  /** The picker, while it is shown. */
  asking = $state<{ target: ReviewTarget; reviews: KeptReview[]; choose: (c: KeptChoice | null) => void } | null>(null);
  private known = $state<Record<string, KeptStatus>>({});
  private current: string | null = null;
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor(private handlers: KeptHandlers) {}

  /** What is known about `target`, for the note next to Start review. */
  status(target: ReviewTarget | null): KeptStatus | null {
    return target ? (this.known[keyOf(target)] ?? null) : null;
  }

  /** The start screen's target changed (`null`: none yet, or not to be asked about). After a
   *  pause, asks when reviews of it are kept and it was not asked about yet. */
  watch(target: ReviewTarget | null) {
    clearTimeout(this.timer);
    this.current = target && keyOf(target);
    if (!target || keyOf(target) in this.known) return;
    const key = keyOf(target);
    this.timer = setTimeout(async () => {
      const reviews = await lookUp(target);
      // Changed meanwhile, or already being asked about.
      if (this.current !== key || this.asking || key in this.known || !reviews.length) return;
      await this.askNow(target, reviews);
    }, PAUSE_MS);
  }

  stop() {
    clearTimeout(this.timer);
    this.current = null;
  }

  /** Asks again, e.g. after the picker was closed without a choice. */
  async reask(target: ReviewTarget) {
    clearTimeout(this.timer);
    const reviews = await lookUp(target);
    await this.askNow(target, reviews);
  }

  /** How to start reviewing `target`: as chosen already, else asks when reviews of it are kept.
   *  `null`: the reviewer changed their mind. */
  async howToStart(target: ReviewTarget): Promise<StartHow | null> {
    this.stop();
    const how = this.known[keyOf(target)]?.how;
    if (how) return how;
    const reviews = await lookUp(target);
    return reviews.length ? this.ask(target, reviews) : NOTHING_KEPT;
  }

  private async askNow(target: ReviewTarget, reviews: KeptReview[]) {
    try {
      const how = await this.ask(target, reviews);
      if (how?.resume) this.handlers.continueNow(how);
    } catch (e) {
      this.handlers.failed(e);
    }
  }

  private async ask(target: ReviewTarget, reviews: KeptReview[]): Promise<StartHow | null> {
    const choice = await new Promise<KeptChoice | null>((choose) => (this.asking = { target, reviews, choose }));
    // Some may have been deleted one by one meanwhile.
    const left = this.asking?.reviews ?? reviews;
    this.asking = null;
    const key = keyOf(target);
    if (!choice) {
      this.known[key] = { reviews: left, how: null, replaced: false };
      return null;
    }
    if (choice.kind === 'replace') await discardKeptReviews(target, left.map((r) => r.name));
    const how = choice.kind === 'continue' ? { fresh: false, resume: choice.name } : { fresh: true, resume: null };
    this.known[key] = { reviews: choice.kind === 'replace' ? [] : left, how, replaced: choice.kind === 'replace' };
    return how;
  }

  /** Deletes one kept review while the picker is shown. */
  async discardOne(name: string) {
    const asking = this.asking;
    if (!asking) return;
    await discardKeptReviews(asking.target, [name]);
    asking.reviews = asking.reviews.filter((r) => r.name !== name);
  }
}

/** Cannot tell (no such repository, a bad URL): then nothing is asked, and opening says why. */
const lookUp = (target: ReviewTarget) => keptReviews(target).catch(() => [] as KeptReview[]);

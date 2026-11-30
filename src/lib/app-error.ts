// Errors from the backend, as it sends them: what gicio was doing, every cause down to the root one,
// and, when a program failed, what ran, where, how it ended, what it printed and its activity entry.

/** A program whose failure caused the error. */
export interface ProcessDetails {
  command: string;
  dir: string | null;
  /** `exit code 1`, `could not start: …`. */
  reason: string;
  /** The end of what it printed. */
  output: string[];
  /** Its entry in the activity log. */
  activity: number;
}

/** The error a backend command rejects with. */
export interface CommandErrorPayload {
  message: string;
  /** Outermost first; the last one is the root cause. */
  causes: string[];
  process: ProcessDetails | null;
}

export class AppError extends Error {
  /** What gicio was doing. */
  readonly headline: string;
  readonly causes: string[];
  readonly process: ProcessDetails | null;

  constructor(p: CommandErrorPayload) {
    super([p.message, ...p.causes].join(': '));
    this.name = 'AppError';
    this.causes = p.causes;
    this.process = p.process;
    this.headline = p.message;
  }

  /** The innermost cause, when there is more than the headline. */
  get root(): string | undefined {
    return this.causes.at(-1);
  }

  get hasDetails(): boolean {
    return this.causes.length > 0 || this.process !== null;
  }

  /** The whole story as plain text, for the clipboard (a bug report, a search). */
  report(): string {
    const lines = [this.headline, ...this.causes.map((c) => `  caused by: ${c}`)];
    const p = this.process;
    if (p) {
      lines.push('', `Command: ${p.command}`);
      if (p.dir) lines.push(`In: ${p.dir}`);
      lines.push(`Ended: ${p.reason}`);
      if (p.output.length) lines.push('Output:', ...p.output.map((l) => `  ${l}`));
    }
    return lines.join('\n');
  }

  /** The chain on one line, as before errors had details: `String(e)` and `${e}` keep working. */
  override toString(): string {
    return this.message;
  }
}

function isPayload(e: unknown): e is CommandErrorPayload {
  return typeof e === 'object' && e !== null && typeof (e as CommandErrorPayload).message === 'string' && Array.isArray((e as CommandErrorPayload).causes);
}

/** Any rejection as an `AppError`: the backend's structured error, a plain string, a JS error. */
export function toAppError(e: unknown): AppError {
  if (e instanceof AppError) return e;
  if (isPayload(e)) return new AppError({ message: e.message, causes: e.causes, process: e.process ?? null });
  const message = e instanceof Error ? e.message : String(e);
  return new AppError({ message, causes: [], process: null });
}

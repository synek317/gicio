import type { BundledLanguage, BundledTheme, GrammarState } from 'shiki';
import { toks, type SyntaxSource, type Tok } from './highlight';

/** Lines are coloured this many at a time. */
const BLOCK = 100;

/** A document read line by line (1-based), like CodeMirror's `Text`. */
export interface Lines {
  readonly lines: number;
  line(n: number): { text: string };
}

/** Syntax tokens of a document being edited, worked out a block of lines at a time, only as far as
 *  asked, and kept until an edit above them. Each block carries on from the grammar state the one
 *  before ended in, so constructs spanning lines (block comments, raw strings) stay right. */
export class SyntaxLines {
  private blocks: { lines: Tok[][]; end: GrammarState | undefined }[] = [];
  private readonly start: GrammarState | undefined;

  /** `before`: the text above the document (the rest of the file), for the state it starts in. */
  constructor(
    private readonly source: SyntaxSource,
    private readonly lang: string,
    before = '',
  ) {
    this.start = before ? source.highlighter.getLastGrammarState(before, this.options()) : undefined;
  }

  /** Forgets line `n` and everything below it. */
  forgetFrom(n: number) {
    this.blocks.length = Math.min(this.blocks.length, Math.floor((n - 1) / BLOCK));
  }

  /** Tokens of line `n` of `doc`. */
  tokens(doc: Lines, n: number): Tok[] {
    if (n < 1 || n > doc.lines) return [];
    const b = Math.floor((n - 1) / BLOCK);
    while (this.blocks.length <= b) this.addBlock(doc);
    return this.blocks[b].lines[(n - 1) % BLOCK] ?? [];
  }

  private addBlock(doc: Lines) {
    const k = this.blocks.length;
    const first = k * BLOCK + 1;
    const last = Math.min(doc.lines, first + BLOCK - 1);
    const text: string[] = [];
    for (let n = first; n <= last; n++) text.push(doc.line(n).text);
    const grammarState = k ? this.blocks[k - 1].end : this.start;
    const res = this.source.highlighter.codeToTokens(text.join('\n'), { ...this.options(), grammarState });
    this.blocks.push({ lines: res.tokens.map(toks), end: res.grammarState });
  }

  private options() {
    // A theme of ours (not bundled) is loaded under its name too.
    return { lang: this.lang as BundledLanguage, theme: this.source.theme as BundledTheme };
  }
}

import { lineTokens, syntaxSource, type SyntaxSource, type Tok } from './highlight';
import { syntaxName } from './themes/catalog';
import { theme } from './themes/theme.svelte';

/** Syntax colours for one-line previews in result lists (references, definitions, project search),
 *  from the diff's highlighter in the current theme. Until a theme's colours are loaded the
 *  previous ones stay (or the text is plain). */
class PreviewColors {
  private loaded = $state.raw<SyntaxSource | null>(null);
  private loading: string | null = null;

  private get source(): SyntaxSource | null {
    const wanted = theme.current.syntax;
    const name = syntaxName(wanted);
    if (this.loaded?.theme !== name && this.loading !== name) {
      this.loading = name;
      syntaxSource(wanted).then((s) => {
        if (syntaxName(theme.current.syntax) === s.theme) this.loaded = s;
      });
    }
    return this.loaded;
  }

  /** Tokens of `text`, a line of the file at `path`; null when it stays plain. */
  tokens(text: string, path: string): Tok[] | null {
    const source = this.source;
    return source ? lineTokens(source, text, path) : null;
  }
}

export const previewColors = new PreviewColors();

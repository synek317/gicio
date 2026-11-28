// The AI directors, by the name `--driver` takes. Each runs a local CLI signed in with your own
// account; `script` (in record.mjs) needs none.
import { claude } from './claude.mjs';
import { codex } from './codex.mjs';

export const directors = { claude, codex };

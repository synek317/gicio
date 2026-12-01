// The mock backend's list of the repository's files (see `mock.ts`): the fixture's files that exist,
// plus a few unchanged ones so Go to file shows files outside the change too.
import type { Snapshot } from './types';

const UNCHANGED = ['README.md', 'Cargo.toml', 'package.json', 'src/main.rs', 'src/lib.rs', 'src/config/mod.rs', 'src/config/load.rs', 'docs/architecture.md', 'tests/integration.rs'];

export function mockRepoFiles(s: Snapshot, texts: Record<string, unknown>): string[] {
  const deleted = new Set(s.files.filter((f) => f.status === 'deleted').map((f) => f.path));
  const listed = [...s.files.map((f) => f.path), ...Object.keys(texts), ...UNCHANGED].filter((p) => !deleted.has(p));
  return [...new Set(listed)].sort();
}

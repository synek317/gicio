import type { FileSplit } from './types';

/** The ways a review without AI planning is split into steps. */
export const FILE_SPLITS: { id: FileSplit; label: string; hint: string }[] = [
  { id: 'file', label: 'Per file', hint: 'One step per file' },
  { id: 'directory', label: 'Per directory', hint: 'One step per directory with the files right in it' },
  { id: 'library', label: 'Per library', hint: 'One step per Rust crate, .NET project, npm package, Go module, Python package…; files outside any library are a step of their own' },
];

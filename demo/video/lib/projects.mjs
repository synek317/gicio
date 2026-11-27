// The made-up projects the clips review (demo/): their sources, the change, what it should do and the
// script of the "AI" for each.
import fs from 'node:fs';

const task = (dir) => fs.readFileSync(new URL(`../../${dir}/TASK.md`, import.meta.url), 'utf8').trim();

export const projects = {
  /** A bookmark manager in Rust; the change adds tags and search. */
  shelf: { source: 'rust', repo: 'shelf', base: 'main', script: 'shelf-script.js', task: task('rust') },
  /** An inventory in C#; the change adds orders with discounts and coupons. */
  warehouse: { source: 'csharp', repo: 'warehouse', base: 'main', script: 'warehouse-script.js', task: task('csharp') },
};

/** Where the repository seems to be, on screen. */
export const displayRepo = (project) => `~/gicio-demo/${project.repo}`;

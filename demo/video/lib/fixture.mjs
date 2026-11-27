// The diffs the clips review: the demo repositories (demo/setup.sh), dumped by gicio-core itself into
// the format of the browser mock, so the clips always show what gicio makes of the real changes.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { displayRepo, projects } from './projects.mjs';

/** Creates the demo repositories in `workDir` and returns the fixture of every project, by name. */
export function fixtures(repoRoot, workDir) {
  execFileSync(path.join(repoRoot, 'demo/setup.sh'), [workDir], { stdio: 'ignore' });
  return Object.fromEntries(
    Object.entries(projects).map(([name, project]) => {
      const out = path.join(workDir, `${name}-fixture.json`);
      execFileSync('cargo', ['run', '-q', '-p', 'gicio-core', '--example', 'cli', '--', path.join(workDir, project.repo), project.base, 'dump', out], {
        cwd: repoRoot,
        stdio: ['ignore', 'ignore', 'inherit'],
      });
      const fixture = JSON.parse(fs.readFileSync(out, 'utf8'));
      fixture.snapshot.repo = displayRepo(project);
      return [name, fixture];
    }),
  );
}

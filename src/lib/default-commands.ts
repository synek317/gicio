import type { ProjectCommand } from './types';

/** The test runners of the usual ecosystems; mirrors `ProjectCommand::defaults` in gicio-core. */
export const DEFAULT_COMMANDS: ProjectCommand[] = [
  { name: 'cargo test', run: 'cargo test --workspace', touches: ['*.rs', 'Cargo.toml'] },
  { name: 'dotnet test', run: 'dotnet test', touches: ['*.cs', '*.csproj', '*.sln', '*.slnx'] },
  { name: 'npm test', run: 'npm test', touches: ['*.js', '*.jsx', '*.ts', '*.tsx', '*.mjs', '*.cjs', '*.svelte', '*.vue', 'package.json'] },
  { name: 'pytest', run: 'pytest -q --tb=line', touches: ['*.py'] },
  { name: 'go test', run: 'go test ./...', touches: ['*.go', 'go.mod'] },
];

export const defaultCommands = (): ProjectCommand[] => DEFAULT_COMMANDS.map((c) => ({ ...c, touches: [...c.touches] }));

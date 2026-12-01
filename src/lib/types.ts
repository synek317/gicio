import type { CommandErrorPayload } from './app-error';

export type Side = 'old' | 'new';
export type LineKind = 'context' | 'added' | 'removed';
export type FileStatus = 'added' | 'modified' | 'deleted' | 'renamed';
export type MarkStatus = 'accepted' | 'deferred';
export type DiscussionStatus = 'open' | 'resolved';

export interface DiffLine { kind: LineKind; oldNo: number | null; newNo: number | null; text: string }
export interface HunkPart { from: number; to: number }
export interface Hunk { id: string; path: string; oldStart: number; oldLen: number; newStart: number; newLen: number; lines: DiffLine[]; /** set on UI-side slices of a hunk */ baseId?: string }
export interface FileDiff { path: string; oldPath: string | null; status: FileStatus; binary: boolean; hunks: Hunk[] }
export interface HunkRef { id: string; path: string; oldStart: number; oldLen: number; part: HunkPart | null }
export type ChunkOrigin = { kind: 'fallback' } | { kind: 'ai' } | { kind: 'followUp'; discussion: string | null };
export interface Note { path: string; side: Side; line: number; text: string; outdated?: boolean }
/** `group`: the feature the step belongs to; consecutive steps of one feature are shown nested. */
export interface Chunk { id: string; title: string; summary: string; hunks: HunkRef[]; origin: ChunkOrigin; notes: Note[]; group?: string | null }
export interface LineKey { path: string; side: Side; line: number }
export interface Mark extends LineKey { text: string; status: MarkStatus }
export interface AnchorInput { path: string; side: Side; start: number; end: number }
export interface Anchor extends AnchorInput { excerpt: string; outdated?: boolean }
export type Author = { kind: 'human' } | { kind: 'ai'; backend: string } | { kind: 'system' } | { kind: 'remote'; login: string };
/** `change`: for a "code changed" note, the AI change it reports. */
/** `remote`: the comment it is on the pull or merge request (read from there or posted). */
export interface Message { author: Author; kind: 'text' | 'error' | 'codeChanged'; body: string; at: number; change?: string; remote?: number }
/** `dismissed`: left as it is; the code stays and its lines are reviewed like the rest. */
export type ChangeStatus = 'pending' | 'accepted' | 'rejected' | 'dismissed';
/** What one AI job (or tool) changed in the working tree, to look at and keep or undo. */
export interface AgentChange { id: string; title: string; by: string; discussion: string | null; files: string[]; status: ChangeStatus }
/** Which discussion on the pull or merge request a discussion is. */
export type RemoteThread = { kind: 'gitHubReview'; root: number } | { kind: 'gitHubConversation' } | { kind: 'gitLabDiscussion'; id: string };
/** `finding`: the finding (AI review, linter, command) this discussion was started for. */
export interface Discussion { id: string; chunk: string | null; anchor: Anchor | null; status: DiscussionStatus; allowEdits: boolean; messages: Message[]; busy: boolean; remote?: RemoteThread; finding?: { id: string; key: string } }

/** `none`: the review runs without AI. */
export type BackendKind = 'claude' | 'codex' | 'copilot' | 'custom' | 'none';
export type Engine = { kind: 'claude' | 'codex' | 'copilot' | 'none' } | { kind: 'custom'; command: string };
export type Effort = 'low' | 'medium' | 'high' | 'xhigh' | 'max';
export interface AiBackend { engine: Engine; model: string | null; effort: Effort | null; language: string }
export interface InstructionFile { path: string; kind: string; skill: [string, string] | null; native: boolean }
export type JobKind = 'ask' | 'plan' | 'chat' | 'summary' | 'review' | 'aiReview' | 'intentCheck' | 'fix' | 'commit' | 'tool' | 'command';
export type JobStatus = 'queued' | 'running' | 'done' | 'failed' | 'cancelled';
/** `error`: why a failed job failed, in full. */
export interface JobInfo { id: string; kind: JobKind; status: JobStatus; title: string; discussion: string | null; log: string[]; error?: CommandErrorPayload | null }
/** `ask`: the AI answers now; `later`: left for the "resolve later" step; `note`: kept open, without AI. */
/** `ask`: the AI answers now; `note`: a comment it does not answer now (it waits in To do). */
export type SendMode = 'ask' | 'note';
export type StageMode = 'memory' | 'index';
/** What to do with the accepted changes once the review is finished. */
export type FinishAction = 'nothing' | 'stage' | 'commit' | 'amend';
export interface DiffOptions { ignoreWhitespace: boolean }
export type Severity = 'error' | 'warning' | 'info';
export type FindingStatus = 'open' | 'fixing' | 'fixed' | 'dismissed';
/** What the change was supposed to do: written by the reviewer or taken from the commit messages. */
export interface Intent { text: string; source: 'reviewer' | 'commits' }
export type Verdict = 'done' | 'partial' | 'missing' | 'unclear';
export type RequirementStatus = 'open' | 'implementing' | 'implemented' | 'dismissed';
export interface CodeRef { path: string; line: number }
/** One thing the task asks for and how far the change meets it. */
export interface Requirement { id: string; text: string; verdict: Verdict; note: string; evidence: CodeRef[]; status: RequirementStatus }
/** `intent`: a change the task did not ask for. `command`: from the output of the reviewer's
 *  command named in `command` (tests, a linter). */
export interface Finding { id: string; source: 'ai' | 'clippy' | 'dotnet' | 'intent' | 'command'; command?: string; severity: Severity; path: string; side: Side; line: number; endLine: number; title: string; detail: string; status: FindingStatus; outdated?: boolean; code?: string; suggestion?: string | null }
/** The AI reviewer's overall verdict on what it last reviewed (markdown). */
export interface AiConclusions { title: string; text: string; findings: number }
export type ReviewScope = { kind: 'all' } | { kind: 'chunk'; id: string } | { kind: 'file'; path: string } | { kind: 'lines'; path: string; side: Side; start: number; end: number };
export type Tool = 'fmt' | 'clippy' | 'clippyFix' | 'dotnetFormat' | 'dotnetBuild';
/** A command of the reviewer's (settings, Commands): `run` goes to the shell in the repository's
 *  root; offered when the change touches a file matching one of the `touches` globs (always when none). */
export interface ProjectCommand { name: string; run: string; touches: string[] }
/** How a project command went; a failure that points at no changed file is an error instead. */
export interface CommandReport { message: string; passed: boolean }
export interface Symbol { name: string; kind: number; start: number; end: number }
/** How many review steps the AI should plan. */
export type StepCount = { kind: 'few' | 'balanced' | 'many' } | { kind: 'custom'; wish: string };
/** How the steps are split when the AI does not plan them: one per file, directory or library. */
export type FileSplit = 'file' | 'directory' | 'library';

export interface Snapshot {
  version: number;
  repo: string;
  baseRef: string;
  baseCommit: string;
  backend: AiBackend;
  files: FileDiff[];
  chunks: Chunk[];
  marks: Mark[];
  discussions: Discussion[];
  chat: Message[];
  findings: Finding[];
  changes: AgentChange[];
  diffOptions: DiffOptions;
  stageMode: StageMode;
  summary: Message | null;
  chatBusy: boolean;
  summaryBusy: boolean;
  planning: boolean;
  plannedByAi: boolean;
  stepCount: StepCount;
  fileSplit: FileSplit;
  canUndo: boolean;
  notice: string | null;
  lastChunk: string | null;
  instructions: InstructionFile[];
  intent: Intent | null;
  requirements: Requirement[];
  /** The change was checked against the task (an empty list then means nothing could be checked). */
  intentChecked: boolean;
  /** The code changed since that check. */
  intentStale: boolean;
  checkingIntent: boolean;
  intentError: string | null;
  /** The pull or merge request under review, when the review was opened from its URL. */
  pullRequest?: PullRequestInfo | null;
  aiConclusions?: AiConclusions | null;
}

/** A GitHub pull request or GitLab merge request; the title only when `gh` or `glab` is installed. */
export interface PullRequestInfo { url: string; title: string | null }
/** A request checked out in its own review copy: review everything since `base` in `repo`. */
export interface PreparedPullRequest { repo: string; base: string; info: PullRequestInfo; description: string | null; warning: string | null }

/** How a missing language server gets installed; `available` when gicio can run the installer itself. */
export interface LspInstall { command: string; available: boolean; prerequisite: string }
/** The language server's state, which server it is (rust-analyzer, csharp-ls), the file extensions it
 *  understands and, when it is missing, how to install it. */
export type LspStatus = ({ state: 'off' | 'missing' | 'installing' | 'starting' | 'ready' } | { state: 'indexing' | 'failed'; detail: string }) & {
  server: string | null;
  extensions: string[];
  install: LspInstall | null;
};
export interface SourceLocation { absPath: string; repoPath: string | null; line: number; character: number; preview: string | null }
export interface LaunchArgs { repo: string | null; since: string | null; pullRequest?: string | null; start: boolean; fresh: boolean; warning: string | null }
export interface FileTexts { old: string; new: string; binary: boolean }

/** A project search; `include` / `exclude` are comma-separated globs. */
export interface SearchQuery { pattern: string; caseSensitive: boolean; wholeWord: boolean; regex: boolean; include: string; exclude: string }
/** A line with matches. `line` is 1-based; `column` / `length` (UTF-16) are the first match in the whole
 *  line; `ranges` mark the matches inside `preview`, which is cut around them. */
export interface LineHit { line: number; column: number; length: number; preview: string; ranges: [number, number][]; matches: number }
export interface FileHits { path: string; absPath: string; lines: LineHit[] }
export interface SearchResults { files: FileHits[]; matches: number; truncated: boolean }

export type Forge = 'github' | 'gitlab';
/** A file changed in the request's review copy on top of its latest commit. */
export interface LocalChange { path: string; oldPath: string | null; kind: 'added' | 'modified' | 'deleted' | 'renamed' }
/** What the forge says about a request: who opened it and the branch it comes from. */
export interface RequestDetails { author: { username: string }; project: string; branch: string; fork: boolean; open: boolean }
/** `stale` when the request has commits the review copy does not show. */
export interface HandBackInfo { label: string; forge: Forge; changes: LocalChange[]; details: RequestDetails | null; detailsError: string | null; stale: boolean; suggestedBranch: string }
/** How the reviewer wraps up a request's review, once confirmed. */
export type HandBackPlan =
  | { kind: 'approve'; note: string | null }
  | { kind: 'suggest'; note: string | null }
  | { kind: 'newRequest'; message: string; branch: string; title: string };
/** What happened on the forge, step by step, and the new request's address when one was opened. */
export interface HandedBack { done: string[]; link: string | null; snapshot: Snapshot }

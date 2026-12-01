import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { toAppError } from './app-error';
import type { FileSplit, SearchQuery, SearchResults, LaunchArgs, DiffOptions, FileDiff, FindingStatus, FinishAction, RequirementStatus, ReviewScope, StageMode, Symbol, Tool, AiBackend, AnchorInput, FileTexts, HandBackInfo, HandBackPlan, HandedBack, JobInfo, LineKey, LspStatus, MarkStatus, PreparedPullRequest, PullRequestInfo, SendMode, Snapshot, SourceLocation, CommandReport, StepCount, DiscussionStatus } from './types';

export const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

/** A failure rejects with an `AppError`: the whole chain of causes, and the failed program if any. */
async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    if (!inTauri) return await ((await import('./mock')).mockInvoke(cmd, args) as Promise<T>);
    return await invoke<T>(cmd, args);
  } catch (e) {
    throw toAppError(e);
  }
}

export const api = {
  /** `resume`: the name of the kept review to continue (see `kept-reviews.ts`). */
  openSession: (repo: string, base: string, backend: AiBackend, stageMode: StageMode, intent: string | null, fresh: boolean, pullRequest: PullRequestInfo | null = null, resume: string | null = null) =>
    call<Snapshot>('open_session', { repo, base, backend, stageMode, intent, fresh, pullRequest, resume }),
  preparePullRequest: (url: string, candidates: string[]) => call<PreparedPullRequest>('prepare_pull_request', { url, candidates }),
  syncPullRequestComments: () => call<{ added: number; snapshot: Snapshot }>('sync_pull_request_comments'),
  postToPullRequest: (discussion: string, message: number) => call<Snapshot>('post_to_pull_request', { discussion, message }),
  pullRequestHandBackInfo: () => call<HandBackInfo>('pull_request_hand_back_info'),
  /** Acts on the forge (approve, suggestions, new request): only after the reviewer confirmed it. */
  handBackPullRequest: (plan: HandBackPlan) => call<HandedBack>('hand_back_pull_request', { plan }),
  suggestReviewCommitMessage: () => call<string>('suggest_review_commit_message'),
  getSession: () => call<Snapshot>('get_session'),
  launchArgs: () => call<LaunchArgs | null>('launch_args'),
  refresh: () => call<Snapshot>('refresh'),
  listRefs: (repo: string) => call<string[]>('list_refs', { repo }),
  fileTexts: (path: string) => call<FileTexts>('file_texts', { path }),
  readFile: (absPath: string) => call<string>('read_file', { absPath }),
  setMarks: (keys: LineKey[], status: MarkStatus | null) => call<Snapshot>('set_marks', { keys, status }),
  undo: () => call<Snapshot>('undo'),
  resetReview: () => call<Snapshot>('reset_review'),
  saveFile: (path: string, text: string, after: string | null) => call<Snapshot>('save_file', { path, text, after }),
  renameFile: (from: string, to: string, after: string | null) => call<Snapshot>('rename_file', { from, to, after }),
  duplicateFile: (from: string, to: string, after: string | null) => call<Snapshot>('duplicate_file', { from, to, after }),
  deleteFile: (path: string, after: string | null) => call<Snapshot>('delete_file', { path, after }),
  planAi: (steps: StepCount) => call<Snapshot>('plan_ai', { steps }),
  replanAi: (steps: StepCount) => call<Snapshot>('replan_ai', { steps }),
  createDiscussion: (chunk: string | null, anchor: AnchorInput | null, allowEdits: boolean) => call<string>('create_discussion', { chunk, anchor, allowEdits }),
  sendMessage: (discussion: string, body: string, mode: SendMode, allowEdits: boolean | null) => call<Snapshot>('send_message', { discussion, body, mode, allowEdits }),
  listJobs: () => call<JobInfo[]>('list_jobs'),
  cancelJob: (id: string) => call<void>('cancel_job', { id }),
  setBackend: (backend: AiBackend) => call<Snapshot>('set_backend', { backend }),
  aiTools: () => call<Record<string, boolean>>('ai_tools'),
  aiModels: (program: string) => call<string[]>('ai_models', { program }),
  getAppSettings: () => call<unknown>('get_app_settings'),
  saveAppSettings: (settings: unknown) => call<void>('save_app_settings', { settings }),
  chatSend: (body: string, allowEdits: boolean) => call<Snapshot>('chat_send', { body, allowEdits }),
  summarize: () => call<void>('summarize'),
  clearChat: () => call<Snapshot>('clear_chat'),
  answerComments: () => call<Snapshot>('answer_comments'),
  exportReview: () => call<string>('export_review'),
  /** Starts the review in the background; the id of the job doing it. */
  aiReview: (scope: ReviewScope, focus: string | null) => call<string>('ai_review', { scope, focus }),
  setFindingsStatus: (ids: string[], status: FindingStatus) => call<Snapshot>('set_findings_status', { ids, status }),
  fixFindings: (ids: string[]) => call<Snapshot>('fix_findings', { ids }),
  applySuggestion: (id: string, after: string | null) => call<Snapshot>('apply_suggestion', { id, after }),
  setIntent: (intent: string | null) => call<Snapshot>('set_intent', { intent }),
  checkIntent: () => call<Snapshot>('check_intent'),
  setRequirementStatus: (ids: string[], status: RequirementStatus) => call<Snapshot>('set_requirement_status', { ids, status }),
  implementRequirements: (ids: string[]) => call<Snapshot>('implement_requirements', { ids }),
  suggestCommitMessage: () => call<string>('suggest_commit_message'),
  stageAccepted: () => call<void>('stage_accepted'),
  lastCommitMessage: () => call<string>('last_commit_message'),
  finishReview: (action: FinishAction, message: string | null) => call<[string, Snapshot]>('finish_review', { action, message }),
  quitApp: () => call<void>('quit_app'),
  runTool: (tool: Tool) => call<string>('run_tool', { tool }),
  /** Runs the reviewer's command of that name (from the saved settings) as a job they can stop. */
  runProjectCommand: (name: string) => call<CommandReport>('run_project_command', { name }),
  setDiffOptions: (options: DiffOptions) => call<Snapshot>('set_diff_options', { options }),
  setStageMode: (mode: StageMode) => call<Snapshot>('set_stage_mode', { mode }),
  planByFiles: (split: FileSplit) => call<Snapshot>('plan_by_files', { split }),
  setLastChunk: (chunk: string | null) => call<void>('set_last_chunk', { chunk }),
  writeTextFile: (path: string, text: string) => call<void>('write_text_file', { path, text }),
  lspPrepareRename: (path: string, line: number, character: number) => call<string | null>('lsp_prepare_rename', { path, line, character }),
  lspRename: (path: string, line: number, character: number, newName: string, keepAccepted: boolean, after: string | null) =>
    call<{ files: number; edits: number }>('lsp_rename', { path, line, character, newName, keepAccepted, after }),
  lspSymbols: (path: string) => call<Symbol[]>('lsp_symbols', { path }),
  changeDiff: (id: string) => call<FileDiff[]>('change_diff', { id }),
  acceptChange: (id: string) => call<Snapshot>('accept_change', { id }),
  rejectChange: (id: string) => call<[Snapshot, string[]]>('reject_change', { id }),
  dismissChange: (id: string) => call<Snapshot>('dismiss_change', { id }),
  setDiscussionStatus: (discussion: string, status: DiscussionStatus) => call<Snapshot>('set_discussion_status', { discussion, status }),
  deleteDiscussion: (discussion: string) => call<Snapshot>('delete_discussion', { discussion }),
  lspStatus: () => call<LspStatus>('lsp_status'),
  lspInstall: () => call<null>('lsp_install'),
  lspRestart: () => call<null>('lsp_restart'),
  lspHover: (path: string, line: number, character: number) => call<string | null>('lsp_hover', { path, line, character }),
  lspDefinition: (path: string, line: number, character: number) => call<SourceLocation[]>('lsp_definition', { path, line, character }),
  lspReferences: (path: string, line: number, character: number) => call<SourceLocation[]>('lsp_references', { path, line, character }),
  searchProject: (query: SearchQuery) => call<SearchResults>('search_project', { query }),
  /** Every file of the repository git lists (tracked and untracked, not ignored), repo-relative. */
  repoFiles: () => call<string[]>('repo_files'),
};

export function onSession(cb: (s: Snapshot) => void): () => void {
  if (!inTauri) return () => {};
  let unlisten: (() => void) | null = null;
  listen<Snapshot>('session', (e) => cb(e.payload)).then((u) => (unlisten = u));
  return () => unlisten?.();
}

export function onJobs(cb: (jobs: JobInfo[]) => void, onLog: (id: string, line: string) => void): () => void {
  if (!inTauri) return () => {};
  const offs: (() => void)[] = [];
  listen<JobInfo[]>('jobs', (e) => cb(e.payload)).then((u) => offs.push(u));
  listen<{ id: string; line: string }>('job-log', (e) => onLog(e.payload.id, e.payload.line)).then((u) => offs.push(u));
  return () => offs.forEach((f) => f());
}

/** Files changed on disk outside gicio and the diff was re-read. */
export function onWorktreeChanged(cb: (files: string[]) => void): () => void {
  if (!inTauri) return () => {};
  let unlisten: (() => void) | null = null;
  listen<{ files: string[] }>('worktree-changed', (e) => cb(e.payload.files)).then((u) => (unlisten = u));
  return () => unlisten?.();
}

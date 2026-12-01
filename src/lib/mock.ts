// Browser-only stand-in for the Tauri backend, so the UI can be developed with `npm run dev`.
// Loads a snapshot dumped by `cargo run -p gicio-core --example cli -- <repo> <base> dump static/dev-fixture.json`.
import { compileFind, matchRanges } from './find-query';
import { keyOf } from './keys';
import { mockFileOp } from './mock-files';
import { mockRepoFiles } from './mock-repo-files';
import type { FileHits, FileTexts, JobInfo, LineKey, LspStatus, Mark, MarkStatus, SearchQuery, SearchResults, Snapshot } from './types';

interface Fixture { snapshot: Snapshot; texts: Record<string, FileTexts>; jobs?: JobInfo[] }

let fixture: Fixture | null = null;
let undo: Mark[][] = [];
/** Launch arguments are handed out once, as in the backend. */
let launchGiven = false;
/** `?lsp=missing` (or `?lsp=noinstaller`) shows the prompt for a missing csharp-ls. */
const lspParam = typeof location === 'undefined' ? null : new URLSearchParams(location.search).get('lsp');
let mockLsp: LspStatus = lspParam
  ? { state: 'missing', server: 'csharp-ls', extensions: ['cs'], install: { command: 'dotnet tool update --global csharp-ls', available: lspParam !== 'noinstaller', prerequisite: 'the .NET SDK (https://dot.net)' } }
  : { state: 'off', server: null, extensions: [], install: null };

async function load(): Promise<Fixture> {
  fixture ??= upgrade(await (await fetch('/dev-fixture.json')).json());
  return fixture!;
}

/** A fixture dumped before threads were called discussions has them under the older names. */
function upgrade(f: Fixture & { snapshot: { threads?: Snapshot['discussions'] }; jobs?: (JobInfo & { thread?: string | null })[] }): Fixture {
  const { threads, ...snapshot } = f.snapshot;
  f.snapshot = { ...snapshot, discussions: snapshot.discussions ?? threads ?? [] } as Snapshot;
  for (const j of f.jobs ?? []) if (j.discussion === undefined) j.discussion = j.thread ?? null;
  return f;
}

function lineText(s: Snapshot, k: LineKey): string | null {
  const f = s.files.find((f) => f.path === k.path);
  for (const h of f?.hunks ?? [])
    for (const l of h.lines) {
      if (k.side === 'new' && l.kind === 'added' && l.newNo === k.line) return l.text;
      if (k.side === 'old' && l.kind === 'removed' && l.oldNo === k.line) return l.text;
    }
  return null;
}

export async function mockInvoke(cmd: string, args: Record<string, any> = {}): Promise<unknown> {
  const fx = await load();
  const s = fx.snapshot;
  s.findings ??= [];
  s.diffOptions ??= { ignoreWhitespace: false };
  s.stageMode ??= 'memory';
  s.stepCount ??= { kind: 'balanced' };
  s.fileSplit ??= 'file';
  s.changes ??= [];
  s.intent ??= null;
  s.requirements ??= [];
  s.intentChecked ??= false;
  s.intentStale ??= false;
  s.checkingIntent ??= false;
  s.intentError ??= null;
  const bump =() => ({ ...s, version: ++s.version, canUndo: undo.length > 0 });
  switch (cmd) {
    case 'open_session':
      if (args.fresh) {
        s.marks = [];
        s.discussions = [];
        s.intent = null;
        undo = [];
      }
      if (args.intent) s.intent = { text: args.intent, source: 'reviewer' };
      if (args.pullRequest) s.pullRequest = args.pullRequest;
      s.backend = args.backend;
      // `?empty` simulates a repository without changes.
      return new URLSearchParams(location.search).has('empty') ? { ...bump(), files: [], chunks: [] } : bump();
    case 'set_intent':
      s.intent = args.intent ? { text: args.intent, source: 'reviewer' } : null;
      s.requirements = [];
      s.intentChecked = false;
      s.intentStale = false;
      s.findings = s.findings.filter((f) => f.source !== 'intent');
      return bump();
    case 'check_intent':
      mockIntentCheck(s);
      return bump();
    case 'set_requirement_status':
      s.requirements = s.requirements.map((r) => (args.ids.includes(r.id) ? { ...r, status: args.status } : r));
      return bump();
    case 'implement_requirements':
      s.requirements = s.requirements.map((r) => (args.ids.includes(r.id) ? { ...r, status: 'implemented' } : r));
      s.intentStale = true;
      return bump();
    case 'get_session':
    case 'refresh':
      return bump();
    case 'launch_args': {
      // Simulates `gicio PATH|URL [--since REF] [--start] [--fresh]` with `?repo=…&pr=…&since=…&start&fresh`.
      const q = new URLSearchParams(location.search);
      if (launchGiven || !q.get('repo')) return null;
      launchGiven = true;
      return { repo: q.get('repo'), since: q.get('since'), start: q.has('start'), fresh: q.has('fresh'), pullRequest: q.get('pr'), warning: null };
    }
    case 'list_refs':
      return ['main', 'HEAD~1'];
    case 'prepare_pull_request':
      return { repo: s.repo, base: 'refs/worktree/gicio-base', info: { url: args.url, title: 'Add warehouse transfers' }, description: 'Add warehouse transfers\n\nMoves stock between warehouses.', warning: null };
    case 'file_texts':
      return fx.texts[args.path];
    case 'set_marks': {
      const map = new Map(s.marks.map((m) => [keyOf(m.path, m.side, m.line), m]));
      const prev: Mark[] = [...map.values()];
      for (const k of args.keys as LineKey[]) {
        const text = lineText(s, k);
        if (text == null) continue;
        if (args.status) map.set(keyOf(k.path, k.side, k.line), { ...k, text, status: args.status as MarkStatus });
        else map.delete(keyOf(k.path, k.side, k.line));
      }
      undo.push(prev);
      s.marks = [...map.values()];
      return bump();
    }
    case 'undo':
      s.marks = undo.pop() ?? s.marks;
      return bump();
    case 'sync_pull_request_comments': {
      if (s.discussions.some((t) => t.remote)) return { added: 0, snapshot: bump() };
      const f = s.files[0];
      const line = f.hunks[0]?.lines.find((l) => l.newNo)?.newNo ?? 1;
      s.discussions.push({ id: 't-remote', chunk: null, anchor: { path: f.path, side: 'new', start: line, end: line, excerpt: '' }, status: 'open', allowEdits: true, busy: false, remote: { kind: 'gitHubReview', root: 501 },
        messages: [{ author: { kind: 'remote', login: 'octocat' }, kind: 'text', body: 'Why is this needed?', at: Date.now() / 1000, remote: 501 }] });
      return { added: 1, snapshot: bump() };
    }
    case 'post_to_pull_request': {
      // `?postfail`: the forge cannot be reached (the comment stays here, with Retry).
      if (new URLSearchParams(location.search).has('postfail')) throw new Error('gh: error connecting to api.github.com');
      const t = s.discussions.find((t) => t.id === args.discussion)!;
      t.messages[args.message].remote = 900 + args.message;
      t.remote ??= { kind: 'gitHubReview', root: 900 + args.message };
      return bump();
    }
    case 'pull_request_hand_back_info': {
      // `?fork`: a request from a fork; `?nochanges`: a clean review copy; `?stale`: the request moved on.
      const q = new URLSearchParams(location.search);
      const url = s.pullRequest?.url ?? '';
      const gitlab = url.includes('/-/merge_requests/');
      const n = url.match(/(\d+)$/)?.[1] ?? '1';
      const project = url.replace(/^https?:\/\/[^/]+\//, '').replace(/\/(-\/merge_requests|pull)\/\d+$/, '');
      return {
        label: gitlab ? `MR !${n}` : `PR #${n}`,
        forge: gitlab ? 'gitlab' : 'github',
        changes: q.has('nochanges') ? [] : [{ path: 'src/Warehouse.cs', oldPath: null, kind: 'modified' }, { path: 'src/TransferTests.cs', oldPath: null, kind: 'added' }],
        details: { author: { username: 'ann' }, project: q.has('fork') ? 'someone/fork' : project, branch: 'feature/transfers', fork: q.has('fork'), open: true },
        detailsError: null,
        stale: q.has('stale'),
        suggestedBranch: `review/${gitlab ? 'mr' : 'pr'}-${n}`,
      };
    }
    case 'suggest_review_commit_message':
      return 'Cover transfers within one warehouse\n\nSuggested while reviewing.';
    case 'hand_back_pull_request': {
      // Nothing leaves the browser: the mock only says what the backend would have done.
      const p = args.plan;
      const gitlab = (s.pullRequest?.url ?? '').includes('/-/merge_requests/');
      const link = p.kind === 'newRequest' ? (gitlab ? 'https://gitlab.com/acme/shop/-/merge_requests/99' : 'https://github.com/acme/shop/pull/99') : null;
      const done =
        p.kind === 'approve' ? ['Mock: approved'] :
        p.kind === 'suggest' ? ['Mock: posted 3 suggestion(s) on lines', 'Mock: posted a comment with 1 change(s) that could not go on lines of the diff'] :
        [`Mock: committed abc1234567 and pushed it to the new branch ${p.branch}`, `Mock: opened ${link} into feature/transfers`, 'Mock: assigned it to ann'];
      if (new URLSearchParams(location.search).has('handbackfail')) throw new Error(`${done[0]}. But then: mock failure`);
      (window as any).__handBack = p;
      return { done, link, snapshot: bump() };
    }
    case 'create_discussion': {
      const id = `t${s.discussions.length + 100}`;
      s.discussions.push({ id, chunk: args.chunk, anchor: args.anchor ? { ...args.anchor, excerpt: '' } : null, status: 'open', allowEdits: args.allowEdits, messages: [], busy: false });
      return id;
    }
    case 'send_message': {
      const t = s.discussions.find((t) => t.id === args.discussion)!;
      t.messages.push({ author: { kind: 'human' }, kind: 'text', body: args.body, at: Date.now() / 1000 });
      t.status = 'open';
      if (args.mode === 'ask') {
        t.messages.push({ author: { kind: 'ai', backend: 'mock' }, kind: 'text', body: 'Mock answer with `code` and\n\n```rust\nfn x() {}\n```', at: Date.now() / 1000 });
        // Pretend the AI edited the first file.
        const id = `a${s.changes.length + 1}`;
        const path = s.files[0].path;
        s.changes.push({ id, title: args.body.slice(0, 60), by: 'mock', discussion: t.id, files: [path], status: 'pending' });
        t.messages.push({ author: { kind: 'system' }, kind: 'codeChanged', body: `Code changed in \`${path}\` (shown right after this step).`, at: Date.now() / 1000, change: id });
      }
      return bump();
    }
    case 'set_discussion_status':
      s.discussions.find((t) => t.id === args.discussion)!.status = args.status;
      return bump();
    case 'delete_discussion': {
      const d = s.discussions.find((t) => t.id === args.discussion);
      if (!d) throw new Error('no such discussion');
      if (d.busy) throw new Error('AI is still working on this discussion');
      if (d.finding) for (const f of s.findings.filter((f) => f.id === d.finding!.id && f.status === 'open')) f.status = 'dismissed';
      for (const c of s.changes.filter((c) => c.discussion === d.id)) c.discussion = null;
      s.discussions = s.discussions.filter((t) => t !== d);
      return bump();
    }
    case 'plan_ai':
    case 'replan_ai':
      // Pretend the AI found two features, the first one in two steps.
      s.chunks.forEach((c, i) => (c.group = i < 2 ? 'Feature one' : i < 4 ? 'Feature two' : null));
      s.plannedByAi = true;
      s.stepCount = args.steps;
      return bump();
    case 'list_jobs':
      return fx.jobs ?? [];
    case 'cancel_job':
      return null;
    case 'chat_send':
      s.chat = [...(s.chat ?? []), { author: { kind: 'human' }, kind: 'text', body: args.body, at: Date.now() / 1000 }, { author: { kind: 'ai', backend: 'mock' }, kind: 'text', body: 'Mock chat answer.', at: Date.now() / 1000 }];
      return bump();
    case 'summarize':
      s.summary = { author: { kind: 'ai', backend: 'mock' }, kind: 'text', body: '**What it does**\n- Mock summary.', at: Date.now() / 1000 };
      bump();
      return null;
    case 'clear_chat':
      s.chat = [];
      return bump();
    case 'change_diff': {
      const f = s.files[0];
      const h = f.hunks[0];
      return [{ ...f, status: 'modified', hunks: [{ ...h, lines: [{ kind: 'removed', oldNo: 4, newNo: null, text: 'use std::fmt;' }, ...h.lines.slice(0, 6)] }] }];
    }
    case 'accept_change':
    case 'reject_change':
    case 'dismiss_change': {
      const c = s.changes.find((c) => c.id === args.id)!;
      if (c.status !== 'pending') throw new Error(`this AI change was already ${c.status}`);
      c.status = cmd === 'accept_change' ? 'accepted' : cmd === 'reject_change' ? 'rejected' : 'dismissed';
      return cmd === 'reject_change' ? [bump(), []] : bump();
    }
    case 'answer_comments':
      for (const t of s.discussions.filter((t) => t.status === 'open' && t.messages.findLast((m: any) => m.kind === 'text')?.author.kind === 'human')) {
        t.messages.push({ author: { kind: 'ai', backend: 'mock' }, kind: 'text', body: 'Mock: answered.', at: Date.now() / 1000 });
      }
      return bump();
    case 'export_review':
      return '# Review (mock)';
    case 'ai_review':
      mockAiReview(s);
      return 'mock-job';
    case 'apply_suggestion':
      s.findings = s.findings.map((f) => (f.id === args.id ? { ...f, status: 'fixed' } : f));
      return bump();
    case 'run_tool':
      return null;
    case 'run_project_command':
      return { message: `${args.name} passed`, passed: true };
    case 'set_findings_status':
      s.findings = (s.findings ?? []).map((f) => (args.ids.includes(f.id) ? { ...f, status: args.status } : f));
      return bump();
    case 'fix_findings':
      s.findings = (s.findings ?? []).map((f) => (args.ids.includes(f.id) ? { ...f, status: 'fixing' } : f));
      return bump();
    case 'suggest_commit_message':
      return 'Add mock commit message\n\nBody.';
    case 'stage_accepted':
    case 'quit_app':
      return null;
    case 'last_commit_message':
      return 'Previous mock commit\n\nBody.';
    case 'finish_review':
      return [`Mock: ${args.action}`, bump()];
    case 'set_stage_mode':
      s.stageMode = args.mode;
      return bump();
    case 'set_last_chunk':
      return null;
    case 'plan_by_files':
      s.plannedByAi = false;
      s.fileSplit = args.split;
      return bump();
    case 'set_diff_options':
      s.diffOptions = args.options;
      return bump();
    case 'lsp_symbols':
      return [];
    case 'ai_models':
      return args.program === 'claude' ? ['fable', 'opus', 'sonnet'] : [];
    case 'ai_tools':
      return { claude: true, codex: false, copilot: false };
    case 'set_backend':
      s.backend = args.backend;
      return bump();
    case 'lsp_status':
      return mockLsp;
    case 'lsp_install':
      mockLsp = { ...mockLsp, state: 'installing', install: null };
      await new Promise((r) => setTimeout(r, 1500));
      mockLsp = { ...mockLsp, state: 'ready' };
      return null;
    case 'lsp_restart':
      mockLsp = { ...mockLsp, state: 'ready', install: null };
      return null;
    case 'reset_review':
      s.marks = [];
      s.discussions = [];
      undo = [];
      return bump();
    case 'read_file': {
      const path = Object.keys(fx.texts).find((p) => String(args.absPath).endsWith('/' + p));
      if (!path) throw new Error('mock: file not in fixture');
      return fx.texts[path].new;
    }
    case 'save_file':
      fx.texts[args.path] = { ...fx.texts[args.path], new: args.text };
      return bump();
    case 'rename_file':
    case 'duplicate_file':
    case 'delete_file':
      return mockFileOp(fx, s, cmd, args);
    case 'repo_files':
      return mockRepoFiles(s, fx.texts);
    case 'search_project':
      return mockSearch(fx, s.repo, args.query as SearchQuery);
    default:
      throw new Error(`mock: ${cmd} not supported`);
  }
}

/** Pretends the AI reviewed the whole change: a verdict and a finding with code to apply. The real one
 *  arrives later; here it shows after the next reload (r). */
function mockAiReview(s: Snapshot) {
  const f = s.files.find((f) => f.hunks.some((h) => h.lines.some((l) => l.kind === 'added')));
  const l = f?.hunks.flatMap((h) => h.lines).find((l) => l.kind === 'added' && l.newNo != null);
  s.findings = s.findings.filter((x) => x.source !== 'ai');
  if (f && l) s.findings.push({ id: 'f800', source: 'ai', severity: 'warning', path: f.path, side: 'new', line: l.newNo!, endLine: l.newNo!, title: 'Imports more than it uses', detail: 'Only part of this import is used below.', status: 'open', code: l.text, suggestion: l.text.replace(/\s*$/, ' // trimmed') });
  s.aiConclusions = { title: 'AI review of the whole change', text: '- Mostly ready; the logic is sound.\n- One import to clean up.\n- Look at the error handling in the timer first.', findings: f && l ? 1 : 0 };
}

/** Pretends the AI compared the change with the task, pointing at real lines of the fixture. */
function mockIntentCheck(s: Snapshot) {
  const added = s.files.flatMap((f) => f.hunks.flatMap((h) => h.lines.filter((l) => l.newNo != null && l.kind === 'added').map((l) => ({ path: f.path, line: l.newNo! }))));
  const [first, second] = [added[0], added[Math.floor(added.length / 2)]];
  s.requirements = [
    { id: 'q1', text: 'Show the time left until the next break', verdict: 'done', note: 'The countdown is formatted and refreshed every second.', evidence: first ? [first] : [], status: 'open' },
    { id: 'q2', text: 'Let the user pause the timer', verdict: 'partial', note: 'Pausing works, but resuming restarts the countdown from the beginning.', evidence: second ? [second] : [], status: 'open' },
    { id: 'q3', text: 'Remember the settings between runs', verdict: 'missing', note: 'Nothing writes the settings to disk.', evidence: [], status: 'open' },
    { id: 'q4', text: 'Use less than 1% of the CPU', verdict: 'unclear', note: 'The code cannot tell; measure it while the timer runs.', evidence: [], status: 'open' },
  ];
  s.intentChecked = true;
  s.intentStale = false;
  s.findings = s.findings.filter((f) => f.source !== 'intent');
  if (second) s.findings.push({ id: 'f900', source: 'intent', severity: 'warning', path: second.path, side: 'new', line: second.line, endLine: second.line, title: 'Unrelated logging helper', detail: 'Adds a logging helper the task does not mention and nothing here needs.', status: 'open' });
}

/** Rough stand-in for the globs of a project search: `*.ext` by extension, anything else by substring. */
function globHit(list: string, path: string): boolean | null {
  const parts = list.split(',').map((p) => p.trim()).filter(Boolean);
  if (!parts.length) return null;
  return parts.some((p) => (p.startsWith('*.') ? path.endsWith(p.slice(1)) : path.includes(p.replace(/\*+/g, ''))));
}

/** Project search over the files of the fixture (new side). */
function mockSearch(fx: Fixture, repo: string, q: SearchQuery): SearchResults {
  const re = compileFind({ query: q.pattern, caseSensitive: q.caseSensitive, wholeWord: q.wholeWord, regex: q.regex });
  const files: FileHits[] = [];
  let matches = 0;
  for (const [path, t] of Object.entries(fx.texts).sort(([a], [b]) => a.localeCompare(b))) {
    if (globHit(q.include, path) === false || globHit(q.exclude, path) === true || t.binary) continue;
    const lines = t.new.split('\n').flatMap((text, i) => {
      const found = matchRanges(text, re, q.wholeWord);
      if (!found.length) return [];
      const indent = text.length - text.trimStart().length;
      const preview = text.trim();
      return [{ line: i + 1, column: found[0][0], length: found[0][1] - found[0][0], preview, ranges: found.map(([a, b]) => [a - indent, b - indent] as [number, number]), matches: found.length }];
    });
    if (!lines.length) continue;
    matches += lines.reduce((n, l) => n + l.matches, 0);
    files.push({ path, absPath: `${repo}/${path}`, lines });
  }
  return { files, matches, truncated: false };
}

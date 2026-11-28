// The backend of the demo: gicio's browser mock (src/lib/mock.ts) for the plain commands, and the
// scripted AI (shelf-script.js) for everything an AI does, with jobs, logs and snapshots pushed as
// events at a human pace, like the real app does. Nothing here talks to a real AI or git.
(() => {
  const script = window.__demoScript;
  const E = window.__demoEdits;
  const L = window.__demoLsp;
  const fx = window.__demoFixture;
  const s = () => fx.snapshot;
  /** Multiplies every wait of the "AI"; the recorder sets it. */
  const pace = () => window.__demoPace ?? 1;
  /** Waits `ms` (times the pace) of on-camera time: while the AI director thinks, off camera
   *  (`__demoLive === false`), the "AI" of gicio waits too, so nothing happens in the cut. */
  async function sleep(ms) {
    let left = ms * pace();
    while (left > 0) {
      const step = Math.min(left, 40);
      await new Promise((r) => setTimeout(r, step));
      if (window.__demoLive !== false) left -= step;
    }
  }
  const now = () => Date.now() / 1000;
  const emit = (event, payload) => window.__demoEmit(event, payload);

  // The mock loads its fixture with fetch; it gets this very object, so the scripted AI and the mock
  // share one snapshot.
  const realFetch = window.fetch.bind(window);
  window.fetch = (input, init) => (String(input?.url ?? input).endsWith('/dev-fixture.json') ? Promise.resolve({ ok: true, json: async () => fx }) : realFetch(input, init));
  let mockModule;
  const mock = async (cmd, args = {}) => (await (mockModule ??= import('/src/lib/mock.ts'))).mockInvoke(cmd, args);
  /** The current snapshot, with a new version, also sent to the UI as the backend does after a change. */
  async function publish() {
    const snap = await mock('get_session');
    emit('session', snap);
    return snap;
  }

  const label = () => {
    const b = s().backend;
    return [b?.engine?.kind ?? 'claude', b?.model].filter(Boolean).join(' · ');
  };
  /** Whether `text` mentions `piece`, ignoring case. */
  const mentions = (text, piece) => text.toLowerCase().includes(piece.toLowerCase());
  const aiMessage = (body) => ({ author: { kind: 'ai', backend: label() }, kind: 'text', body, at: now() });

  // Jobs: what the AI is doing, with its log, as the status bar and the conversations show it.
  const jobs = [];
  const emitJobs = () => emit('jobs', jobs.map((j) => ({ ...j, log: [...j.log] })));
  function startJob(kind, title, thread = null) {
    const job = { id: `j${jobs.length + 1}`, kind, status: 'running', title, thread, log: [] };
    jobs.push(job);
    emitJobs();
    return job;
  }
  function log(job, line) {
    job.log.push(line);
    emit('job-log', { id: job.id, line });
  }
  async function stream(job, lines, ms = 420) {
    log(job, `▶ started (${label()})`);
    for (const line of lines) {
      await sleep(ms);
      log(job, line);
    }
  }
  function endJob(job) {
    job.status = 'done';
    emitJobs();
  }
  /** Runs `work` after the command returned, like the backend's background jobs. */
  const later = (work) => setTimeout(() => work().catch((e) => console.error('demo backend:', e)), 0);

  const finding = (source, f, id) => {
    const line = E.lineAt(f.path, f.at) ?? 1;
    return { id, source, severity: f.severity ?? 'warning', path: f.path, side: 'new', line, endLine: line, title: f.title, detail: f.detail, status: 'open' };
  };
  let findingSeq = 0;
  const addFindings = (source, list) => s().findings.push(...list.map((f) => finding(source, f, `f${++findingSeq}`)));

  // Planning: the steps stream in one by one; what is not planned yet stays one step per file.
  async function planAi(args) {
    const st = s();
    const byFile = st.chunks.filter((c) => c.origin.kind === 'fallback');
    const refs = new Map(byFile.flatMap((c) => c.hunks.map((r) => [r.id, r])));
    const taken = new Set();
    const hunksOf = (step) =>
      step.hunks.flatMap(({ path, has }) =>
        st.files
          .filter((f) => f.path === path)
          .flatMap((f) => f.hunks)
          .filter((h) => !taken.has(h.id) && (!has || h.lines.some((l) => l.kind !== 'context' && l.text.includes(has))))
          .map((h) => (taken.add(h.id), refs.get(h.id))),
      );
    const rest = () => byFile.map((c) => ({ ...c, hunks: c.hunks.filter((r) => !taken.has(r.id)) })).filter((c) => c.hunks.length);

    st.planning = true;
    st.stepCount = args.steps;
    const job = startJob('plan', 'Plan review steps');
    await publish();
    await stream(job, script.plan.log);
    const planned = [];
    for (const [i, step] of script.plan.steps.entries()) {
      await sleep(650);
      const notes = step.notes.flatMap((n) => {
        const line = E.lineAt(n.path, n.at);
        return line ? [{ path: n.path, side: 'new', line, text: n.text }] : [];
      });
      planned.push({ id: `p${i + 1}`, title: step.title, summary: step.summary, hunks: hunksOf(step), origin: { kind: 'ai' }, notes, group: step.group ?? null });
      log(job, `📋 ${step.group ? `${step.group} › ` : ''}${step.title}`);
      st.chunks = [...planned, ...rest()];
      await publish();
    }
    st.chunks = [...planned, ...rest()];
    st.planning = false;
    st.plannedByAi = true;
    endJob(job);
    return publish();
  }

  // A question answered now; with "AI may edit code", the scripted edit lands as an AI change.
  async function ask(args) {
    const t = s().threads.find((t) => t.id === args.thread);
    t.messages.push({ author: { kind: 'human' }, kind: 'text', body: args.body, at: now() });
    t.status = 'open';
    t.busy = true;
    if (args.allowEdits != null) t.allowEdits = args.allowEdits;
    const job = startJob('ask', args.body.slice(0, 60), t.id);
    const answer = script.answers.find((a) => mentions(args.body, a.when)) ?? script.fallbackAnswer;
    later(async () => {
      await stream(job, answer.log);
      await sleep(500);
      t.messages.push(aiMessage(answer.answer));
      if (answer.edit && t.allowEdits) changed(t, E.apply(answer.edit, t.id, label()), answer.edit.path);
      t.busy = false;
      endJob(job);
      await publish();
    });
    return mock('get_session');
  }

  function changed(t, change, path) {
    t.messages.push({ author: { kind: 'system' }, kind: 'codeChanged', body: `Code changed in \`${path}\`.`, at: now(), change });
  }

  // "Let the AI handle them": every conversation left for later, as one job.
  async function resolveLater() {
    const threads = s().threads.filter((t) => t.status === 'deferred');
    for (const t of threads) Object.assign(t, { status: 'open', busy: true });
    const job = startJob('review', 'Work through what was left for later');
    later(async () => {
      for (const t of threads) {
        const body = t.messages.find((m) => m.author.kind === 'human')?.body ?? '';
        const answer = script.later.find((a) => mentions(body, a.when)) ?? script.fallbackAnswer;
        await stream(job, answer.log);
        await sleep(500);
        t.messages.push(aiMessage(answer.answer));
        if (answer.edit) changed(t, E.apply(answer.edit, t.id, label()), answer.edit.path);
        t.busy = false;
      }
      endJob(job);
      await publish();
    });
    return mock('get_session');
  }

  async function checkIntent() {
    const st = s();
    const it = script.intent;
    st.checkingIntent = true;
    const job = startJob('intentCheck', 'Check the change against the description');
    later(async () => {
      await stream(job, it.log);
      st.requirements = it.requirements.map((r, i) => ({
        id: `r${i + 1}`,
        text: r.text,
        verdict: r.verdict,
        note: r.note,
        evidence: r.evidence.flatMap((e) => {
          const line = E.lineAt(e.path, e.at);
          return line ? [{ path: e.path, line }] : [];
        }),
        status: 'open',
      }));
      st.findings = st.findings.filter((f) => f.source !== 'intent');
      addFindings('intent', it.beyond);
      Object.assign(st, { intentChecked: true, intentStale: false, checkingIntent: false });
      endJob(job);
      await publish();
    });
    return mock('get_session');
  }

  async function aiReview() {
    const job = startJob('aiReview', 'AI review of everything');
    later(async () => {
      await stream(job, script.aiReview.log);
      addFindings('ai', script.aiReview.findings);
      endJob(job);
      await publish();
    });
    return null;
  }

  async function runTool(args) {
    const tool = script.tools[args.tool];
    if (!tool) return `${args.tool}: nothing to report`;
    const job = startJob('tool', tool.title);
    await stream(job, tool.log, 500);
    // A formatter changes code: its edit is a change to keep or undo, like an AI's.
    if (tool.edit) E.apply(tool.edit, null, tool.title);
    if (tool.findings) {
      s().findings = s().findings.filter((f) => f.source !== tool.source);
      addFindings(tool.source, tool.findings);
    }
    endJob(job);
    await publish();
    return tool.message;
  }

  // "Fix" on findings: each scripted fix lands as an AI change; findings without one stay open.
  async function fixFindings(args) {
    const found = s().findings.filter((f) => args.ids.includes(f.id));
    const fixes = found.map((f) => [f, script.fixes.find((x) => mentions(f.title, x.when))]).filter(([, fix]) => fix);
    for (const [f] of fixes) f.status = 'fixing';
    for (const [f, fix] of fixes) {
      const job = startJob('fix', `Fix: ${f.title}`);
      later(async () => {
        await stream(job, fix.log);
        E.apply(fix.edit, null, label());
        f.status = 'fixed';
        endJob(job);
        await publish();
      });
    }
    return mock('get_session');
  }

  async function acceptChange(args) {
    const change = s().changes.find((c) => c.id === args.id);
    change.status = 'accepted';
    return mock('set_marks', { keys: E.written(args.id), status: 'accepted' });
  }

  async function rejectChange(args) {
    s().changes.find((c) => c.id === args.id).status = 'rejected';
    E.revert(args.id);
    return [await mock('get_session'), []];
  }

  const commands = {
    plan_ai: planAi,
    replan_ai: planAi,
    send_message: (args) => (args.mode === 'ask' ? ask(args) : mock('send_message', args)),
    resolve_later: resolveLater,
    check_intent: checkIntent,
    ai_review: aiReview,
    run_tool: runTool,
    fix_findings: fixFindings,
    accept_change: acceptChange,
    reject_change: rejectChange,
    change_diff: async (args) => E.diff(args.id),
    list_jobs: async () => jobs.map((j) => ({ ...j, log: [...j.log] })),
    suggest_commit_message: async () => script.commitMessage,
    get_app_settings: async () => null,
    save_app_settings: async () => null,
    ai_models: async (args) => (args.program === 'claude' ? ['fable', 'opus', 'sonnet', 'haiku'] : []),
    ai_tools: async () => ({ claude: true, codex: true, copilot: true }),
    lsp_status: async () => ({ state: 'ready', ...script.lsp, install: null }),
    lsp_hover: async (args) => L.hover(args),
    lsp_definition: async (args) => L.definition(args),
    lsp_references: async (args) => L.references(args),
    lsp_prepare_rename: async (args) => L.prepareRename(args),
    lsp_rename: async (args) => {
      const { files, edits, written } = L.rename(args);
      // What the rename wrote counts as the reviewer's own edit.
      await mock('set_marks', { keys: written, status: 'accepted' });
      await publish();
      return { files, edits };
    },
  };

  window.__demoBackend = {
    async invoke(cmd, args) {
      if (window.__demoTrace) console.log(`demo trace: ${cmd} ${JSON.stringify(args ?? {}).slice(0, 160)}`);
      if (commands[cmd]) return commands[cmd](args ?? {});
      try {
        return await mock(cmd, args ?? {});
      } catch (e) {
        console.warn(`demo backend: ${cmd} not supported`, e);
        return null;
      }
    },
  };
})();

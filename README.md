# WARNING!

At this stage, this project (except this and the next paragraps) is a full-ai-slop. Use it at your own risk. Treat it as a proof of concept — although a fully usable and incredibly useful one.

...which is kind of funny, considering that this project exists to deal with the huge amount of changes recently introduced mainly by AI. So, essentially, it's AI slop that prevents AI slop.

Hopefully, one day I'll use it to review its own code and polish it to the point where I feel comfortable removing this warning.

### Small disclaimer

I'm not a vibe coder, and I'm strongly against vibe coding anything production-grade that's not a proof of concept or an experiment.

That doesn't mean I'm against AI, though. Quite the opposite. I believe that responsible use of AI (which, hopefully, this project can make easier) opens up new possibilities and brings real value to us developers.

This project is an exception to my own rules. I started it as an experiment, and I'm surprised (and a bit terrified) by how helpful it turned out to be. That's why I decided to share it.

---

# Gicio

<img src="docs/icon.png" alt="Gicio: a smiling OK hand gesture" width="128" height="128" />

**gicio** is a desktop app for reviewing huge changes, such as a branch an AI agent wrote for you.
Instead of scrolling through a 3000-line diff, you get a queue of small, logically ordered review steps.
You accept code line by line, put things off for later, and ask questions right where you have them.
An AI (Claude Code, Codex, Copilot CLI or any command you like) answers. When you ask, it fixes the code,
and the queue adjusts to its edits. You can also review without any AI at all.

**Works with** the AI coding CLIs you already have, with no API keys of its own:

- **Claude Code** (`claude`)
- **OpenAI Codex CLI** (`codex`), also the one bundled in the ChatGPT desktop app, signed in with your
  ChatGPT plan
- **GitHub Copilot CLI** (`copilot`)
- **anything else** you can run as a command that reads a prompt on stdin and prints the answer, such
  as a local model through `ollama run …`
- **no AI**: you review on your own, file by file, with your own comments instead of AI discussions

So far I have tested it properly only with Claude Code.

## Why "gicio"?

Gicio (roughly "GHEE-cho") is a playful, affectionate way to say "all good" in Polish. It comes from git, which in everyday Polish today means "good" or "OK". A change that passes review is gicio - and the name gives a nod to Git, too.

![Reviewing a step planned by the AI, with an AI note and a discussion in which the AI found a bug and fixed it](docs/screenshots/review.png)

## See it in action

### A whole review, start to finish

A made-up bookmark manager in Rust got a big change from an AI agent. The AI plans the review, and
from there it's a normal review: jumping to definitions, accepting what looks fine, a rename,
`cargo fmt`. Near the end there's a question about two lines. While answering it, the AI spots a
bug and fixes it, and the fix comes back as a small change of its own to look at.

<!-- docs/videos/review.mp4 goes here, as a github.com/user-attachments/assets/… link -->

### Catching what the agent skipped

A C# change that builds and looks done, but isn't. The compiler warnings sit next to the code,
checking the change against the task shows what's missing, and everything still open ends up in one
list that you can hand back to the AI.

<!-- docs/videos/todo.mp4 goes here, as a github.com/user-attachments/assets/… link -->

### Short clips

Accept a line, a block, a whole function, `use` or `impl`, a file, or the rest of the step:

![Accepting a line, a block, a whole item, a file and the rest of a step](docs/gifs/accept.gif)

Ask about any lines. Here the AI finds a bug while answering, fixes it, and you look at just its fix:

![A question about two lines, answered with a fix](docs/gifs/ask.gif)

Go to a definition or find every use, without leaving the review:

![Go to definition and find references](docs/gifs/navigate.gif)

Rename across the project, then run `cargo fmt` from the command palette:

![Rename and cargo fmt](docs/gifs/rename.gif)

Check the change against what it was supposed to do:

![The change checked against its description](docs/gifs/description.gif)

Everything still open lands in To do, and the AI can take care of it:

![To do, handed to the AI](docs/gifs/todo.gif)

## How it works

1. Point gicio at a repository and choose what to review: **uncommitted changes** (staged, unstaged
   and new files) or **everything since a branch or commit** (e.g. an AI's branch against `main`),
   and how to split it: steps planned by the AI, of the size you like, or file by file (per file,
   per directory or per library), with the AI at hand or without any AI. Optionally describe what the
   change was supposed to do, so the AI can compare the two.
2. The AI reads the whole diff and plans **review steps**: one feature at a time, a large feature split
   into several steps (shown nested under it), ordered so that understanding builds up
   (types → logic → wiring → tests). A big hunk or a new file can be split across steps. The AI adds
   short **notes (?)** where a reviewer would likely wonder "why?". Steps show up as the AI writes
   the plan, so you can start before it is done. Whitespace-only edits, code moved unchanged and import
   changes are found without the AI and go to one **Mechanical changes** step.
3. You go through the steps. Every changed line is **pending**, **accepted** or **put off for later**.
   Marks follow the code when the diff moves. Finished steps stay in the list, struck through and
   stamped "Done"; a step with an open discussion is not done yet.
4. Select lines, press `c` (or click the box next to them) and type your question: **Start
   discussion** (the AI answers now) or **Leave comment** (the AI does not answer yet). `↵` does the
   one on the send button, `⌘↵` the other; the arrow on the button picks which one `↵` does.
   Everything still waiting for a decision waits in the last step, **To do**: lines left for later,
   discussions not resolved yet, AI changes to keep or undo, findings, and what the description still needs. The AI
   can take all of it in one go. `Space` always goes to the next thing: a step with pending lines, then
   each item in To do.
5. When the AI edits code, gicio re-reads the working tree. Changed hunks stay in their step, and new
   code becomes a follow-up step (after the discussed step, or at the end for issues resolved later).
6. When every line is accepted and To do is empty, gicio asks what to do with the change: leave git
   alone, stage it, commit it, or add it to the last commit. **Finish…** (or **Commit…**) in the top
   bar does the same at any time for what is accepted so far.

Nothing is committed unless you say so. The AI only edits your working tree, and only when you let it.

## Features

**Reviewing**
- One list of AI-planned steps (or plain file by file), grouped by feature, with progress everywhere;
  finished steps are struck through and stamped "Done".
- Choose how the review is split, in one field: steps planned by the AI (few large, balanced, many
  small, or in your own words: "10 steps", "as few as possible"), or file by file, one step per file,
  per directory or per library (Rust crate, .NET project, npm package, Go module, Python package…),
  with the AI still there for questions and work, or without any AI. Set it when starting a review or
  in Review settings. Whether there is an AI at all is picked only in the AI field: without one,
  planning is not offered. **Re-plan remaining steps** (in the command palette) plans again only the steps
  you have not started. Steps appear while the AI writes the plan; what it has not planned yet waits
  under "Still being planned", one step per file, and can be reviewed already.
- **Mechanical changes**, found without AI and left out of what the AI plans: hunks that only change
  whitespace (not in indentation-sensitive languages, and never inside string literals), blocks of
  code moved unchanged (notes on both ends say where it went) and import-only changes (Rust, C#,
  JS/TS, Python, Go, Java, Kotlin, Scala, Swift).
- Side-by-side or unified diff (added and deleted files are always unified), with syntax highlighting
  and word-level highlights of what changed inside a line. Whitespace-only changes can be ignored.
- More context on demand: 20 more lines above or below a hunk, all the lines up to the next change
  (**↕ all N lines**), or the whole enclosing function (via rust-analyzer or csharp-ls, with a guess
  for other languages). A file with a single hunk shows no hunk header of its own.
- Per-line marks: click the gutter dot to toggle a line. Point at a block of changed lines and a
  "✓ block · N lines" button shows on it, to accept the whole block (and "↺ block" to take it back). Drag in the gutter to select a range, then accept it, put it off
  for later, reset it or start a discussion about it (keyboard, or the ✓ ⏸ • buttons and the box next to the
  selection). Text selected with the mouse counts as its whole lines: right-click it for **New discussion**,
  **✓ Accept**, **⏸ Later**, **Back to pending** or **↺ Unaccept** of those lines, or press `a` / `d` /
  `u` / `c`.
- Accept whole code items at once: a "✓ fn new", "✓ struct Store", "✓ impl …", "✓ use ×4",
  "✓ thread_local!" (in C#: "✓ class Order", "✓ method GetAsync", "✓ property Name", "✓ using ×3")
  button shows on each changed item's first line while the pointer is on it (also in the right-click
  menu), and hunks inside a function offer to accept the enclosing one.
- **To do**, the last step: everything still waiting for a decision, in one list with a filter by
  kind: AI changes to keep or undo, discussions not resolved yet, findings (AI reviews, clippy,
  dotnet build, your test and lint commands, changes beyond the description) and requirements the change does not meet yet.
  **Let the AI handle them** fixes, answers and implements all of it as AI jobs; below the list are
  the lines you put off. **+ Add new** writes a new item (a discussion about the whole change) in
  the box of the discussions panel. The review counts as finished only when To do is empty.
- File tree with per-file and per-folder progress. Files of the current step are marked, files currently
  on screen are highlighted, and the file under your pointer is highlighted more subtly. The selected
  step also lists its files right under it in the step list. Right-click a file or folder (or a file's
  bar in the diff) to accept it, put it off, take its marks back, AI review it, open it in the editor,
  copy its path, rename, duplicate or delete it.
- Sticky file bar while scrolling, with one-click "Accept file" / "Accept this part". Accepted files
  collapse (`x` folds or unfolds the current one), and anything accepted can be taken back
  ("↺ Unaccept" on a hunk or file, and in the step's menu in the step list). Jump between files with `f` /
  `Shift+F`, between hunks with `j` / `k`. `Space` goes to the next thing to review: the next step
  with pending lines; when there is none, To do, and then each of its items in turn (the code of a
  finding or discussion, the AI change, the requirement); when nothing is left, Finish.
- Click a step's progress circle in the step list for what can be done with the whole step:
  **Accept step** (`Shift+A`), which accepts everything left in it and moves on to the next one,
  **Later**, **Back to pending** and **Unaccept step**.
- When only lines with nothing to review are left in a file (blank lines, lone brackets like `}` or
  `});`), gicio offers to accept the whole file. You can make it always do that, or never ask.
- Back / forward navigation (⌘− / ⌘+), undo for marks (`z`), and **Reload from disk** (`r`).
- **Review settings**, opened by clicking the repository and base in the top bar: what to review,
  staging, how to split the review, whitespace, the AI; optionally saved as defaults for new reviews.
  A different base opens a separate review; the progress of the previous one is kept and comes back
  when you switch back.
- **Tools** menu in the top bar: cargo clippy (only check) and clippy with fixes, cargo fmt, dotnet
  build and dotnet format (for the languages the change touches), your own commands (tests, linters),
  an AI review of the step on screen,
  the current file or everything, **Start over**, and the command palette.
- **⌃⇧X** (Ctrl+Shift+X) blows the focused panel, the diff or the discussions, up to the whole
  window; press it again to bring the rest back.
- **Command palette** (⌘K or ⌘⇧P; Ctrl on Windows and Linux): every action in one searchable list,
  with its shortcut: the review as a whole (**Start over**, which discards the review's progress and
  goes back to the start screen with its choices filled in; **Export**; **Open another
  repository**; **Re-plan remaining steps**), AI reviews, the project tools, and every keyboard action.
- **Go to file** (⌘P or ⌘T; Ctrl on Windows and Linux): any file of the repository by a few letters of
  its name or path, the files of the change first. With nothing typed it lists the files shown
  lately, the previous one selected, so ⌘P ↵ goes back and forth. A file of the change opens on its
  diff, any other in the editor (⌘↵ opens a changed file in the editor too); `name:42` goes to line
  42, and typing `>` switches to the command palette.
- The status bar shows the progress (accepted, put off, pending lines), the language server's state
  (click it to install a missing one), one AI button (the AI in use with its model and reasoning, or
  what it is working on; it opens what the AI is doing and has done, the number of project
  instruction files it gets and **Change…**; "No AI" opens the review settings) and the messages
  gicio has shown you (🔔).
- The diff layout is one button in the top bar that names the layout on screen (**Split** or
  **Unified**, `s`) and switches to the other one.

**From review to commit**
- Optionally **stage what you accept**. Accepted lines go to the git index, including parts of files,
  and nothing else does, so you can commit exactly what you reviewed. Choose it on the start screen
  (for uncommitted changes); everything previously staged is unstaged first.
- **Finish…** in the top bar (**Commit…** when accepted lines are staged or everything is reviewed):
  opens by itself when the review is finished, or any time to deal with what is accepted so far.
  Choose **Stage**, **Commit** or **Amend last commit** (its message comes prefilled); for a commit
  the AI suggests a message. Only accepted lines are staged or committed,
  even if the review is not finished. Then **Apply and keep reviewing**, or **Apply and close gicio**.
- **Export** the review (progress, summary, description and requirements, discussions, open findings)
  as markdown.

**Talking to the AI**
- The **Discussions** panel shows one discussion at a time, picked in a strip of small tabs along
  its edge. Every discussion has a number, **#1**, **#2**…, in the order they were started; the same
  number marks its lines in the gutter, and hovering a tab says what it is about. The strip holds
  **Δ**, the **whole change** (`t`), with a one-click **summary** of the change (what it does, how,
  risks, and where to look closely) and the discussion about the change as a whole; the **open**
  discussions; **+** for a new one; and, folded at the bottom, the **closed** (resolved) ones. The
  discussion's header stays at the top while its messages scroll, with **Resolve** (or **Reopen**) and
  **Delete**, for a discussion that leads nowhere; To do has the same buttons. Deleting the discussion
  of a finding dismisses the finding; one read from a pull or merge request does not come back when its
  comments are synced again.
- The panel has one box to write in, at its bottom, and it writes to what the panel shows: a reply in
  the picked discussion (in a resolved one, the reply reopens it), or a new discussion about the
  focused hunk, the step on screen or the whole change. Selected lines have their own box, next to
  them. `Esc` goes from a reply to a new one.
  Under the box, in one line: the **✎ AI edits** switch and the send button.
  - **Start discussion** (**Reply** in a discussion): the AI answers now.
  - **Leave comment**: the same, but the AI does not answer now. **Let the AI handle them** in To do
    answers all such comments as one task (like submitting a GitHub review), or you resolve them
    yourself.
  The send button does the one picked last under its arrow, and so does `↵`; `⌘↵` / `Ctrl+↵` does the
  other one. `⇧↵` starts a new line. Every discussion not resolved is in To do. Without an AI there
  is one action, **Leave comment** (`↵`).
- With **✎ AI edits** on, the AI fixes what you ask for, or a real bug it finds while answering; off,
  it only answers.
- Reviewing a pull or merge request, each message has **Post to PR** / **Post to MR**. With
  *post each comment you leave to it right away* on in Settings (off by default), **Leave comment** posts
  the comment there at once; when that fails (no network, `gh` / `glab` signed out, the request
  closed, the lines changed here), the comment stays in gicio with **Retry** and its own Post button.
- Discussions, findings and AI notes follow their code when it moves; when it is changed or removed
  they are marked *outdated* and disappear from the code.
- **AI changes** on their own: every AI job that edits code (and `cargo fmt` / `clippy --fix` /
  `dotnet format`) is recorded as a snapshot of the working tree before and after it. "Show changes"
  under its note, or its entry in To do, shows only what that job changed.
  **Accept** keeps it and counts the lines it wrote as reviewed; **Reject** puts its files back as they
  were before it (files you edited again since are left alone); **Dismiss**, for an old change, takes it
  off To do and leaves the code as it is, its lines reviewed like the rest.
- Live **AI activity** in the status bar and under each discussion: what the AI is doing (files
  read, edits, commands), with **Stop**.
- Backends: Claude Code (`claude -p`), OpenAI Codex (`codex exec`), GitHub Copilot CLI (`copilot -p`),
  a custom command that reads the prompt on stdin, or **No AI**. The CLI, the model and the reasoning
  effort are one field that opens them as three columns side by side, each picked on its own
  (keyboard: arrows between and within the columns, Enter or Esc to close); they can be changed in the
  middle of a review too, from the AI button in the status bar.
- Project instructions and skills are respected: `CLAUDE.md`, `AGENTS.md`,
  `.github/copilot-instructions.md`, `.github/instructions/`, `.cursor/rules`, `GEMINI.md` and skills
  in `.claude/skills`, `.agents/skills`, `.codex/skills` and `.github/skills`. Whatever the chosen CLI
  does not read by itself is added to the prompt. Your own standing instructions from Settings come on top.
- Answers are instructed to be short and strictly on topic. File paths in answers (`src/lib.rs:42`,
  also partial ones like `lsp/client.rs`) are links that open the file at that line.

**Without AI**
- Pick **No AI** as the AI and you review on your own: steps go file by file, per directory or per
  library; discussions hold your own **comments**, listed in To do until resolved. On the start screen what
  needs an AI (the description, the first AI review) stays in place, clearly switched off. Planning, the description check, AI reviews and fixes are
  off; everything else (marks, To do, clippy and dotnet build findings, code navigation, staging and
  committing) works as usual. An AI can be turned on later in Review settings.

**Catching slop**
- **Check the change against the description**: a diff shows what was done, not what was skipped.
  Type or paste what the change was supposed to do (the task, your prompt to the agent, an issue) on
  the start screen, or under **Description** in the top bar (there it can also be loaded from a file) (the window's
  title bar on macOS), which opens it with its check in a window; without it, the commit
  messages of the change are used. The AI then plans and reviews with the purpose in mind, and on
  request splits the description into requirements: each is **done**, **partly done**, **missing** or
  **cannot tell from the code**, with links to the code. Unfinished ones have **Implement**,
  **Discuss** and **Dismiss**. Changes nobody asked for become findings with **Undo it**. When the
  code changes afterwards, the panel says the result may be out of date.
- **AI review** of the whole change, one step, or selected lines. The AI acts as a strict reviewer and
  reports findings (bugs, edge cases, swallowed errors, dead code, made-up APIs…) next to the code
  and in To do, with **Fix**, **Discuss** and **Dismiss** (and all of them at once). **AI review** is
  in the Tools menu (the step on screen, the current file, everything), in the right-click menu (the
  selected lines) and in the command palette.
- Lock files and generated code (`Cargo.lock`, `package-lock.json`, `*.min.js`, `dist/**`…) are left
  out of AI planning, reviews and summaries by default; the patterns are configurable in Settings.
- **cargo clippy** (whole workspace, all targets) and, for C#, **dotnet build** (a full rebuild of
  the solution) run in the background when a review opens; their warnings in changed files become
  findings next to the code and in To do (turn it off in Settings → Preferences). **cargo fmt**,
  **cargo clippy --fix** and **dotnet format** are in the Tools menu and the command palette; what
  they change is an AI change to keep or undo.
- **Your commands**: tests and linters run from the Tools menu or the command palette, defined in
  Settings → Commands (presets: `cargo test`, `dotnet test`, `npm test`, `pytest`, `go test`, each
  offered when the change touches its kind of files). The output shows live under the status bar's
  activity, with **Stop**. Every line that names a file and line of the change (compiler and linter
  messages, failed tests from cargo, .NET, Jest/Vitest, `node --test`, pytest and Go, stack traces)
  becomes a finding next to the code and in To do; a failure that points at no changed file shows
  the end of the output instead.

**Code navigation and editing**
- Language server integration (rust-analyzer for Cargo projects, csharp-ls for .NET ones): hover,
  ⌘-click go to definition, right-click find references, and **rename** (F2) across the whole
  project. Lines you had already accepted stay accepted (or ask for another look, your choice), and
  lines the rename adds to the change count as your own edit. If the target is already on screen, the
  view scrolls there; otherwise the file opens in the main window.
- **Find** (⌘F / Ctrl+F) in what is on screen: the diff of the step or the open file, with match
  case, whole word and regular expression switches (⌥C / ⌥W / ⌥R); Enter / F3 for the next match.
  **Search the whole project** (⇧⌘F / Ctrl+Shift+F) in the sidebar, with the same switches and
  "files to include / exclude" globs (`*.rs`, `src/lib`, `tests`), like in VS Code.
- Edit code **in place**: `e` (or "Edit here" in the right-click menu) turns a hunk into an editor
  right in the diff. "Open file" shows the whole file in the built-in editor (CodeMirror);
  **← Back to the diff** or Esc leaves it. Lines you write yourself count as accepted, and the diff
  and steps update on save.

**Settings**
- Default AI, model (with the models the installed CLI names in its help suggested), reasoning and the
  language the AI writes in (your system's language by default); your own instructions for the AI;
  preferences (auto-advance after "Accept step", what to do with lines that have
  nothing to review, what happens to accepted lines after a rename, AI notes expanded, asking before
  "Start over", offering to install a missing language server, posting comments to a pull or merge request right away, background clippy / dotnet build,
  hover delay…), your own commands (tests, linters) and the theme: Light, Dark, One Light, Gruvbox Light, Solarized, Catppuccin, Dracula,
  Nord, Monokai, Gruvbox Dark, One Dark, Tokyo Night or Matrix, or following the system's light or
  dark mode.
- Side panels can be resized by dragging their edge (double-click for the default width) and hidden
  with the buttons at both ends of the top bar or `b` / `Shift+B`. Both are remembered.
- Every keyboard shortcut can be changed, and every action has at least two of them. Modifier + arrow
  keys are left to text editing (jumping by word or line, selecting with Shift). `?` or `F1` shows
  them all.

## Screenshots

A step half way through: one file accepted and folded away, a few lines and a block accepted, the
rest still waiting.

![A step with part of it accepted](docs/screenshots/steps.png)

The same step with both side panels hidden, for when you just want to read the code.

![Both side panels hidden](docs/screenshots/focus.png)

A question about two lines. The AI answered, found a bug on the way and fixed it.

![A question answered with a fix](docs/screenshots/conversation.png)

Only what that one AI job changed, to keep or undo.

![An AI change on its own](docs/screenshots/change.png)

A `dotnet build` warning right on the line it's about.

![A compiler warning next to the code](docs/screenshots/finding.png)

The change checked against its task: what's done, what's half done, what's missing.

![The change checked against its description](docs/screenshots/description.png)

To do: everything that still needs a decision, in one list.

![To do](docs/screenshots/todo.png)

<details>
<summary>More screenshots</summary>

The start screen.

![Start screen](docs/screenshots/start.png)

Picking the CLI, the model and the reasoning effort.

![Picking the AI, model and reasoning](docs/screenshots/start-ai.png)

Picking how the review is split into steps.

![Picking how the review is split](docs/screenshots/start-steps.png)

The file tree with progress, and the unified layout.

![File tree and unified diff](docs/screenshots/files.png)

The built-in editor, with rust-analyzer.

![Built-in editor](docs/screenshots/file.png)

The command palette.

![Command palette](docs/screenshots/palette.png)

Reviewing without AI: file by file, with your own comments.

![Reviewing without AI](docs/screenshots/no-ai.png)

Every shortcut can be changed.

![Settings: shortcuts](docs/screenshots/settings.png)

</details>

The videos, clips and screenshots show two small made-up projects. gicio's AI answers in them are
scripted, so they come out the same every time.

## Installation

gicio runs on macOS (Apple silicon), Linux and Windows. Whichever way you install it, it needs `git`
and, unless you review without AI, at least one of `claude`, `codex` or `copilot` (or your own
command, see [Running](#running)).
For Rust projects, `rust-analyzer` enables code navigation; for C# projects (a `.sln`, `.slnx` or
`.csproj` up to three directories deep), `csharp-ls` does. When the project's server is missing, gicio
offers to install it (`rustup component add rust-analyzer`, `dotnet tool update --global csharp-ls`);
without it everything but code navigation works.

Ready-made builds are on the [Releases](https://github.com/synek317/gicio/releases) page.

### macOS (Apple silicon)

With [Homebrew](https://brew.sh):

```sh
brew tap synek317/gicio https://github.com/synek317/gicio
brew trust --formula synek317/gicio/gicio
brew install synek317/gicio/gicio
```

and later `brew upgrade gicio`. `brew trust` is needed since Homebrew 7, which ignores formulae from
other taps until you trust them. This installs the `gicio` command; start it from a terminal.

Or download `gicio_<version>_aarch64.dmg` from the releases and drag gicio to Applications. The app
is not signed with an Apple developer certificate, so macOS says it "is damaged" or "cannot be
verified". Remove the quarantine flag once, after copying it:

```sh
xattr -dr com.apple.quarantine /Applications/gicio.app
```

### Linux (x86_64)

From the releases, pick one:

- **Debian, Ubuntu**: `sudo apt install ./gicio_<version>_amd64.deb`
- **Fedora, openSUSE**: `sudo dnf install ./gicio-<version>-1.x86_64.rpm`
- **anything else**: `gicio_<version>_amd64.AppImage` (`chmod +x` it and run it)

The packages install the `gicio` command and a desktop entry. They need WebKitGTK 4.1, which the
package manager pulls in (Ubuntu 22.04, Debian 12, Fedora 36 or newer).

### Windows (x64)

From the releases, run `gicio_<version>_x64-setup.exe` (or the `.msi`), then start gicio from the
Start menu. There is also a portable `gicio-<version>-x86_64-pc-windows-msvc.zip` with just
`gicio.exe`. It needs [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/), which
Windows 10 and 11 already have, and [Git for Windows](https://git-scm.com/download/win).

### From source (any system)

Requirements: Rust 1.88 or newer, Node.js 20.19 or newer (the frontend is built automatically), and on
Linux the WebKitGTK development packages (see [`install-linux-deps.sh`](.github/scripts/install-linux-deps.sh)
for Debian/Ubuntu, or the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)).
`cargo install` builds the frontend and embeds it in the binary, and puts `gicio` into `~/.cargo/bin`.

Straight from GitHub:

```sh
cargo install --git https://github.com/synek317/gicio gicio --locked
```

Or from a clone, which is handy for trying local changes or a branch:

```sh
git clone https://github.com/synek317/gicio
cd gicio
cargo install-local
```

`cargo install-local` is an alias (defined in [`.cargo/config.toml`](.cargo/config.toml)) for
`cargo install --path src-tauri --locked --force`: the repository root is a workspace, so a plain
`cargo install --path .` does not work there. Run it again after `git pull` to update. To try
gicio without installing it, run `cargo run --release` in the clone.

## Running

Run gicio inside the repository you want to review:

```sh
gicio                          # this repository, start screen prefilled
gicio ~/code/app --since main  # everything since main in another repository
gicio --start                  # skip the start screen, review uncommitted changes right away
gicio --fresh                  # ignore what is remembered: start screen with defaults, no saved review
```

The start screen asks a few short questions: the repository (the last ones you opened are one click
away), which changes, whether to ignore whitespace-only changes, what happens to accepted changes
(remembered in gicio, or staged in git for uncommitted changes), the AI (or none), how to split the
review into steps, and what the change should do. Hover a choice for what it does; ⌘↵ (Ctrl+↵)
starts the review. **Remember as defaults** makes the choices (everything but the repository and
the description) the starting point of new reviews. The start screen always comes first (only
`--start` skips it); its window is just as big as the screen, always the same size, in the middle of
the display, and the review then gets its room back (the size you left it at).

`--fresh` ignores the defaults for one run without changing them, and the saved
review of what you then open is moved aside (next to it in `.git/gicio/`) instead of being
continued. Everything the start screen asks can be changed during a review in **Review settings**
(click the repository and base in the top bar).

For working on gicio itself, `npm install && npm run tauri dev` gives hot reload, and
`npm run tauri build` makes the installers for your system (a macOS app bundle, `.deb`/`.rpm`/AppImage,
or `.msi`/setup `.exe`). How a release is made is described in [RELEASING.md](RELEASING.md).

A custom AI command runs through `/bin/sh` (on Windows, `cmd.exe`). If a CLI is not found (apps
started from Finder or the Start menu get a minimal PATH), point gicio at it with `GICIO_CLAUDE_BIN`,
`GICIO_CODEX_BIN`, `GICIO_COPILOT_BIN`, `GICIO_RUST_ANALYZER_BIN` or `GICIO_CSHARP_LS_BIN`.

Review state lives in `.git/gicio/` inside the reviewed repository, one review per scope (uncommitted
changes, or everything since a ref), so you can close the app and continue later, also after commits
or small edits in between: the plan, your marks on unchanged lines and the discussions carry over, and
gicio tells you what moved. If the change is completely different (say you threw it away and started
over), you get a fresh review and the old one is archived next to it. While gicio runs, edits made
outside it (your editor, another agent) are picked up automatically. App settings live in the app's config directory.

## License

gicio is **free for non-commercial use** under the
[PolyForm Noncommercial License 1.0.0](LICENSE): personal use, hobby projects, research, education,
and use by charities and public institutions.

For commercial use, please contact me at [synek317@gmail.com](mailto:synek317@gmail.com). Honestly though, I don't
recommend it: this is an experimental proof of concept (see the warning at the top), not something to
build a business on.

# README videos, recorded by a script

One command records the two demo videos of the README (one goal each), with gicio
reviewing the made-up projects of `demo/`: shelf, a bookmark manager in Rust, and warehouse, an
inventory in C#. The videos have a mouse pointer and captions. The same stage takes the README
screenshots.

```sh
cd demo/video
npm install          # once: playwright-core, which drives the installed Google Chrome
npm run record       # → out/01-review.mp4, out/02-todo.mp4 (copy them to docs/videos), no AI needed
npm run take         # an AI acts every clip once and saves its take, then the clips are recorded
npm run screenshots  # → docs/screenshots/*.png
```

| Video | Project | Goal |
|---|---|---|
| `review` | shelf (Rust) | a whole review: the AI and its effort, the plan, a line, a block, a file and a step accepted, go to definition and find references, a rename and `cargo fmt` from the command palette, a question answered with a fix, work handed to the AI, panels hidden |
| `todo` | warehouse (C#) | nothing slips through: compiler warnings next to the code, the description check, To do, the findings handed to the AI and its fix reviewed |

## Who acts on camera: takes

Every recording is the same. Nothing in it comes from an AI at recording time:

- **gicio's AI** (planning, answers, fixes, the description check, findings) is scripted per
  project in `page/<project>-script.js`, and so are the language server and `cargo fmt`
  (`page/fake-lsp.js`, the `tools` of the script).
- **What the pointer does** is a take, `clips/takes/<clip>.json`: the steps (captions, clicks,
  typing, pauses…) an AI director took once while following the clip's `goal` and `beats` (in
  `clips/`). Elements are named by what they are, not by position, so a take keeps working while the
  UI moves a little. `npm run record` plays the takes back, from start to end, without cuts.

To make a new take (after changing a clip's beats, or when the UI changed too much for the old one),
an AI director acts the clip once: `node record.mjs --direct codex --clip review` (or `--direct
claude`). It runs through the CLI you already use, signed in with your own account (no API key): the
Codex CLI (found on the PATH, in `$GICIO_CODEX_BIN` or inside the ChatGPT app) or Claude Code
(`claude -p`, Opus 5.5 by default). It gets only the tools of `lib/tools.mjs`, looks at the page
before each step, and gicio's own AI waits while it thinks. Its steps are saved, and the clip is then
recorded from them.

Small changes need no AI at all: edit the take (a caption, a pause, a typed text) and run
`npm run record` again. `--script` records each clip's fixed shot list (`shoot`) instead of its take.

| Option | Default | |
|---|---|---|
| `--clip a,b` | all | which videos to record |
| `--direct claude\|codex` | off | let an AI act the clips first and save new takes |
| `--model`, `--effort` | `claude-opus-5-5` for claude, the CLI's default for codex; `medium` | the AI director |
| `--seconds N` | per video (105 and 34) | how long the AI director should make the video |
| `--script` | off | record the fixed shot lists instead of the takes |
| `--out DIR` | `out` | where the videos go |
| `--width N` | `2190` | width of the video (recorded at 2920×1900, a 1460×950 window at 2×) |
| `--pace X` | `1` | multiplies how long gicio's AI takes |
| `--headed` | off | shows the browser while recording |
| `--keep-frames` | off | keeps the frames (on a failure they are always kept, with a screenshot) |

`DEMO_TRACE=1` prints every command the frontend sends to the backend.

Needs Node, cargo, ffmpeg, Google Chrome and the CLI of the director (Claude Code or Codex).

## How it works

- `lib/projects.mjs` lists the projects; `lib/fixture.mjs` creates their repositories with
  `demo/setup.sh` and lets gicio-core read each change (`cli` example, `dump`).
- `record.mjs` starts gicio's frontend on a Vite dev server, and for each clip opens a fresh window in
  headless Chrome, prepares the clip's starting state off camera (`prepare`, fast, through the UI),
  then records it.
- `page/` is loaded into the page before gicio: `tauri-shim.js` stands in for the Tauri runtime, so
  gicio runs as in the app (commands, events, background jobs); `demo-backend.js` answers the
  commands, with gicio's browser mock (`src/lib/mock.ts`) for the plain ones and the project's script
  for the AI ones; `ai-edits.js` and `line-diff.js` apply the AI's code edits; `fake-lsp.js` stands in for
  rust-analyzer and csharp-ls (hover, go to definition, find references, rename, by whole words); `overlay.js` draws the
  pointer (gliding on the page's own frames) and captions; `look.js` lists what is on screen for the AI director.
- `lib/drivers/` runs the AI director (`claude.mjs`, `codex.mjs`, the shared `directions.mjs`);
  `lib/mcp-server.mjs` is its tool server, which passes each call to `lib/control.mjs` in the
  recorder; that runs the tool (`lib/tools.mjs`) and keeps the steps; `lib/replay.mjs` saves them as
  a take and plays takes back.
- `clips/` holds one file per clip (`prepare`, `goal`, `beats`, `shoot`), the shared preparation
  (`prepare.mjs`) and where things are in the UI (`ui.mjs`); `lib/director.mjs` moves the pointer,
  clicks and types at a pace a viewer can follow.
- `lib/screencast.mjs` records Chrome's frames with their times; `lib/encode.mjs` keeps the filmed
  stretches and turns them into an H.264 MP4 at 60 fps.

When the UI changes, the AI director usually still finds its way; the scripted driver and the
off-camera preparation name the element they waited for, to fix in `clips/ui.mjs` or the clip.

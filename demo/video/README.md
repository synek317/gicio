# README clips, recorded by a script

One command records the three demo clips of the README (15-20 s each, one goal each), with gicio
reviewing the made-up projects of `demo/`: shelf, a bookmark manager in Rust, and warehouse, an
inventory in C#. The clips have a mouse pointer and captions:

```sh
cd demo/video
npm install          # once: playwright-core, which drives the installed Google Chrome
npm run record       # → out/01-review.mp4, out/02-ask.mp4, out/03-todo.mp4
```

| Clip | Project | Goal |
|---|---|---|
| `review` | shelf (Rust) | a big AI-written change becomes a plan of small steps; an item and a step get accepted |
| `ask` | shelf (Rust) | a question about selected lines, answered next to the code with a fix that is reviewed on its own |
| `todo` | warehouse (C#) | To do collects everything still open; the AI takes the findings on and its fix comes back for review |

## Who acts on camera

By default an AI director does: Claude Code (Opus 5.5, medium effort), run headless with only the
tools of `lib/tools.mjs`, follows each clip's `goal` and `beats` (in `clips/`). It looks at the page
off camera and acts on camera; the time it thinks between actions is cut out, and gicio's own AI
waits meanwhile, so the clip runs smoothly. It needs Claude Code signed in and costs tokens: each
clip is capped by `--budget` (USD). `--driver script` plays each clip's fixed shot list (`shoot`)
instead, for free.

Either way the content does not change between runs: the diff is the real change of the project as
gicio-core reads it, and every answer of gicio's AI is scripted in `page/<project>-script.js`.

| Option | Default | |
|---|---|---|
| `--clip a,b` | all | which clips to record |
| `--driver ai\|script` | `ai` | who acts on camera |
| `--model`, `--effort` | `claude-opus-5-5`, `medium` | the AI director |
| `--budget USD` | `3` | most the AI director may spend per clip |
| `--out DIR` | `out` | where the clips go |
| `--width N` | `2190` | width of the video (recorded at 2920×1900, a 1460×950 window at 2×) |
| `--pace X` | `1` | multiplies how long gicio's AI takes |
| `--headed` | off | shows the browser while recording |
| `--keep-frames` | off | keeps the frames (on a failure they are always kept, with a screenshot) |

`DEMO_TRACE=1` prints every command the frontend sends to the backend.

Needs Node, cargo, ffmpeg, Google Chrome and, for the AI director, Claude Code.

## How it works

- `lib/projects.mjs` lists the projects; `lib/fixture.mjs` creates their repositories with
  `demo/setup.sh` and lets gicio-core read each change (`cli` example, `dump`).
- `record.mjs` starts gicio's frontend on a Vite dev server, and for each clip opens a fresh window in
  headless Chrome, prepares the clip's starting state off camera (`prepare`, fast, through the UI),
  then records it.
- `page/` is loaded into the page before gicio: `tauri-shim.js` stands in for the Tauri runtime, so
  gicio runs as in the app (commands, events, background jobs); `demo-backend.js` answers the
  commands, with gicio's browser mock (`src/lib/mock.ts`) for the plain ones and the project's script
  for the AI ones; `ai-edits.js` and `line-diff.js` apply the AI's code edits; `overlay.js` draws the
  pointer and captions; `look.js` lists what is on screen for the AI director.
- `lib/agent.mjs` runs the AI director; `lib/mcp-server.mjs` is its tool server, which passes each
  call to `lib/control.mjs` in the recorder; that runs the tool (`lib/tools.mjs`) and keeps the
  filmed stretches.
- `clips/` holds one file per clip (`prepare`, `goal`, `beats`, `shoot`), the shared preparation
  (`prepare.mjs`) and where things are in the UI (`ui.mjs`); `lib/director.mjs` moves the pointer,
  clicks and types at a pace a viewer can follow.
- `lib/screencast.mjs` records Chrome's frames with their times; `lib/encode.mjs` keeps the filmed
  stretches and turns them into an H.264 MP4 at 30 fps.

When the UI changes, the AI director usually still finds its way; the scripted driver and the
off-camera preparation name the element they waited for, to fix in `clips/ui.mjs` or the clip.

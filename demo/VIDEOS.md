# Demo videos

The short videos in the README are recorded by a script, with no screen recording by hand: see
[`video/`](video/README.md). What follows is the shot list for two longer videos, recorded by hand
with a real AI.

Two videos, one per demo project, that together go through most of gicio. Each is a list of shots:
what to do, and what has to be visible before going on. Waiting for the AI is cut out afterwards
(see [Recording](#recording)), so pace the actions for the viewer, not for the AI.

Before every take:

```sh
demo/setup.sh ~/gicio-demo                 # video 1
demo/setup.sh --uncommitted ~/gicio-demo   # video 2
```

and open gicio with `--fresh`, in a window of about 1460×950 points, dark theme. The AI is Claude
Code with the CLI's default model, unless a shot says otherwise.

## Video 1: shelf (Rust), from a big diff to a reviewed change

`gicio ~/gicio-demo/shelf --since main --fresh`. About 3 minutes after cutting.

| # | Shot | Must be visible |
|---|---|---|
| 1 | Start screen as it opens: Since `main` is picked from the command line. Hover **Few large**, then **Balanced**. | Tooltip with the minutes per step |
| 2 | Paste [`rust/TASK.md`](rust/TASK.md) into **The task**. | The task text |
| 3 | Open the **AI** field; walk the columns with the arrow keys (CLI → Model → Reasoning); close with Esc. | Three columns, the current choices ticked |
| 4 | **Start review** (⌘↵). The AI plans; the steps appear on the left. | Steps grouped by feature, AI activity in the status bar |
| 5 | Open the first step (the `Tag` type). Expand an AI note (?). Click **✓ struct Tag** on its first line. | Accepted lines turn green, step progress moves |
| 6 | **Accept rest & next** (`Shift+A`). | Step 1 struck through and stamped "Done" |
| 7 | Go to the search step and open the AI note (?) on the `drain` line. Select the `if` with `results.drain(MAX_RESULTS - 1..)`, type "How many results does this keep when there are 25 matches?", **Start conversation** with "AI may edit code" ticked. | The answer: 19, not 20, and the fix |
| 8 | **Show changes** under the answer. | Only what the AI changed: `truncate(MAX_RESULTS)` and a new test |
| 9 | **Accept** the AI change. | The fixed line in the diff, counted as reviewed |
| 10 | Select `fields[0].parse().unwrap()` in `src/line.rs`, type "Panics on a damaged file", **Add for later**. | The conversation waits in "To do" |
| 11 | **Task** tab → **Check the change against the task**. | `shelf import` missing; search ignoring case, tag order and old files partly done; `shelf stats` not asked for |
| 12 | **Findings** tab → **AI review everything**. | Findings next to the code: the `unwrap`, "added" after a failed save, the ignored `create_dir_all` error |
| 13 | **⌘K → cargo clippy → findings** (it also runs by itself when the review opens). | `len_zero`, `needless_range_loop` and the unused `top_tag` as findings |
| 14 | ⇧⌘F, search `unwrap`. | Matches across the project in the sidebar |
| 15 | Open **To do**, filter **Conversations**, **Let the AI handle them**. | The AI change for the `unwrap`, ready to review |

## Video 2: warehouse (C#), the language server and the way to a commit

`gicio ~/gicio-demo/warehouse --fresh` (uncommitted changes). About 3 minutes after cutting.

| # | Shot | Must be visible |
|---|---|---|
| 1 | Start screen: **Uncommitted only**, **Accepted changes: Staged in git**, **Few large**. Paste [`csharp/TASK.md`](csharp/TASK.md). | The yellow "Everything staged now is unstaged first" |
| 2 | **Start review**. | Few, larger steps; csharp-ls starting in the status bar |
| 3 | In the orders step, click **✓ class OrderService**, then **✓ method PlaceOrderAsync**. | Whole items accepted at once |
| 4 | Point at `DiscountFor` in `OrderService.cs` and press F2; rename it to `CalculateDiscount`. *Needs the mouse pointer on the name.* | Every use renamed across the solution, accepted lines still accepted |
| 5 | **⌘K → dotnet build → findings** (it also runs by itself when the review opens). | CS8602 (the null coupon) and CS0168 (the swallowed exception) next to the code |
| 6 | On the CS8602 finding, **Fix**. | The AI change; **Accept** it |
| 7 | In `OrderLine.cs`, **✎ Edit** (`e`) on the badly spaced hunk; fix the spacing by hand; save. | Own edits count as accepted |
| 8 | **Task** tab → **Check the change against the task**. | Coupons from `coupons.csv` and thread safety missing; "nothing is taken out of stock" partly done |
| 9 | Accept the rest step by step (`Shift+A`). | The **Finish review** dialog opens by itself |
| 10 | **Commit**, **Suggest message with AI**, then **Apply and close gicio**. | The suggested message; gicio closes |
| 11 | In a terminal: `git log --stat -1`. | The commit with exactly the accepted lines |

## Recording

The scripts in [`record/`](record) record one window, without the rest of the screen and without
taking it over:

```sh
demo/record/app-bundle.sh target/release/gicio      # a gicio.app around a build, see below
open -n "$TMPDIR/gicio-record/gicio.app" --args ~/gicio-demo/shelf --since main --fresh
demo/record/window-id.swift gicio                   # the window to record
demo/record/capture.sh WINDOW_ID frames/            # until Ctrl+C or frames/stop exists
demo/record/encode.sh frames/ shelf.mp4             # to a video, with the waiting cut out
```

- `app-bundle.sh` wraps a gicio binary in an app bundle with its own identifier (`dev.gicio.record`),
  so it can run next to an installed gicio and tools that control apps by bundle can find it.
- `capture.sh` saves a frame of the window about five times a second, with the time of each frame.
- `encode.sh` turns the frames into an H.264 video at their real pace, but cuts every stretch where
  nothing changes (waiting for the AI) down to 2.5 seconds.

Two shots need more than clicks in the background: shot 3 of video 1 (the AI field opens a
pop-up) and shot 4 of video 2 (F2 renames the name under the mouse pointer, and needs csharp-ls).
Do them by hand or with full control of the screen; recorded in the background, a video leaves
both out.

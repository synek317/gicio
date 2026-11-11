# Demo projects

Two small programs with a change "written by an AI agent", for showing gicio and recording videos
of it:

- **shelf** (Rust): a command-line bookmark manager. The change adds tags, search, a tag list and a
  summary command (~340 changed lines in 11 files).
- **warehouse** (C#, .NET 10): a console inventory. The change adds orders with discounts and
  coupons, an order log and JSON output (~200 changed lines in 9 files, with xUnit tests).

Both compile and their tests pass, so code navigation, `cargo clippy` and `dotnet build` work. Both
changes look plausible at first sight and hide the kind of problems gicio is for (see
[What is hidden in the changes](#what-is-hidden-in-the-changes)).

## Setting up

```sh
demo/setup.sh                 # into $TMPDIR/gicio-demo, the change on a branch
demo/setup.sh ~/gicio-demo    # somewhere else
demo/setup.sh --uncommitted   # the change left as uncommitted changes on main
```

Each run recreates both repositories from scratch, with the same commits every time, so a take that
went wrong is one command away from a clean start. The script prints the commands to open them:

```sh
gicio ~/gicio-demo/shelf --since main
gicio ~/gicio-demo/warehouse --since main
```

Add `--fresh` to start from the start screen without the defaults or a review saved by an earlier
take.
What each change was supposed to do is in [`rust/TASK.md`](rust/TASK.md) and
[`csharp/TASK.md`](csharp/TASK.md); paste it into "What should this change do?". Without it, gicio
uses the commit message, which (like an agent's summary) mentions only what was done.

Requirements: `git`, an AI CLI (Claude Code is the best tested), Rust with `rust-analyzer` for
shelf, the .NET 10 SDK and `csharp-ls` for warehouse (the first `dotnet build` restores xUnit from
NuGet, so build once before recording).

How the directory is laid out: `base/` is the first commit, `feature/` holds the files the change
adds or replaces, `COMMIT.txt` is the change's commit message, and `*.in` files are copied into the
repository root without the suffix (the solution file is kept that way so that gicio, reviewing its
own repository, does not take the demo for a .NET project).

## Videos

[VIDEOS.md](VIDEOS.md) has the shot lists of the demo videos (one per project) and the scripts in
[`record/`](record) that record a gicio window and cut the waiting for the AI out.

## What is hidden in the changes

Spoilers for the presenter, so the AI's results can be checked on camera.

**shelf** (`rust/TASK.md`)

| Where | Problem |
|---|---|
| `src/line.rs` | `fields[0].parse().unwrap()` and `fields[1]`, `fields[2]` panic on a damaged line; before the change it was an error with the line number |
| `src/main.rs` | `shelf add` only warns when saving fails, prints "added #N" and exits with success |
| `src/store.rs` | the default file moved to `~/.config/shelf/bookmarks.tsv` without reading the old `~/.shelf.tsv`; `create_dir_all` errors are ignored |
| `src/bookmark.rs` | `matches` is case-sensitive, and a tag matches only as a whole word |
| `src/search.rs` | `drain(MAX_RESULTS - 1..)` keeps 19 results; ordering is case-sensitive too; clippy: `len_zero`, `needless_range_loop` |
| `src/tags_report.rs` | tags are sorted by name, not by use; `top_tag` is never used |
| `src/stats.rs` | `shelf stats` was not asked for; not formatted (`cargo fmt`) |
| task | `shelf import` is missing |

**warehouse** (`csharp/TASK.md`)

| Where | Problem |
|---|---|
| `Orders/DiscountPolicy.cs` | `coupon.ToUpperInvariant()` throws when there is no coupon (CS8602), so every order without one crashes; coupons are hard-coded instead of read from `coupons.csv`; an unknown code is silently ignored; `>=` 1000 where the task says "over 1000" |
| `Orders/OrderService.cs` | reserves stock line by line, so a failed order keeps the earlier lines taken out of stock; `async` method that never awaits |
| `Inventory.cs` | `TryReserve` is check-then-act on a plain `Dictionary`, not thread-safe; `DescribeAsJson` was not asked for |
| `Orders/OrderLog.cs` | `catch (Exception ex) { }` swallows every error (CS0168) |
| `Domain/OrderLine.cs` | `int.Parse` and `parts[1]` throw raw exceptions on `KBD-001` or `KBD-001:x`; not formatted (`dotnet format`) |
| `OrderServiceTests.cs` | tests pass `"none"` as the coupon, which hides the crash without one |

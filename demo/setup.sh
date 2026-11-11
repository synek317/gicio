#!/usr/bin/env bash
# Creates the demo repositories for showing gicio: shelf (Rust) and warehouse (C#).
#
#   demo/setup.sh [--uncommitted] [DIR]
#
# Each repository gets a clean first commit on `main`. By default the AI-written change is committed
# on a branch (review it with `gicio DIR/shelf --since main`); with --uncommitted it is left as
# uncommitted changes on `main` instead (for showing "stage what you accept").
# DIR defaults to $TMPDIR/gicio-demo; existing demo repositories in it are replaced.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
uncommitted=false
target=""
for arg in "$@"; do
  case "$arg" in
    --uncommitted) uncommitted=true ;;
    -h|--help) sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    -*) echo "unknown option: $arg" >&2; exit 1 ;;
    *) target=$arg ;;
  esac
done
target=${target:-${TMPDIR:-/tmp}/gicio-demo}
mkdir -p "$target"
target=$(cd "$target" && pwd)

# Fixed author and dates, so every run produces the same history.
export GIT_AUTHOR_NAME="Demo" GIT_AUTHOR_EMAIL="demo@example.com"
export GIT_COMMITTER_NAME="Demo" GIT_COMMITTER_EMAIL="demo@example.com"
git_() { git -c commit.gpgsign=false -c core.autocrlf=false -c init.defaultBranch=main "$@"; }

# make_repo SOURCE NAME BRANCH
make_repo() {
  local src="$here/$1" repo="$target/$2" branch=$3
  rm -rf "$repo"
  mkdir -p "$repo"
  cp -R "$src/base/." "$repo/"
  for template in "$src"/*.in; do
    [ -e "$template" ] && cp "$template" "$repo/$(basename "$template" .in)"
  done
  (
    cd "$repo"
    git_ init -q
    git_ add -A
    GIT_AUTHOR_DATE="2026-10-01T10:00:00" GIT_COMMITTER_DATE="2026-10-01T10:00:00" \
      git_ commit -q -m "Initial version"
    $uncommitted || git_ switch -q -c "$branch"
    cp -R "$src/feature/." "$repo/"
    if ! $uncommitted; then
      git_ add -A
      GIT_AUTHOR_NAME="AI agent" GIT_AUTHOR_EMAIL="agent@example.com" \
        GIT_AUTHOR_DATE="2026-10-02T15:30:00" GIT_COMMITTER_DATE="2026-10-02T15:30:00" \
        git_ commit -q -F "$src/COMMIT.txt"
    fi
  )
  echo "$repo"
}

shelf=$(make_repo rust shelf ai/tags-and-search)
warehouse=$(make_repo csharp warehouse ai/orders)

if $uncommitted; then how="(uncommitted changes)"; since=""; else how="(branch vs main)"; since=" --since main"; fi
cat <<INFO
Demo repositories $how:
  Rust:  $shelf
  C#:    $warehouse

Review them with:
  gicio $shelf$since
  gicio $warehouse$since

What each change was supposed to do (paste it into "What should this change do?"):
  $here/rust/TASK.md
  $here/csharp/TASK.md
INFO

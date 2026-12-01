# Ideas

Features worth considering next, most promising first.

## Review GitHub pull requests

Open a pull request by number or URL, and publish conversations and findings back as review comments.

This is the most expensive idea here. gicio compares the working tree with a base commit, so a
pull request would need its own worktree. It also needs GitHub authentication and a mapping from
gicio's anchors to GitHub's diff positions.

## Language servers for TypeScript and Python

Code navigation (hover, go to definition, find references, rename) works only for Rust and C#, even
though the detection of code items already covers more languages, such as Python. Add
`typescript-language-server` and a Python server such as `pyright` to `crates/gicio-core/src/lsp`,
with the same offer to install a missing server.

## More from your commands

Your commands (Settings → Commands: tests and linters whose output becomes findings) could go further:

- Run chosen commands in the background when a review opens, like clippy and dotnet build.
- A finding for a failure that names no file of the change (a failed test whose stack trace stays in
  unchanged code), anchored to the whole change instead of a line. Today such a failure shows the end
  of the output as an error notice.
- Commands kept with the project (a file in the repository) as well as in the app's settings.

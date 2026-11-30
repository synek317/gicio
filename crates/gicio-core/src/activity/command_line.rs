use serde::Serialize;
use std::ffi::OsStr;
use std::fmt;
use std::path::Path;

/// Arguments longer than this (an AI prompt passed on the command line) are shortened.
const LONG_ARG: usize = 160;
/// How much of a shortened argument is kept.
const KEPT: usize = 60;

/// A program and its arguments as one readable line: the program by its file name, every argument
/// on one line and quoted where needed, long ones (prompts) cut short.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct CommandLine(String);

impl CommandLine {
    pub fn new<'a>(program: &OsStr, args: impl IntoIterator<Item = &'a OsStr>) -> Self {
        let name = Path::new(program).file_name().unwrap_or(program).to_string_lossy();
        let mut line = quote(&name);
        for a in args {
            line.push(' ');
            line.push_str(&shorten(&a.to_string_lossy()));
        }
        Self(line)
    }

    pub fn of_std(cmd: &std::process::Command) -> Self {
        Self::new(cmd.get_program(), cmd.get_args())
    }

    pub fn of_tokio(cmd: &tokio::process::Command) -> Self {
        Self::of_std(cmd.as_std())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CommandLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn shorten(arg: &str) -> String {
    let chars = arg.chars().count();
    if chars <= LONG_ARG && !arg.contains('\n') {
        return quote(arg);
    }
    let head: String = arg.chars().take(KEPT).map(|c| if c.is_control() { ' ' } else { c }).collect();
    format!("{}…({chars} chars)", quote(head.trim_end()))
}

fn quote(s: &str) -> String {
    let plain = !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || "-_./:=,@+%^~".contains(c));
    if plain { s.to_string() } else { format!("'{}'", s.replace('\'', "'\\''")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(program: &str, args: &[&str]) -> String {
        CommandLine::new(OsStr::new(program), args.iter().map(OsStr::new)).to_string()
    }

    #[test]
    fn names_the_program_by_its_file_name() {
        assert_eq!(line("/opt/homebrew/bin/gh", &["pr", "view", "--json", "title,body"]), "gh pr view --json title,body");
    }

    #[test]
    fn quotes_arguments_with_spaces_and_quotes() {
        assert_eq!(line("git", &["commit", "-m", "it's done", ""]), "git commit -m 'it'\\''s done' ''");
    }

    #[test]
    fn shortens_long_and_multi_line_arguments() {
        let prompt = format!("Review this change\n{}", "x".repeat(300));
        let got = line("copilot", &["-p", &prompt, "--model", "gpt-5"]);
        assert!(got.starts_with("copilot -p 'Review this change xxx"), "{got}");
        assert!(got.ends_with("…(319 chars) --model gpt-5"), "{got}");
    }
}

use super::{CommandName, ShellLine};
use serde::{Deserialize, Serialize};

/// A command of the reviewer's own (tests, a linter…) offered in Tools and the command palette.
/// What it prints is read for file and line locations, which become findings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectCommand {
    pub name: CommandName,
    pub run: ShellLine,
    /// Offered only when the change touches a file matching one of these globs (a pattern
    /// without `/` matches the file name anywhere); always, when empty. Only the UI reads them.
    #[serde(default)]
    pub touches: Vec<String>,
}

impl ProjectCommand {
    fn preset(name: &str, run: &str, touches: &[&str]) -> Self {
        Self {
            name: CommandName::new(name).expect("preset name"),
            run: ShellLine::new(run).expect("preset command"),
            touches: touches.iter().map(|t| t.to_string()).collect(),
        }
    }

    /// The test runners of the usual ecosystems; mirrored in `src/lib/project-commands.ts`.
    pub fn defaults() -> Vec<Self> {
        vec![
            Self::preset("cargo test", "cargo test --workspace", &["*.rs", "Cargo.toml"]),
            Self::preset("dotnet test", "dotnet test", &["*.cs", "*.csproj", "*.sln", "*.slnx"]),
            Self::preset("npm test", "npm test", &["*.js", "*.jsx", "*.ts", "*.tsx", "*.mjs", "*.cjs", "*.svelte", "*.vue", "package.json"]),
            Self::preset("pytest", "pytest -q --tb=line", &["*.py"]),
            Self::preset("go test", "go test ./...", &["*.go", "go.mod"]),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_command_without_globs() {
        let c: ProjectCommand = serde_json::from_str(r#"{"name":"lint","run":"ruff check ."}"#).unwrap();
        assert_eq!((c.name.as_str(), c.run.as_str(), c.touches.len()), ("lint", "ruff check .", 0));
    }

    #[test]
    fn rejects_a_command_without_a_name() {
        assert!(serde_json::from_str::<ProjectCommand>(r#"{"name":" ","run":"x"}"#).is_err());
    }

    #[test]
    fn has_presets_with_distinct_names() {
        let d = ProjectCommand::defaults();
        let mut names: Vec<&str> = d.iter().map(|c| c.name.as_str()).collect();
        names.dedup();
        assert_eq!(names.len(), d.len());
    }
}

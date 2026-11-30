use serde::Serialize;

/// What a background program is for; the log can be filtered by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ActivityKind {
    /// An AI command-line tool (claude, codex, copilot, a custom command).
    Ai,
    /// The forge's CLI: `gh` or `glab`.
    Forge,
    Git,
    /// A project tool: cargo, dotnet.
    Tool,
    /// A language server's installer or check.
    Lsp,
    /// The login shell, asked for its PATH.
    Shell,
}

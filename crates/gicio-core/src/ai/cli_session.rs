use super::AiSessionId;

/// Which CLI conversation an AI call belongs to.
#[derive(Debug, Clone, Copy)]
pub enum CliSession<'a> {
    /// A one-off call nobody continues.
    OneOff,
    /// The first turn of a conversation that later calls continue, under this id where the CLI lets
    /// us choose it (Codex picks its own and prints it).
    Start(&'a AiSessionId),
    /// Continues the conversation with this id.
    Resume(&'a AiSessionId),
}

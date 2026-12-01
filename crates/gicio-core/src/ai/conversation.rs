use super::{AiSessionId, Engine};
use serde::{Deserialize, Serialize};

/// A CLI conversation that answered a discussion, so a follow-up can continue it instead of
/// starting cold with the whole context again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiConversation {
    /// The CLI that keeps the conversation: another one cannot continue it.
    pub engine: Engine,
    pub id: AiSessionId,
    /// How many of the discussion's messages the conversation has seen (its own answer included).
    pub seen: usize,
}

impl AiConversation {
    /// The session to continue for a discussion of `len` messages answered by `engine`: none when
    /// another CLI answers now or the discussion lost messages the conversation saw (it was cleared).
    pub fn resumable(&self, engine: &Engine, len: usize) -> Option<&AiSessionId> {
        (&self.engine == engine && self.seen <= len).then_some(&self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conv(seen: usize) -> AiConversation {
        AiConversation { engine: Engine::Claude, id: AiSessionId::new("abc").unwrap(), seen }
    }

    #[test]
    fn continues_with_the_same_cli() {
        assert_eq!(conv(2).resumable(&Engine::Claude, 3).map(AiSessionId::as_str), Some("abc"));
    }

    #[test]
    fn not_with_another_cli() {
        assert!(conv(2).resumable(&Engine::Codex, 3).is_none());
    }

    #[test]
    fn not_after_the_discussion_was_cleared() {
        assert!(conv(4).resumable(&Engine::Claude, 1).is_none());
    }
}

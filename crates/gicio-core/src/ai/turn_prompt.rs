use super::AiSessionId;

/// What to send the AI for one turn of a discussion.
pub struct TurnPrompt {
    /// Everything the AI needs, for a CLI conversation started afresh.
    pub full: String,
    /// Only what is new, for continuing the conversation that answered before.
    pub follow_up: Option<FollowUp>,
}

pub struct FollowUp {
    pub session: AiSessionId,
    pub prompt: String,
}

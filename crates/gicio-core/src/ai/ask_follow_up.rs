use super::ask_prompt::{message_line, reply_rule, ANSWER_STYLE};
use super::follow_up_prompt::follow_up_prompt;
use super::{build_ask_prompt, ExtraInstructions, FollowUp, TurnPrompt};
use crate::domain::DiscussionId;
use crate::review::Session;
use anyhow::Result;

/// The prompt for the reviewer's latest message in a discussion: the whole context and, when the AI
/// conversation that answered there before can go on, only what is new since.
pub fn build_ask_turn(session: &Session, discussion_id: &DiscussionId, extra: &ExtraInstructions) -> Result<TurnPrompt> {
    let full = build_ask_prompt(session, discussion_id, extra)?;
    let discussion = session.discussion(discussion_id)?;
    let follow_up = discussion.ai.as_ref().and_then(|conv| {
        let id = conv.resumable(&session.state.backend.engine, discussion.messages.len())?;
        let new: Vec<String> = discussion.messages[conv.seen..].iter().map(message_line).collect();
        Some(FollowUp { session: id.clone(), prompt: follow_up_prompt(&new, reply_rule(discussion.allow_edits), ANSWER_STYLE) })
    });
    Ok(TurnPrompt { full, follow_up })
}

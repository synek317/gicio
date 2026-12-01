use super::chat_prompt::{message_line, reply_rule, STYLE};
use super::follow_up_prompt::follow_up_prompt;
use super::{build_chat_prompt, ExtraInstructions, FollowUp, TurnPrompt};
use crate::review::Session;

/// The prompt for the reviewer's latest message in the Chat tab: the whole context and, when the AI
/// conversation that answered there before can go on, only what is new since.
pub fn build_chat_turn(s: &Session, extra: &ExtraInstructions, allow_edits: bool) -> TurnPrompt {
    let full = build_chat_prompt(s, extra, allow_edits);
    let chat = &s.state.chat;
    let follow_up = s.state.chat_ai.as_ref().and_then(|conv| {
        let id = conv.resumable(&s.state.backend.engine, chat.len())?;
        let new: Vec<String> = chat[conv.seen..].iter().map(message_line).collect();
        Some(FollowUp { session: id.clone(), prompt: follow_up_prompt(&new, reply_rule(allow_edits), STYLE) })
    });
    TurnPrompt { full, follow_up }
}

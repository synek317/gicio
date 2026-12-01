use super::{instructions_prompt, ExtraInstructions};
use crate::domain::DiscussionId;
use crate::review::{Author, Message, MessageKind, Session};
use anyhow::Result;

const MAX_CHUNK_DIFF_LINES: usize = 400;

/// Prompt for one reviewer message in a discussion: chunk diff, anchor, history, question.
pub fn build_ask_prompt(session: &Session, discussion_id: &DiscussionId, extra: &ExtraInstructions) -> Result<String> {
    let discussion = session.discussion(discussion_id)?;
    let st = &session.state;
    let mut out = format!(
        "You are assisting a human who is reviewing a code change (possibly written by an AI agent).\n\
         Repository: {}\nThe change under review = the working tree compared to base commit {} ({}).\n\n",
        st.repo.path().display(),
        st.base_commit.as_str(),
        st.base_ref
    );

    // The overview of a review-wide request already says what the change was supposed to do.
    let task = super::intent_section::intent_section(st.intent.as_ref());
    if let Some(chunk) = discussion.chunk.as_ref().and_then(|c| session.chunk(c)) {
        out.push_str(&task);
        out.push_str(&format!("The reviewer is looking at review chunk \"{}\": {}\n\nDiff of this chunk:\n", chunk.title, chunk.summary));
        let mut budget = MAX_CHUNK_DIFF_LINES;
        for r in &chunk.hunks {
            let Some(h) = session.hunk(&r.id) else { continue };
            out.push_str(&format!("--- {} {}\n```diff\n{}```\n", h.path, h.header(), h.as_unified(budget)));
            budget = budget.saturating_sub(h.lines.len());
            if budget == 0 {
                out.push_str("(diff truncated; read the files if you need more)\n");
                break;
            }
        }
        out.push('\n');
    } else if discussion.anchor.is_none() {
        // A review-wide request: give the whole picture; the AI reads files as needed.
        out.push_str("The reviewer's request concerns the whole change, not one place.\n");
        out.push_str(&super::overview::change_overview(session));
        out.push_str("\nRead whatever files you need.\n\n");
    } else {
        out.push_str(&task);
    }

    if let Some(a) = &discussion.anchor {
        let side = match a.side {
            crate::diff::Side::Old => "removed lines, numbered in the base version",
            crate::diff::Side::New => "lines in the current working tree",
        };
        out.push_str(&format!("The comment is attached to {} lines {}-{} ({side}):\n```\n{}\n```\n\n", a.path, a.start, a.end, a.excerpt));
    }

    out.push_str("Conversation (oldest first):\n");
    for m in &discussion.messages {
        out.push_str(&message_line(m));
    }

    out.push_str(&instructions_prompt(&st.repo, &st.backend.engine, extra));
    out.push_str(reply_rule(discussion.allow_edits));
    out.push_str(ANSWER_STYLE);
    Ok(out)
}

/// A discussion message as the AI reads it.
pub(super) fn message_line(m: &Message) -> String {
    let who = match (&m.author, m.kind) {
        (_, MessageKind::CodeChanged) => "[system]".to_string(),
        (Author::Human, _) => "Reviewer".to_string(),
        (Author::Ai { .. }, _) => "You".to_string(),
        (Author::System, _) => "[system]".to_string(),
        (Author::Remote { login }, _) => format!("@{login} (on the pull request)"),
    };
    format!("{who}: {}\n\n", m.body)
}

/// What the AI may do with the reviewer's latest message in a discussion.
pub(super) fn reply_rule(allow_edits: bool) -> &'static str {
    if allow_edits {
        "\nReply to the reviewer's latest message. If they ask for a change, or you find a real problem while answering, \
         fix it by editing files in the working tree: minimal, focused edits, nothing unrelated. Never commit, stage, \
         stash, checkout or otherwise change git state.\n"
    } else {
        "\nReply to the reviewer's latest message. You CANNOT modify files in this discussion (editing is turned off). If the reviewer asks for a change, do not say you will do it: say in one sentence that editing is off here and they can turn on \"AI edits\" (✎) under the box; you may describe the change briefly.\n"
    }
}

pub(super) const ANSWER_STYLE: &str = "Your final message is shown verbatim to the reviewer, in the reviewer's language. Be brief and strictly on topic: \
     answer exactly what was asked, no preamble, no restating the question, no recap of the code, no generic advice. \
     A few sentences or a short list; include code only when it is the answer. If you changed code, end with one line \
     saying what you changed.\n";

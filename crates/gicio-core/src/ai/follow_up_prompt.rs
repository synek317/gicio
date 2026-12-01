/// The prompt that continues a CLI conversation: only the messages it has not seen, and the rules
/// that may have changed since (editing can be turned on or off between turns).
pub(super) fn follow_up_prompt(new_messages: &[String], rule: &str, style: &str) -> String {
    let mut out = String::from(
        "The reviewer continues this conversation. The working tree may have changed since your last reply \
         (edited by you, the reviewer or a refresh of the review), so read files again rather than relying on what you saw earlier.\n\n",
    );
    if new_messages.is_empty() {
        out.push_str("There are no new messages: answer the reviewer's latest message again.\n");
    } else {
        out.push_str("New since your last reply (oldest first):\n");
        new_messages.iter().for_each(|m| out.push_str(m));
    }
    out.push_str(rule);
    out.push_str(style);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carries_only_the_new_messages_and_the_current_rules() {
        let p = follow_up_prompt(&["Reviewer: and here?\n\n".into()], "RULE\n", "STYLE");
        assert!(p.contains("New since your last reply"));
        assert!(p.contains("Reviewer: and here?"));
        assert!(p.ends_with("RULE\nSTYLE"));
    }

    #[test]
    fn asks_again_when_nothing_is_new() {
        assert!(follow_up_prompt(&[], "", "").contains("no new messages"));
    }
}

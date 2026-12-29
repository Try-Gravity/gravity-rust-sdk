use crate::types::{Message, Role};

const CONVERSATIONAL: [Role; 5] = [
    Role::User,
    Role::Assistant,
    Role::Model,
    Role::System,
    Role::Developer,
];

/// Keep conversational turns and return the last `n` of them.
///
/// Tool, function, and other non-chat roles are dropped so structured
/// output is not sent as ad context.
pub fn last_conversational_messages(messages: &[Message], n: usize) -> Vec<Message> {
    let conversational: Vec<Message> = messages
        .iter()
        .filter(|m| CONVERSATIONAL.contains(&m.role))
        .cloned()
        .collect();
    let start = conversational.len().saturating_sub(n);
    conversational[start..].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_last_two_conversational_turns() {
        let messages = vec![
            Message::new(Role::User, "one"),
            Message::new(Role::Assistant, "two"),
            Message::new(Role::User, "three"),
        ];
        let trimmed = last_conversational_messages(&messages, 2);
        assert_eq!(trimmed.len(), 2);
        assert_eq!(trimmed[0].content, "two");
        assert_eq!(trimmed[1].content, "three");
    }
}

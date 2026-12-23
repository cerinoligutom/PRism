//! Who a comment mentions.
//!
//! The logins are stored with the comment, so it doesn't matter which account
//! synced it or when (issue #486).

/// The logins that `body` mentions, in the form the `mentions` columns have:
/// lower case with a space around each, so that looking for `' alice '` finds
/// `@Alice` but not `@alice-bot`. Empty if it mentions nobody.
///
/// Markdown isn't parsed, so a mention in a quote or a code block counts too.
pub(crate) fn mentioned_logins(body: &str) -> String {
    let mut mentions = String::new();
    let mut parts = body.split('@');
    let mut before = parts.next().unwrap_or_default();
    for after in parts {
        let end = after.find(|c| !is_login_char(c)).unwrap_or(after.len());
        // Logins never end in an underscore, but Markdown's italics do.
        let login = after[..end].trim_end_matches('_');
        let is_address = before.ends_with(|c: char| c.is_ascii_alphanumeric());
        if !login.is_empty() && !is_address {
            if mentions.is_empty() {
                mentions.push(' ');
            }
            mentions.push_str(&login.to_ascii_lowercase());
            mentions.push(' ');
        }
        before = after;
    }
    mentions
}

/// Enterprise Managed Users have an underscore in their login.
fn is_login_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_login_that_is_mentioned() {
        for (body, expected) in [
            ("hey @alice please review", " alice "),
            ("ping @alice", " alice "),
            ("@Alice and @bob-2, thoughts?", " alice bob-2 "),
            (
                "@alice, @alice. (@alice) @alice's",
                " alice alice alice alice ",
            ),
            ("**@alice** _@bob_ |@carol|", " alice bob carol "),
            ("请@alice看一下", " alice "),
            ("cc @alice_acme", " alice_acme "),
        ] {
            assert_eq!(mentioned_logins(body), expected, "{body:?}");
        }
    }

    #[test]
    fn finds_nobody_where_nobody_is_mentioned() {
        for body in ["", "alice", "trailing @", "@ alice", "alice@example.com"] {
            assert_eq!(mentioned_logins(body), "", "{body:?}");
        }
    }

    #[test]
    fn a_longer_login_is_somebody_else() {
        for body in ["@alice-bot", "@alicia", "@alice_two", "@alice123"] {
            assert!(!mentioned_logins(body).contains(" alice "), "{body:?}");
        }
    }
}

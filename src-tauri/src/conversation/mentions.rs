//! Who a comment mentions.
//!
//! The logins are stored with the comment, so it doesn't matter which account
//! synced it or when (issue #486).

/// The logins that a comment mentions, in the form the `mentions` columns have:
/// lower case with a space around each, so that looking for `' alice '` finds
/// `@Alice` but not `@alice-bot`. Empty if it mentions nobody.
///
/// `body_html` is the comment as GitHub renders it, which has a link for each
/// mention. The Markdown doesn't say as much: `@alice` can also be code, or the
/// start of a package name (issue #496).
pub(crate) fn mentioned_logins(body_html: Option<&str>) -> String {
    let logins = body_html
        .unwrap_or_default()
        .split("<a ")
        .skip(1)
        .filter_map(|link| link.split_once('>'))
        .filter(|(attributes, _)| attributes.contains("class=\"user-mention"))
        .filter_map(|(_, rest)| rest.strip_prefix('@')?.split('<').next());

    let mut mentions = String::new();
    for login in logins {
        if mentions.is_empty() {
            mentions.push(' ');
        }
        mentions.push_str(&login.to_ascii_lowercase());
        mentions.push(' ');
    }
    mentions
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GitHub's link for `@login`.
    fn mention(login: &str) -> String {
        format!(
            "<a class=\"user-mention notranslate\" data-hovercard-type=\"user\" \
             data-hovercard-url=\"/users/{login}/hovercard\" \
             data-octo-click=\"hovercard-link-click\" \
             data-octo-dimensions=\"link_type:self\" \
             href=\"https://github.com/{login}\">@{login}</a>"
        )
    }

    #[test]
    fn finds_every_login_that_is_mentioned() {
        let (alice, bob) = (mention("Alice"), mention("bob-2"));
        for (html, expected) in [
            (format!("<p>{alice}</p>"), " alice "),
            (
                format!("<p>{alice} and <strong>{bob}</strong>?</p>"),
                " alice bob-2 ",
            ),
            (
                format!("<blockquote>\n<p>{alice} said so</p>\n</blockquote>"),
                " alice ",
            ),
            (format!("<p>{}</p>", mention("alice_acme")), " alice_acme "),
        ] {
            assert_eq!(mentioned_logins(Some(&html)), expected, "{html}");
        }
    }

    #[test]
    fn finds_nobody_where_nobody_is_mentioned() {
        for html in [
            None,
            Some(""),
            Some("<p>Run <code class=\"notranslate\">npm i @alice/tools</code></p>"),
            Some("<p>@alice/tools and mail@alice</p>"),
            Some("<p><a href=\"https://example.com\" rel=\"nofollow\">@alice</a></p>"),
            Some("<p><a class=\"team-mention\" href=\"https://github.com/orgs/a\">@a/b</a></p>"),
            Some("<pre>&lt;a class=\"user-mention\"&gt;@alice&lt;/a&gt;</pre>"),
        ] {
            assert_eq!(mentioned_logins(html), "", "{html:?}");
        }
    }

    #[test]
    fn a_longer_login_is_somebody_else() {
        for login in ["alice-bot", "alicia", "alice_two", "alice123"] {
            let mentions = mentioned_logins(Some(&mention(login)));
            assert!(!mentions.contains(" alice "), "{mentions:?}");
        }
    }
}

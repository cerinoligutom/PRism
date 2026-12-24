use super::*;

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
    let cases = [
        (format!("<p>{alice}</p>"), vec!["alice"]),
        (
            format!("<p>{alice} and <strong>{bob}</strong>?</p>"),
            vec!["alice", "bob-2"],
        ),
        (
            format!("<p>{}</p>", mention("alice_acme")),
            vec!["alice_acme"],
        ),
    ];
    for (html, expected) in cases {
        assert_eq!(mentioned_logins(&html), expected, "{html}");
    }
}

#[test]
fn mentions_are_compared_without_regard_to_case() {
    let html = mention("Alice");
    assert!(mentions_you(Some(&html), "alice"));
    assert!(mentions_you(Some(&html), "ALICE"));
    assert!(!mentions_you(Some(&html), "bob"));
}

#[test]
fn mentions_inside_a_blockquote_do_not_count() {
    let alice = mention("Alice");
    let nested =
        format!("<blockquote><p>{alice}</p><blockquote><p>{alice}</p></blockquote></blockquote>");
    assert_eq!(mentioned_logins(&nested), Vec::<String>::new());
    let mixed = format!("<p>{alice}</p><blockquote><p>{alice}</p></blockquote>");
    assert_eq!(mentioned_logins(&mixed), vec!["alice"]);
}

#[test]
fn finds_nobody_where_nobody_is_mentioned() {
    for html in [
        "",
        "<p>Run <code class=\"notranslate\">npm i @alice/tools</code></p>",
        "<p>@alice/tools and mail@alice</p>",
        "<p><a href=\"https://example.com\" rel=\"nofollow\">@alice</a></p>",
        "<p><a class=\"team-mention\" href=\"https://github.com/orgs/a\">@a/b</a></p>",
        "<pre>&lt;a class=\"user-mention\"&gt;@alice&lt;/a&gt;</pre>",
    ] {
        assert_eq!(mentioned_logins(html), Vec::<String>::new(), "{html:?}");
    }
    assert!(!mentions_you(None, "alice"));
}

#[test]
fn a_longer_login_is_somebody_else() {
    for login in ["alice-bot", "alicia", "alice_two", "alice123"] {
        let html = mention(login);
        assert!(!mentions_you(Some(&html), "alice"), "{login}");
    }
}

#[test]
fn excerpt_decodes_named_and_numeric_entities() {
    let html = "<p>Tom &amp; Jerry &#39;quoted&#39; &#x1F600; &lt;tag&gt; &nbsp; end</p>";
    assert_eq!(
        excerpt(Some(html)),
        "Tom & Jerry 'quoted' \u{1F600} <tag> end"
    );
}

#[test]
fn excerpt_keeps_emoji_text() {
    let html = "<p>Hello <g-emoji class=\"g-emoji\" alias=\"wave\">\u{1F44B}</g-emoji></p>";
    assert_eq!(excerpt(Some(html)), "Hello \u{1F44B}");
}

#[test]
fn excerpt_skips_nested_quotes_but_keeps_your_words() {
    let html = "<p>Mine</p><blockquote><p>theirs <blockquote>inner</blockquote></p></blockquote><p>also mine</p>";
    assert_eq!(excerpt(Some(html)), "Mine also mine");
}

#[test]
fn excerpt_uses_the_quote_when_nothing_else_is_left() {
    let html = "<blockquote><p>quoted words</p></blockquote>";
    assert_eq!(excerpt(Some(html)), "quoted words");
}

#[test]
fn excerpt_replaces_pre_with_code_and_skips_tables() {
    let html = "<p>Try <code>cargo test</code></p><table><tr><td>no</td></tr></table><pre><code>fn main() {}</code></pre>";
    assert_eq!(excerpt(Some(html)), "Try cargo test [code]");
}

#[test]
fn excerpt_leaves_out_details() {
    let html =
        "<p>I found 2 issues.</p><details><summary>Details</summary><pre>stack</pre></details>";
    assert_eq!(excerpt(Some(html)), "I found 2 issues.");
    assert_eq!(
        excerpt(Some("<details><summary>Log</summary><p>boom</p></details>")),
        "Log boom"
    );
}

#[test]
fn excerpt_reads_img_alt_text() {
    assert_eq!(
        excerpt(Some("<p>See <img src=\"x\" alt=\"the diagram\"> here</p>")),
        "See the diagram here"
    );
    assert_eq!(excerpt(Some("<p><img alt=\"only\"></p>")), "only");
}

#[test]
fn excerpt_collapses_to_one_line() {
    assert_eq!(excerpt(Some("<p>a\n\t b\r\n  c</p>")), "a b c");
    assert_eq!(excerpt(Some("<p>  </p>")), "");
    assert_eq!(excerpt(Some("")), "");
    assert_eq!(excerpt(None), "");
}

#[test]
fn excerpt_never_cuts_inside_a_character() {
    let exactly = "a".repeat(EXCERPT_LENGTH);
    assert_eq!(excerpt(Some(&exactly)), exactly);
    assert_eq!(excerpt(Some(&exactly)).chars().count(), EXCERPT_LENGTH);

    let long = format!("{}\u{1F600}\u{1F600}", "a".repeat(EXCERPT_LENGTH - 1));
    let cut = excerpt(Some(&format!("<p>{long}</p>")));
    assert_eq!(cut.chars().count(), EXCERPT_LENGTH);
    assert!(cut.ends_with('\u{1F600}'));

    let accented = "\u{00E9}".repeat(EXCERPT_LENGTH + 5);
    assert_eq!(excerpt(Some(&accented)).chars().count(), EXCERPT_LENGTH);
}

#[test]
fn broken_html_does_not_panic_or_loop() {
    let cases = [
        "<p>Hello <b>world",
        "one < two",
        "<a href=\"unterminated",
        "<",
        "</",
        "<!-- unclosed",
        "&#x110000; &#; &unknown; &amp",
        "<p>text</p></p></div>",
    ];
    for html in cases {
        let _ = excerpt(Some(html));
        let _ = mentioned_logins(html);
    }
    assert_eq!(excerpt(Some("<p>Hello <b>world")), "Hello world");
    assert_eq!(excerpt(Some("one < two")), "one < two");
}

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
        excerpt(Some(html), ""),
        "Tom & Jerry 'quoted' \u{1F600} <tag> end"
    );
}

#[test]
fn excerpt_keeps_emoji_text() {
    let html = "<p>Hello <g-emoji class=\"g-emoji\" alias=\"wave\">\u{1F44B}</g-emoji></p>";
    assert_eq!(excerpt(Some(html), ""), "Hello \u{1F44B}");
}

#[test]
fn excerpt_skips_nested_quotes_but_keeps_your_words() {
    let html = "<p>Mine</p><blockquote><p>theirs <blockquote>inner</blockquote></p></blockquote><p>also mine</p>";
    assert_eq!(excerpt(Some(html), ""), "Mine also mine");
}

#[test]
fn excerpt_uses_the_quote_when_nothing_else_is_left() {
    let html = "<blockquote><p>quoted words</p></blockquote>";
    assert_eq!(excerpt(Some(html), ""), "quoted words");
}

#[test]
fn excerpt_replaces_pre_with_code_and_skips_tables() {
    let html = "<p>Try <code>cargo test</code></p><table><tr><td>no</td></tr></table><pre><code>fn main() {}</code></pre>";
    assert_eq!(excerpt(Some(html), ""), "Try cargo test [code]");
}

#[test]
fn excerpt_leaves_out_details() {
    let html =
        "<p>I found 2 issues.</p><details><summary>Details</summary><pre>stack</pre></details>";
    assert_eq!(excerpt(Some(html), ""), "I found 2 issues.");
    assert_eq!(
        excerpt(
            Some("<details><summary>Log</summary><p>boom</p></details>"),
            ""
        ),
        "Log boom"
    );
}

#[test]
fn excerpt_reads_img_alt_text() {
    assert_eq!(
        excerpt(
            Some("<p>See <img src=\"x\" alt=\"the diagram\"> here</p>"),
            ""
        ),
        "See the diagram here"
    );
    assert_eq!(excerpt(Some("<p><img alt=\"only\"></p>"), ""), "only");
}

#[test]
fn excerpt_collapses_to_one_line() {
    assert_eq!(excerpt(Some("<p>a\n\t b\r\n  c</p>"), ""), "a b c");
    assert_eq!(excerpt(Some("<p>  </p>"), ""), "");
    assert_eq!(excerpt(Some(""), ""), "");
    assert_eq!(excerpt(None, ""), "");
}

#[test]
fn excerpt_never_cuts_inside_a_character() {
    let exactly = "a".repeat(EXCERPT_LENGTH);
    assert_eq!(excerpt(Some(&exactly), ""), exactly);
    assert_eq!(excerpt(Some(&exactly), "").chars().count(), EXCERPT_LENGTH);

    let long = format!("{}\u{1F600}\u{1F600}", "a".repeat(EXCERPT_LENGTH - 1));
    let cut = excerpt(Some(&format!("<p>{long}</p>")), "");
    assert_eq!(cut.chars().count(), EXCERPT_LENGTH);
    assert!(cut.ends_with('\u{1F600}'));

    let accented = "\u{00E9}".repeat(EXCERPT_LENGTH + 5);
    assert_eq!(excerpt(Some(&accented), "").chars().count(), EXCERPT_LENGTH);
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
        let _ = excerpt(Some(html), "");
        let _ = mentioned_logins(html);
    }
    assert_eq!(excerpt(Some("<p>Hello <b>world"), ""), "Hello world");
    assert_eq!(excerpt(Some("one < two"), ""), "one < two");
}

#[test]
fn excerpt_skips_headings_unless_nothing_else_is_left() {
    let html = "<h3>Description</h3><p>Fixes the cache. @ada please look.</p>";
    assert_eq!(
        excerpt(Some(html), "ada"),
        "Fixes the cache. @ada please look."
    );
    assert_eq!(
        excerpt(
            Some("<h2>Summary</h2><p>Real words.</p><h4>Details</h4>"),
            ""
        ),
        "Real words."
    );
    assert_eq!(
        excerpt(Some("<h1>Only a heading</h1>"), ""),
        "Only a heading"
    );
}

#[test]
fn excerpt_reanchors_to_a_mention_far_down() {
    let ada = mention("ada");
    let html = format!(
        "<h3>Summary</h3><p>{}</p><p>cc {ada} for the schema</p>",
        "x".repeat(300)
    );
    assert_eq!(excerpt(Some(&html), "ada"), "... cc @ada for the schema");
}

#[test]
fn excerpt_keeps_the_start_when_the_mention_is_near_the_start() {
    let ada = mention("ada");
    let html = format!(
        "<p>{ada} please look.</p><p>{}</p>",
        "later words ".repeat(10)
    );
    let expected = format!("@ada please look. {}", "later words ".repeat(10))
        .trim()
        .to_string();
    assert_eq!(excerpt(Some(&html), "ada"), expected);
    assert!(!excerpt(Some(&html), "ada").starts_with("... "));
}

#[test]
fn excerpt_starts_at_the_sentence_with_a_far_mention() {
    let ada = mention("ada");
    let html = format!("<p>{}Then {ada} decides. More.</p>", "Word. ".repeat(50));
    assert_eq!(excerpt(Some(&html), "ada"), "... Then @ada decides. More.");
}

#[test]
fn excerpt_starts_at_a_word_before_a_very_far_mention_in_a_sentence() {
    let ada = mention("ada");
    let html = format!("<p>{}{ada} tail</p>", "word ".repeat(30),);
    let expected = format!("... {}@ada tail", "word ".repeat(12));
    assert_eq!(excerpt(Some(&html), "ada"), expected);
}

#[test]
fn excerpt_treats_br_blocks_list_items_table_cells_and_details_as_lines() {
    let ada = mention("ada");
    let before = "x".repeat(300);
    let cases = [
        format!("<p>{before}<br>cc {ada} here</p>"),
        format!("<ul><li>{before}</li><li>cc {ada} here</li></ul>"),
        format!("<p>{before}</p><table><tr><td>cc {ada} here</td></tr></table>"),
        format!("<p>{before}</p><details><summary>More</summary><p>cc {ada} here</p></details>"),
    ];
    for html in cases {
        assert_eq!(excerpt(Some(&html), "ada"), "... cc @ada here", "{html}");
    }
    let logs =
        format!("<p>{before}</p><p>cc {ada} here</p><details><summary>Log</summary>boom</details>");
    assert_eq!(excerpt(Some(&logs), "ada"), "... cc @ada here");
    let quoted = format!("<p>{before}</p><blockquote><p>{ada} quoted</p></blockquote>");
    let result = excerpt(Some(&quoted), "ada");
    assert!(!result.starts_with("... "));
    assert!(!result.contains("@ada"));
}

#[test]
fn excerpt_counts_the_prefix_towards_the_limit() {
    let ada = mention("ada");
    let html = format!(
        "<p>{}</p><p>{ada} {}</p>",
        "x".repeat(300),
        "\u{1F600}".repeat(400)
    );
    let result = excerpt(Some(&html), "ada");
    assert!(result.starts_with("... @ada "));
    assert_eq!(result.chars().count(), EXCERPT_LENGTH);
}

fn xorshift(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}

const MARKUP_PIECES: &[&str] = &[
    "<p>",
    "</p>",
    "<div>",
    "</div>",
    "<blockquote>",
    "</blockquote>",
    "<pre>",
    "</pre>",
    "<code>",
    "</code>",
    "<h2>",
    "</h2>",
    "<details>",
    "</details>",
    "<table>",
    "</table>",
    "<tr>",
    "<td>",
    "</td>",
    "<ul>",
    "<li>",
    "</li>",
    "</ul>",
    "<br>",
    "<hr>",
    "<img>",
    "<p",
    "</p",
    "<a href=\"",
    "<!--",
    "</",
    "<!",
    "<?",
    "<p><div></p>",
    "</blockquote></div>",
    "<li><p></li></p>",
    "<p class=note>",
    "<p class=\"note\">",
    "<p class='note'>",
    "<img alt=diagram>",
    "<img alt=\"diagram\">",
    "<img alt='diagram'>",
    "<img alt=\"a > b\">",
    "<img alt=\"unclosed>",
    "<a href=https://github.com/ada>@ada</a>",
    "<a class=user-mention href=/users/ada>@ada</a>",
    "&amp;",
    "&#39;",
    "&#x1F600;",
    "&nbsp;",
    "&mdash;",
    "&hellip;",
    "&unknown;",
    "&amp",
    "&",
    "&#",
    "&#x",
    "&#;",
    "&#x110000;",
    "&#999999999999999999999999999999;",
    "&#xD800;",
    "&;",
    "<!-- comment -->",
    "<!-- unclosed",
    "<!-->",
    "<!-- <p>inside</p> -->",
    "caf\u{00E9}",
    "e\u{0301}",
    "\u{0301}",
    "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}\u{1F466}",
    "\u{130}",
    "\u{130}stanbul",
    "\u{2028}",
    "\u{2029}",
    "\0",
    "a\0b",
    " ",
    "\n",
    "text",
    "word ",
];

#[test]
fn random_markup_never_panics_and_keeps_the_excerpt_limit() {
    let ada = mention("ada");
    let long = "a".repeat(EXCERPT_LENGTH + 20);
    let mut pieces = MARKUP_PIECES.to_vec();
    pieces.push(&ada);
    pieces.push(&long);
    let mut seed: u32 = 0x2545_F491;
    for _ in 0..2_000 {
        let count = 4 + (xorshift(&mut seed) % 37) as usize;
        let mut html = String::new();
        for _ in 0..count {
            html.push_str(pieces[(xorshift(&mut seed) as usize) % pieces.len()]);
        }
        let text = excerpt(Some(&html), "ada");
        assert!(text.chars().count() <= EXCERPT_LENGTH, "{html:?}");
        let _ = mentions_you(Some(&html), "ada");
        let _ = mentioned_logins(&html);
    }
}

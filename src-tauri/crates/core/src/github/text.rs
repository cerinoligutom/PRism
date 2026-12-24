//! Turns GitHub's rendered HTML into the plain text and mention checks PRism
//! needs, without an HTML library.

use crate::model::facts::EXCERPT_LENGTH;

#[derive(Debug, Clone, Copy)]
enum Token<'a> {
    Start {
        name: &'a str,
        attrs: &'a str,
        self_closing: bool,
    },
    End {
        name: &'a str,
    },
    Text(&'a str),
}

pub(super) fn excerpt(html: Option<&str>) -> String {
    let html = html.unwrap_or("");
    if html.is_empty() {
        return String::new();
    }
    let tokens = tokenize(html);
    let mut text = extract(&tokens, true);
    if text.is_empty() {
        text = extract(&tokens, false);
    }
    truncate(&text)
}

pub(super) fn mentions_you(html: Option<&str>, login: &str) -> bool {
    if login.is_empty() {
        return false;
    }
    mentioned_logins(html.unwrap_or(""))
        .iter()
        .any(|mentioned| mentioned.eq_ignore_ascii_case(login))
}

pub(super) fn mentioned_logins(html: &str) -> Vec<String> {
    let mut logins = Vec::new();
    let mut blockquote_depth = 0usize;
    let mut current: Option<String> = None;
    for token in tokenize(html) {
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => {
                if is_name(name, "blockquote") {
                    if !self_closing {
                        blockquote_depth += 1;
                    }
                } else if is_name(name, "a")
                    && blockquote_depth == 0
                    && has_class(attrs, "user-mention")
                {
                    current = Some(String::new());
                }
            }
            Token::End { name } => {
                if is_name(name, "blockquote") {
                    blockquote_depth = blockquote_depth.saturating_sub(1);
                } else if is_name(name, "a")
                    && let Some(text) = current.take()
                    && let Some(login) = text.trim().strip_prefix('@')
                {
                    let login = login.trim();
                    if !login.is_empty() {
                        logins.push(login.to_ascii_lowercase());
                    }
                }
            }
            Token::Text(text) => {
                if blockquote_depth == 0
                    && let Some(current) = current.as_mut()
                {
                    current.push_str(&decode_entities(text));
                }
            }
        }
    }
    logins
}

fn extract(tokens: &[Token<'_>], exclude: bool) -> String {
    let mut extractor = Extractor {
        out: String::new(),
        suppress: Vec::new(),
        pre_depth: 0,
        exclude,
    };
    for token in tokens {
        match *token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => extractor.start(name, attrs, self_closing),
            Token::End { name } => extractor.end(name),
            Token::Text(text) => extractor.text(text),
        }
    }
    extractor
        .out
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

struct Extractor {
    out: String,
    suppress: Vec<&'static str>,
    pre_depth: usize,
    exclude: bool,
}

impl Extractor {
    fn start(&mut self, name: &str, attrs: &str, self_closing: bool) {
        if self.exclude {
            if let Some(tag) = suppress_name(name) {
                if !self_closing {
                    self.suppress.push(tag);
                }
                return;
            }
            if !self.suppress.is_empty() {
                return;
            }
        }
        if is_name(name, "pre") {
            if self.pre_depth == 0 {
                self.space();
                self.out.push_str("[code]");
                self.space();
            }
            if !self_closing {
                self.pre_depth += 1;
            }
            return;
        }
        if self.pre_depth > 0 {
            return;
        }
        if is_name(name, "img") {
            self.image(attrs);
            return;
        }
        if is_block(name) {
            self.space();
        }
    }

    fn end(&mut self, name: &str) {
        if self.exclude {
            if let Some(tag) = suppress_name(name) {
                if let Some(position) = self.suppress.iter().rposition(|open| *open == tag) {
                    self.suppress.truncate(position);
                }
                return;
            }
            if !self.suppress.is_empty() {
                return;
            }
        }
        if is_name(name, "pre") {
            self.pre_depth = self.pre_depth.saturating_sub(1);
            self.space();
            return;
        }
        if self.pre_depth > 0 {
            return;
        }
        if is_block(name) {
            self.space();
        }
    }

    fn text(&mut self, text: &str) {
        if self.pre_depth > 0 || !self.suppress.is_empty() {
            return;
        }
        self.out.push_str(&decode_entities(text));
    }

    fn image(&mut self, attrs: &str) {
        let Some(alt) = attribute(attrs, "alt") else {
            return;
        };
        let alt = decode_entities(alt);
        if !alt.is_empty() {
            self.space();
            self.out.push_str(&alt);
            self.space();
        }
    }

    fn space(&mut self) {
        self.out.push(' ');
    }
}

fn truncate(text: &str) -> String {
    if text.chars().count() <= EXCERPT_LENGTH {
        return text.to_string();
    }
    text.chars()
        .take(EXCERPT_LENGTH)
        .collect::<String>()
        .trim_end()
        .to_string()
}

fn tokenize(input: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < input.len() {
        if input.as_bytes()[i] == b'<'
            && let Some((token, next)) = parse_markup(input, i)
        {
            if let Some(token) = token {
                tokens.push(token);
            }
            i = next;
            continue;
        }
        let search_from = if input.as_bytes()[i] == b'<' {
            i + 1
        } else {
            i
        };
        let next = input[search_from..]
            .find('<')
            .map(|offset| search_from + offset)
            .unwrap_or(input.len());
        tokens.push(Token::Text(&input[i..next]));
        i = next;
    }
    tokens
}

fn parse_markup(input: &str, start: usize) -> Option<(Option<Token<'_>>, usize)> {
    let rest = &input[start + 1..];
    if rest.starts_with("!--") {
        let next = input[start..]
            .find("-->")
            .map(|offset| start + offset + 3)
            .unwrap_or(input.len());
        return Some((None, next));
    }
    if rest.starts_with('!') || rest.starts_with('?') {
        let next = input[start..]
            .find('>')
            .map(|offset| start + offset + 1)
            .unwrap_or(input.len());
        return Some((None, next));
    }
    if let Some(after_slash) = rest.strip_prefix('/') {
        if !after_slash
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphabetic)
        {
            return None;
        }
        let name_start = start + 2;
        let name_end = scan_name(input, name_start);
        let tag_end = input[name_end..].find('>')? + name_end;
        return Some((
            Some(Token::End {
                name: &input[name_start..name_end],
            }),
            tag_end + 1,
        ));
    }
    if !rest.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) {
        return None;
    }
    let name_start = start + 1;
    let name_end = scan_name(input, name_start);
    let tag_end = scan_tag_end(input, name_end)?;
    let mut attrs_end = tag_end;
    trim_ascii_whitespace_end(input, name_end, &mut attrs_end);
    let self_closing = attrs_end > name_end && input.as_bytes()[attrs_end - 1] == b'/';
    if self_closing {
        attrs_end -= 1;
        trim_ascii_whitespace_end(input, name_end, &mut attrs_end);
    }
    Some((
        Some(Token::Start {
            name: &input[name_start..name_end],
            attrs: &input[name_end..attrs_end],
            self_closing,
        }),
        tag_end + 1,
    ))
}

fn scan_name(input: &str, start: usize) -> usize {
    let mut i = start;
    let bytes = input.as_bytes();
    while i < bytes.len()
        && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-' || bytes[i] == b':')
    {
        i += 1;
    }
    i
}

fn scan_tag_end(input: &str, start: usize) -> Option<usize> {
    let bytes = input.as_bytes();
    let mut quote: Option<u8> = None;
    let mut i = start;
    while i < bytes.len() {
        let byte = bytes[i];
        match quote {
            Some(open) if byte == open => quote = None,
            Some(_) => {}
            None if byte == b'"' || byte == b'\'' => quote = Some(byte),
            None if byte == b'>' => return Some(i),
            None => {}
        }
        i += 1;
    }
    None
}

fn trim_ascii_whitespace_end(input: &str, minimum: usize, end: &mut usize) {
    let bytes = input.as_bytes();
    while *end > minimum && bytes[*end - 1].is_ascii_whitespace() {
        *end -= 1;
    }
}

fn attribute<'a>(attrs: &'a str, wanted: &str) -> Option<&'a str> {
    let mut rest = attrs;
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            return None;
        }
        let name_end = rest
            .find(|character: char| {
                character.is_whitespace() || character == '=' || character == '/'
            })
            .unwrap_or(rest.len());
        let name = &rest[..name_end];
        rest = rest[name_end..].trim_start();
        if let Some(after_equals) = rest.strip_prefix('=') {
            rest = after_equals.trim_start();
            let (value, after_value) = match rest.chars().next() {
                Some(quote @ ('"' | '\'')) => {
                    let quoted = &rest[quote.len_utf8()..];
                    let end = quoted.find(quote).unwrap_or(quoted.len());
                    (
                        &quoted[..end],
                        if end < quoted.len() {
                            &quoted[end + quote.len_utf8()..]
                        } else {
                            ""
                        },
                    )
                }
                _ => {
                    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
                    (&rest[..end], &rest[end..])
                }
            };
            if name.eq_ignore_ascii_case(wanted) {
                return Some(value);
            }
            rest = after_value;
        } else if name.is_empty() {
            return None;
        }
    }
}

fn has_class(attrs: &str, wanted: &str) -> bool {
    attribute(attrs, "class")
        .is_some_and(|classes| classes.split_whitespace().any(|class| class == wanted))
}

fn decode_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        let rest = &input[i..];
        let character = rest.chars().next().expect("i is a character boundary");
        if character != '&' {
            out.push(character);
            i += character.len_utf8();
            continue;
        }
        if let Some((decoded, consumed)) = decode_entity(rest) {
            out.push(decoded);
            i += consumed;
        } else {
            out.push('&');
            i += 1;
        }
    }
    out
}

fn decode_entity(rest: &str) -> Option<(char, usize)> {
    let bytes = rest.as_bytes();
    if bytes.get(1) == Some(&b'#') {
        return decode_numeric_entity(rest);
    }
    let mut i = 1;
    while i < bytes.len() && bytes[i].is_ascii_alphanumeric() && i <= 32 {
        i += 1;
    }
    if bytes.get(i) != Some(&b';') || i == 1 {
        return None;
    }
    let name = &rest[1..i];
    named_entity(name).map(|character| (character, i + 1))
}

fn decode_numeric_entity(rest: &str) -> Option<(char, usize)> {
    let bytes = rest.as_bytes();
    let mut i = 2;
    let radix = if matches!(bytes.get(i), Some(b'x' | b'X')) {
        i += 1;
        16
    } else {
        10
    };
    let mut value: u32 = 0;
    let mut digits = 0usize;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte == b';' {
            return if digits == 0 {
                None
            } else {
                let character = char::from_u32(value)?;
                Some((character, i + 1))
            };
        }
        let digit = match byte {
            b'0'..=b'9' => (byte - b'0') as u32,
            b'a'..=b'f' if radix == 16 => (byte - b'a' + 10) as u32,
            b'A'..=b'F' if radix == 16 => (byte - b'A' + 10) as u32,
            _ => return None,
        };
        value = value.checked_mul(radix)?.checked_add(digit)?;
        digits += 1;
        i += 1;
    }
    None
}

fn named_entity(name: &str) -> Option<char> {
    let character = match name {
        "amp" | "AMP" => '&',
        "lt" | "LT" => '<',
        "gt" | "GT" => '>',
        "quot" | "QUOT" => '"',
        "apos" => '\'',
        "nbsp" => '\u{00A0}',
        "copy" => '\u{00A9}',
        "reg" => '\u{00AE}',
        "trade" => '\u{2122}',
        "hellip" => '\u{2026}',
        "mdash" => '\u{2014}',
        "ndash" => '\u{2013}',
        "lsquo" => '\u{2018}',
        "rsquo" => '\u{2019}',
        "ldquo" => '\u{201C}',
        "rdquo" => '\u{201D}',
        "laquo" => '\u{00AB}',
        "raquo" => '\u{00BB}',
        "bull" => '\u{2022}',
        "middot" => '\u{00B7}',
        "times" => '\u{00D7}',
        "divide" => '\u{00F7}',
        "plusmn" => '\u{00B1}',
        "deg" => '\u{00B0}',
        "frac12" => '\u{00BD}',
        "frac14" => '\u{00BC}',
        "frac34" => '\u{00BE}',
        "larr" => '\u{2190}',
        "rarr" => '\u{2192}',
        "uarr" => '\u{2191}',
        "darr" => '\u{2193}',
        "harr" => '\u{2194}',
        "euro" => '\u{20AC}',
        "pound" => '\u{00A3}',
        "yen" => '\u{00A5}',
        "cent" => '\u{00A2}',
        "sect" => '\u{00A7}',
        "para" => '\u{00B6}',
        "dagger" => '\u{2020}',
        "Dagger" => '\u{2021}',
        "permil" => '\u{2030}',
        "prime" => '\u{2032}',
        "Prime" => '\u{2033}',
        "oline" => '\u{203E}',
        "frasl" => '\u{2044}',
        "lrm" => '\u{200E}',
        "rlm" => '\u{200F}',
        "zwj" => '\u{200D}',
        "zwnj" => '\u{200C}',
        _ => return None,
    };
    Some(character)
}

fn is_name(name: &str, expected: &str) -> bool {
    name.eq_ignore_ascii_case(expected)
}

fn suppress_name(name: &str) -> Option<&'static str> {
    if is_name(name, "blockquote") {
        Some("blockquote")
    } else if is_name(name, "table") {
        Some("table")
    } else if is_name(name, "details") {
        Some("details")
    } else {
        None
    }
}

fn is_block(name: &str) -> bool {
    const BLOCK_TAGS: &[&str] = &[
        "address",
        "article",
        "aside",
        "blockquote",
        "br",
        "dd",
        "details",
        "div",
        "dl",
        "dt",
        "fieldset",
        "figcaption",
        "figure",
        "footer",
        "form",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "header",
        "hr",
        "li",
        "main",
        "nav",
        "ol",
        "p",
        "pre",
        "section",
        "summary",
        "table",
        "tbody",
        "td",
        "tfoot",
        "th",
        "thead",
        "tr",
        "ul",
    ];
    BLOCK_TAGS.iter().any(|tag| is_name(name, tag))
}

#[cfg(test)]
mod tests;

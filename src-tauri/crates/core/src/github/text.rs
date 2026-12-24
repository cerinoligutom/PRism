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

pub(super) fn excerpt(html: Option<&str>, login: &str) -> String {
    let html = html.unwrap_or("");
    if html.is_empty() {
        return String::new();
    }
    let lines = scan(html);
    let normal: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| !line.flags.excluded())
        .map(|(index, _)| index)
        .collect();
    let fallback = normal.is_empty();
    let baseline_indices: Vec<usize> = if fallback {
        (0..lines.len()).collect()
    } else {
        normal
    };
    let baseline = join_lines(&lines, &baseline_indices);
    let Some((line_index, start_in_line)) =
        mention_start(&lines, &baseline_indices, login, fallback)
    else {
        return truncate(&baseline);
    };
    start_at_mention(&lines, line_index, start_in_line, fallback)
}

fn mention_start(
    lines: &[Line],
    baseline_indices: &[usize],
    login: &str,
    fallback: bool,
) -> Option<(usize, usize)> {
    let (line_index, mention) = first_mention(lines, login, fallback)?;
    let offset = baseline_indices
        .iter()
        .position(|index| *index == line_index)
        .map(|position| {
            let before: usize = baseline_indices[..position]
                .iter()
                .map(|index| lines[*index].text.chars().count() + 1)
                .sum();
            before + mention.start
        })
        .unwrap_or(usize::MAX);
    if offset < 100 {
        return None;
    }
    let mut start = 0;
    let line = &lines[line_index].text;
    if mention.start > 100 {
        start = sentence_start(line, mention.start);
        if mention.start - start > 100 {
            start = word_start_before(line, mention.start, 60);
        }
    }
    Some((line_index, start))
}

fn start_at_mention(lines: &[Line], line_index: usize, start: usize, fallback: bool) -> String {
    let in_hidden = lines[line_index].flags.hidden;
    let flow: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| {
            !line.flags.blockquote
                && (in_hidden || !line.flags.hidden)
                && (fallback || !line.flags.heading)
        })
        .map(|(index, _)| index)
        .collect();
    let Some(position) = flow.iter().position(|index| *index == line_index) else {
        return String::new();
    };
    let mut parts = Vec::with_capacity(flow.len() - position);
    for (offset, index) in flow[position..].iter().enumerate() {
        let text = &lines[*index].text;
        if offset == 0 {
            parts.push(slice_from(text, start).to_string());
        } else {
            parts.push(text.clone());
        }
    }
    let mut text = parts.join(" ");
    if position > 0 || start > 0 {
        text = format!("... {text}");
    }
    truncate(&text)
}

fn first_mention<'a>(
    lines: &'a [Line],
    login: &str,
    fallback: bool,
) -> Option<(usize, &'a Mention)> {
    if login.is_empty() {
        return None;
    }
    lines.iter().enumerate().find_map(|(index, line)| {
        if line.flags.blockquote || (!fallback && line.flags.heading) {
            return None;
        }
        line.mentions
            .iter()
            .find(|mention| mention.login.eq_ignore_ascii_case(login))
            .map(|mention| (index, mention))
    })
}

fn join_lines(lines: &[Line], indices: &[usize]) -> String {
    indices
        .iter()
        .map(|index| lines[*index].text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn slice_from(text: &str, start: usize) -> &str {
    let index = text
        .char_indices()
        .nth(start)
        .map(|(index, _)| index)
        .unwrap_or(text.len());
    &text[index..]
}

fn sentence_start(text: &str, offset: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut start = 0;
    let mut index = 0;
    while index < offset && index < chars.len() {
        if matches!(chars[index], '.' | '!' | '?') {
            let mut next = index + 1;
            while next < chars.len() && matches!(chars[next], '"' | '\'' | ')' | ']' | '}') {
                next += 1;
            }
            if next >= chars.len() || chars[next].is_whitespace() {
                while next < chars.len() && chars[next].is_whitespace() {
                    next += 1;
                }
                if next <= offset {
                    start = next;
                }
                index = next;
                continue;
            }
        }
        index += 1;
    }
    start
}

fn word_start_before(text: &str, mention: usize, max_back: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mention = mention.min(chars.len());
    let lower = mention.saturating_sub(max_back);
    for index in lower..mention {
        if !chars[index].is_whitespace() && (index == 0 || chars[index - 1].is_whitespace()) {
            return index;
        }
    }
    mention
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
    scan(html)
        .into_iter()
        .flat_map(|line| line.mentions.into_iter().map(|mention| mention.login))
        .collect()
}

#[derive(Debug, Clone, Copy, Default)]
struct LineFlags {
    blockquote: bool,
    heading: bool,
    hidden: bool,
}

impl LineFlags {
    fn excluded(self) -> bool {
        self.blockquote || self.heading || self.hidden
    }
}

#[derive(Debug, Clone)]
struct Mention {
    start: usize,
    login: String,
}

#[derive(Debug, Clone)]
struct Line {
    text: String,
    flags: LineFlags,
    mentions: Vec<Mention>,
}

struct OpenMention {
    text: String,
    start: Option<usize>,
}

#[derive(Default)]
struct Scanner {
    lines: Vec<Line>,
    current: String,
    current_mentions: Vec<Mention>,
    current_flags: Option<LineFlags>,
    pending_space: bool,
    blockquote_depth: usize,
    heading_depth: usize,
    hidden_depth: usize,
    pre_depth: usize,
    mention_open: Option<OpenMention>,
}

fn scan(html: &str) -> Vec<Line> {
    let mut scanner = Scanner::default();
    for token in tokenize(html) {
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => scanner.start(name, attrs, self_closing),
            Token::End { name } => scanner.end(name),
            Token::Text(text) => scanner.text(text),
        }
    }
    scanner.flush_line();
    scanner.lines
}

impl Scanner {
    fn start(&mut self, name: &str, attrs: &str, self_closing: bool) {
        if is_name(name, "pre") {
            if self.pre_depth == 0 {
                self.flush_line();
                self.push_space();
                self.push_text("[code]");
                self.push_space();
            }
            if !self_closing {
                self.pre_depth += 1;
            }
            return;
        }
        if self.pre_depth > 0 {
            return;
        }
        if is_block(name) {
            self.flush_line();
        }
        if is_name(name, "a") && self.blockquote_depth == 0 && has_class(attrs, "user-mention") {
            self.mention_open = Some(OpenMention {
                text: String::new(),
                start: None,
            });
        }
        if is_name(name, "img") {
            self.image(attrs);
        }
        if self_closing {
            return;
        }
        if is_name(name, "blockquote") {
            self.blockquote_depth += 1;
        } else if is_heading(name) {
            self.heading_depth += 1;
        } else if is_name(name, "table") || is_name(name, "details") {
            self.hidden_depth += 1;
        }
    }

    fn end(&mut self, name: &str) {
        if is_name(name, "pre") {
            self.flush_line();
            self.pre_depth = self.pre_depth.saturating_sub(1);
            return;
        }
        if self.pre_depth > 0 {
            return;
        }
        if is_name(name, "a") {
            self.close_mention();
        }
        if is_block(name) {
            self.flush_line();
        }
        if is_name(name, "blockquote") {
            self.blockquote_depth = self.blockquote_depth.saturating_sub(1);
        } else if is_heading(name) {
            self.heading_depth = self.heading_depth.saturating_sub(1);
        } else if is_name(name, "table") || is_name(name, "details") {
            self.hidden_depth = self.hidden_depth.saturating_sub(1);
        }
    }

    fn text(&mut self, text: &str) {
        if self.pre_depth > 0 {
            return;
        }
        let decoded = decode_entities(text);
        if self.blockquote_depth == 0
            && let Some(open) = self.mention_open.as_mut()
        {
            open.text.push_str(&decoded);
        }
        self.push_text(&decoded);
    }

    fn image(&mut self, attrs: &str) {
        let Some(raw) = attribute(attrs, "alt") else {
            return;
        };
        let alt = decode_entities(raw);
        if !alt.is_empty() {
            self.push_space();
            self.push_text(&alt);
            self.push_space();
        }
    }

    fn close_mention(&mut self) {
        let Some(open) = self.mention_open.take() else {
            return;
        };
        let Some(login) = open
            .text
            .trim()
            .strip_prefix('@')
            .map(str::trim)
            .filter(|login| !login.is_empty())
        else {
            return;
        };
        let Some(start) = open.start else {
            return;
        };
        if start > self.current.chars().count() {
            return;
        }
        self.current_mentions.push(Mention {
            start,
            login: login.to_ascii_lowercase(),
        });
    }

    fn push_text(&mut self, text: &str) {
        for character in text.chars() {
            if !character.is_whitespace() {
                let needs_start = self
                    .mention_open
                    .as_ref()
                    .is_some_and(|open| open.start.is_none());
                if needs_start {
                    let mut start = self.current.chars().count();
                    if self.pending_space && !self.current.is_empty() {
                        start += 1;
                    }
                    if let Some(open) = self.mention_open.as_mut() {
                        open.start = Some(start);
                    }
                }
            }
            self.push_char(character);
        }
    }

    fn push_char(&mut self, character: char) {
        if character.is_whitespace() {
            if !self.current.is_empty() {
                self.pending_space = true;
            }
            return;
        }
        if self.pending_space && !self.current.is_empty() {
            self.current.push(' ');
        }
        self.pending_space = false;
        if self.current_flags.is_none() {
            self.current_flags = Some(LineFlags {
                blockquote: self.blockquote_depth > 0,
                heading: self.heading_depth > 0,
                hidden: self.hidden_depth > 0,
            });
        }
        self.current.push(character);
    }

    fn push_space(&mut self) {
        if !self.current.is_empty() {
            self.pending_space = true;
        }
    }

    fn flush_line(&mut self) {
        self.pending_space = false;
        if self.current.is_empty() {
            self.current_mentions.clear();
            self.current_flags = None;
            return;
        }
        let flags = self.current_flags.take().unwrap_or_default();
        let text = std::mem::take(&mut self.current);
        let mentions = std::mem::take(&mut self.current_mentions);
        self.lines.push(Line {
            text,
            flags,
            mentions,
        });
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

fn is_heading(name: &str) -> bool {
    ["h1", "h2", "h3", "h4", "h5", "h6"]
        .iter()
        .any(|heading| is_name(name, heading))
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

//! Turns GitHub's rendered HTML into the plain text and mention checks PRism
//! needs, without an HTML library.

mod html;

use self::html::{Token, attribute, decode_entities, has_class, is_name, tokenize};
use crate::model::facts::EXCERPT_LENGTH;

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

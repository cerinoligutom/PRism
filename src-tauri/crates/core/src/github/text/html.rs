//! Just enough of an HTML reader for what GitHub renders: tags, their
//! attributes and character references.

#[derive(Debug, Clone, Copy)]
pub(super) enum Token<'a> {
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

pub(super) fn tokenize(input: &str) -> Vec<Token<'_>> {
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

pub(super) fn attribute<'a>(attrs: &'a str, wanted: &str) -> Option<&'a str> {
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

pub(super) fn has_class(attrs: &str, wanted: &str) -> bool {
    attribute(attrs, "class")
        .is_some_and(|classes| classes.split_whitespace().any(|class| class == wanted))
}

pub(super) fn decode_entities(input: &str) -> String {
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

pub(super) fn is_name(name: &str, expected: &str) -> bool {
    name.eq_ignore_ascii_case(expected)
}

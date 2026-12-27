//! The words of a row on Windows and Linux, whose menus show plain text only.

use super::{Detail, Entry, Submenu, System};

const TITLE_LENGTH: usize = 60;

/// The words of an entry on the systems that show plain text only.
pub fn entry_label(system: System, entry: &Entry) -> String {
    let title = shorten(&entry.title);
    let rest = match &entry.detail {
        Detail::Short { end, .. } => end.clone(),
        Detail::Full { reason, place } => Some(format!("{} · {place}", shorten(reason))),
    };
    let gap = if system == System::Windows {
        "\t"
    } else {
        " · "
    };
    let text = match rest {
        Some(rest) => format!("{title}{gap}{rest}"),
        None => title,
    };
    escape(system, &text)
}

/// The words of a row that opens more of them, on the same systems.
pub fn submenu_label(system: System, submenu: &Submenu) -> String {
    let title = escape(system, &submenu.title);
    match (submenu.count, system) {
        (None, _) => title,
        (Some(count), System::Windows) => format!("{title}\t{count}"),
        (Some(count), _) => format!("{title} ({count})"),
    }
}

fn shorten(text: &str) -> String {
    let mut chars = text.chars();
    let head: String = chars.by_ref().take(TITLE_LENGTH).collect();
    if chars.next().is_none() {
        return head;
    }
    let cut: String = head.chars().take(TITLE_LENGTH - 1).collect();
    format!("{}…", cut.trim_end())
}

/// For muda a single `&` marks a shortcut key, and for ksni a single `_` does.
/// GNOME's extension turns only the first `__` of a line back into `_`, so a
/// title with two underscores shows one too many there; that's a bug in the
/// extension, and what PRism writes is right by the specification.
pub fn escape(system: System, text: &str) -> String {
    match system {
        System::MacOs => text.to_string(),
        System::Linux => text.replace('_', "__"),
        System::Windows => text.replace('&', "&&"),
    }
}

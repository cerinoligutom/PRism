//! The words of a row on Windows and Linux, whose menus show plain text only.

use super::rows::shorten;
use super::{Detail, Entry, Submenu, System};

const TITLE_LENGTH: usize = 50;
const REASON_LENGTH: usize = 60;
const PLACE_LENGTH: usize = 40;

/// The words of an entry on the systems that show plain text only.
pub fn entry_label(system: System, entry: &Entry) -> String {
    let title = shorten(&entry.title, TITLE_LENGTH);
    let rest = match &entry.detail {
        Detail::Short { end, .. } => end.clone(),
        Detail::Full { reason, place } => Some(format!(
            "{} · {}",
            shorten(reason, REASON_LENGTH),
            shorten_place(place)
        )),
    };
    let body = match (entry.dot, rest) {
        (true, Some(rest)) => format!("new · {rest}"),
        (true, None) => "new".to_string(),
        (false, Some(rest)) => rest,
        (false, None) => String::new(),
    };
    let text = if body.is_empty() {
        title
    } else {
        let gap = if system == System::Windows {
            "\t"
        } else {
            " · "
        };
        format!("{title}{gap}{body}")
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

fn shorten_place(place: &str) -> String {
    match place.rsplit_once(" #") {
        Some((prefix, number)) => format!("{} #{number}", shorten(prefix, PLACE_LENGTH)),
        None => shorten(place, PLACE_LENGTH),
    }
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

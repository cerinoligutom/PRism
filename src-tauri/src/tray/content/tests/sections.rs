use std::collections::BTreeMap;

use prism_core::model::{AskKind, Section};

use super::super::*;
use super::support::field_block;

#[test]
fn every_ask_kind_uses_the_picture_the_window_shows() {
    let source = include_str!("../../../../../src/lib/askIcons.ts");
    let block = field_block(source, "export const ASK_ICONS");
    let mut expected = BTreeMap::new();
    for line in block.lines() {
        let trimmed = line.trim();
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        let value = value.trim().trim_end_matches(',').trim_matches('"');
        if !value.is_empty() {
            expected.insert(key.trim().to_string(), value.to_string());
        }
    }
    let kinds = [
        AskKind::Mention,
        AskKind::Reply,
        AskKind::Thread,
        AskKind::Comment,
        AskKind::FollowUp,
        AskKind::ReviewRequested,
        AskKind::ReviewAgain,
        AskKind::UnsubmittedReview,
        AskKind::TeamReview,
        AskKind::ChangesRequested,
        AskKind::ChecksFailed,
        AskKind::Conflicts,
        AskKind::Behind,
        AskKind::Blocked,
        AskKind::Ready,
    ];
    assert_eq!(expected.len(), kinds.len());
    for kind in kinds {
        let key = ask_key(kind);
        assert_eq!(
            expected.get(key).map(String::as_str),
            Some(ask_icon(kind).name()),
            "{key}"
        );
    }
}

#[test]
fn every_section_name_and_picture_matches_the_window() {
    let names_source = include_str!("../../../../../src/lib/sections.ts");
    let names = section_names(names_source);
    let icons_source = include_str!("../../../../../src/components/ui/SectionIcon.vue");
    let icons = section_icons(icons_source);

    let all = [
        (Section::NeedsReply, "needs_reply"),
        (Section::NeedsReview, "needs_review"),
        (Section::NeedsAction, "needs_action"),
        (Section::ReadyToMerge, "ready_to_merge"),
        (Section::TeamReview, "team_review"),
        (Section::Waiting, "waiting"),
        (Section::Drafts, "drafts"),
        (Section::Merging, "merging"),
    ];
    assert_eq!(names.len(), all.len());
    for (section, key) in all {
        assert_eq!(section_name(section), names[key], "{key}");
    }

    let need_you = [
        (Section::NeedsReply, "needs_reply"),
        (Section::NeedsReview, "needs_review"),
        (Section::NeedsAction, "needs_action"),
        (Section::ReadyToMerge, "ready_to_merge"),
        (Section::TeamReview, "team_review"),
    ];
    for (section, key) in need_you {
        let expected = icons.get(key).map(String::as_str).expect("an icon");
        assert_eq!(
            section_icon(section).map(Icon::name),
            Some(expected),
            "{key}"
        );
    }
}

fn section_names(source: &str) -> BTreeMap<String, String> {
    let block = field_block(source, "export const SECTION_INFO");
    let mut names = BTreeMap::new();
    let mut current = None;
    for line in block.lines() {
        let trimmed = line.trim();
        if let Some(key) = trimmed.strip_suffix(": {") {
            current = Some(key.to_string());
        } else if let Some(rest) = trimmed.strip_prefix("name: \"")
            && let Some((name, _)) = rest.split_once('"')
            && let Some(key) = current.take()
        {
            names.insert(key, name.to_string());
        }
    }
    names
}

fn section_icons(source: &str) -> BTreeMap<String, String> {
    let block = field_block(source, "const ICONS");
    let mut icons = BTreeMap::new();
    for line in block.lines() {
        let trimmed = line.trim();
        let Some((key, rest)) = trimmed.split_once(':') else {
            continue;
        };
        let Some((component, _)) = rest.trim().split_once(',') else {
            continue;
        };
        let component = component.trim();
        if component.chars().all(|c| c.is_ascii_alphanumeric()) {
            icons.insert(key.trim().to_string(), kebab(component));
        }
    }
    icons
}

fn kebab(name: &str) -> String {
    let mut out = String::new();
    for (index, ch) in name.chars().enumerate() {
        if ch.is_uppercase() && index > 0 {
            out.push('-');
        }
        out.extend(ch.to_lowercase());
    }
    out
}

fn ask_key(kind: AskKind) -> &'static str {
    match kind {
        AskKind::Mention => "mention",
        AskKind::Reply => "reply",
        AskKind::Thread => "thread",
        AskKind::Comment => "comment",
        AskKind::FollowUp => "follow_up",
        AskKind::ReviewRequested => "review_requested",
        AskKind::ReviewAgain => "review_again",
        AskKind::UnsubmittedReview => "unsubmitted_review",
        AskKind::TeamReview => "team_review",
        AskKind::ChangesRequested => "changes_requested",
        AskKind::ChecksFailed => "checks_failed",
        AskKind::Conflicts => "conflicts",
        AskKind::Behind => "behind",
        AskKind::Blocked => "blocked",
        AskKind::Ready => "ready",
    }
}

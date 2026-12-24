//! Mapping GitHub's actors and reviewers onto PRism's people types.

use crate::github::wire::{Actor, ReactionGroup, RequestedReviewer};
use crate::model::{Person, Reviewer, ReviewerKind};

pub(super) fn person(actor: &Actor) -> Person {
    Person {
        login: actor.login.clone().unwrap_or_default(),
        avatar_url: actor.avatar_url.clone(),
        is_bot: actor.typename.as_deref() == Some("Bot"),
    }
}

pub(super) fn optional_person(actor: Option<&Actor>) -> Option<Person> {
    actor.map(person)
}

pub(super) fn reviewer(requested: Option<RequestedReviewer>) -> Reviewer {
    let hidden = || Reviewer {
        kind: ReviewerKind::Hidden,
        name: String::new(),
        avatar_url: None,
    };
    match requested {
        None | Some(RequestedReviewer::Other) => hidden(),
        Some(RequestedReviewer::User { login, avatar_url })
        | Some(RequestedReviewer::Mannequin { login, avatar_url }) => Reviewer {
            kind: ReviewerKind::Person,
            name: login.unwrap_or_default(),
            avatar_url,
        },
        Some(RequestedReviewer::Bot { login, avatar_url }) => Reviewer {
            kind: ReviewerKind::Bot,
            name: login.unwrap_or_default(),
            avatar_url,
        },
        Some(RequestedReviewer::Team {
            name,
            combined_slug,
            avatar_url,
        }) => Reviewer {
            kind: ReviewerKind::Team,
            name: combined_slug.or(name).unwrap_or_default(),
            avatar_url,
        },
    }
}

pub(super) fn you_reacted(groups: Option<&[Option<ReactionGroup>]>) -> bool {
    groups
        .unwrap_or(&[])
        .iter()
        .flatten()
        .any(|group| group.viewer_has_reacted.unwrap_or(false))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn parse_reviewer(value: serde_json::Value) -> Option<RequestedReviewer> {
        serde_json::from_value(value).ok()
    }

    #[test]
    fn actor_maps_login_avatar_and_bot_flag() {
        let user: Actor =
            serde_json::from_value(json!({"__typename": "User", "login": "ada"})).unwrap();
        assert_eq!(
            person(&user),
            Person {
                login: "ada".into(),
                avatar_url: None,
                is_bot: false,
            }
        );

        let bot: Actor = serde_json::from_value(json!({
            "__typename": "Bot",
            "login": "dependabot[bot]",
            "avatarUrl": "https://example.test/bot.png",
        }))
        .unwrap();
        assert_eq!(
            person(&bot),
            Person {
                login: "dependabot[bot]".into(),
                avatar_url: Some("https://example.test/bot.png".into()),
                is_bot: true,
            }
        );
        assert_eq!(optional_person(None), None);
    }

    #[test]
    fn reviewer_maps_every_kind() {
        let cases = [
            (
                json!({"__typename": "User", "login": "ada", "avatarUrl": "https://example.test/a.png"}),
                Reviewer {
                    kind: ReviewerKind::Person,
                    name: "ada".into(),
                    avatar_url: Some("https://example.test/a.png".into()),
                },
            ),
            (
                json!({"__typename": "Mannequin", "login": "ghost"}),
                Reviewer {
                    kind: ReviewerKind::Person,
                    name: "ghost".into(),
                    avatar_url: None,
                },
            ),
            (
                json!({"__typename": "Bot", "login": "dependabot[bot]"}),
                Reviewer {
                    kind: ReviewerKind::Bot,
                    name: "dependabot[bot]".into(),
                    avatar_url: None,
                },
            ),
            (
                json!({"__typename": "Team", "name": "Platform", "combinedSlug": "acme/platform"}),
                Reviewer {
                    kind: ReviewerKind::Team,
                    name: "acme/platform".into(),
                    avatar_url: None,
                },
            ),
            (
                json!({"__typename": "FutureReviewer", "login": "new"}),
                Reviewer {
                    kind: ReviewerKind::Hidden,
                    name: String::new(),
                    avatar_url: None,
                },
            ),
        ];
        for (json, expected) in cases {
            assert_eq!(reviewer(parse_reviewer(json)), expected);
        }
        assert_eq!(
            reviewer(None),
            Reviewer {
                kind: ReviewerKind::Hidden,
                name: String::new(),
                avatar_url: None,
            }
        );
    }

    #[test]
    fn you_reacted_looks_through_every_group() {
        let no = vec![Some(ReactionGroup {
            viewer_has_reacted: Some(false),
        })];
        assert!(!you_reacted(Some(&no)));
        assert!(!you_reacted(None));

        let yes = vec![
            None,
            Some(ReactionGroup {
                viewer_has_reacted: Some(false),
            }),
            Some(ReactionGroup {
                viewer_has_reacted: Some(true),
            }),
        ];
        assert!(you_reacted(Some(&yes)));
    }
}

//! GraphQL query texts, kept in `.graphql` files so they can be reviewed alone.

use std::fmt::Write;

pub(super) const DISCOVER: &str = include_str!("queries/discover.graphql");
pub(super) const SEARCH_PAGE: &str = include_str!("queries/search_page.graphql");
const REPOSITORY_FRAGMENT: &str = include_str!("queries/repositories.graphql");
pub(super) const PULSE: &str = include_str!("queries/pulse.graphql");
pub(super) const CONTEXTS: &str = include_str!("queries/contexts.graphql");
pub(super) const DETAIL: &str = include_str!("queries/detail.graphql");
pub(super) const DETAIL_HISTORY: &str = include_str!("queries/detail_history.graphql");
pub(super) const THREADS: &str = include_str!("queries/threads.graphql");
pub(super) const PAST: &str = include_str!("queries/past.graphql");

pub(super) fn repositories(count: usize) -> String {
    let mut variables = String::new();
    let mut repositories = String::new();
    for index in 0..count {
        if index > 0 {
            variables.push_str(", ");
        }
        let _ = write!(
            variables,
            "$owner{index}: String!, $name{index}: String!, $after{index}: String"
        );
        let _ = write!(
            repositories,
            "\n  repo{index}: repository(owner: $owner{index}, name: $name{index}) {{\n    pullRequests(states: OPEN, first: 100, after: $after{index}, orderBy: {{field: UPDATED_AT, direction: DESC}}) {{ ...OpenPrs }}\n  }}"
        );
    }
    format!("query OpenPullRequests({variables}) {{{repositories}\n}}\n{REPOSITORY_FRAGMENT}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_query_contains_mutation() {
        for (name, query) in [
            ("discover", DISCOVER),
            ("search page", SEARCH_PAGE),
            ("pulse", PULSE),
            ("contexts", CONTEXTS),
            ("detail", DETAIL),
            ("detail history", DETAIL_HISTORY),
            ("threads", THREADS),
            ("past", PAST),
        ] {
            assert!(
                !query.to_ascii_lowercase().contains("mutation"),
                "{name} contains mutation"
            );
        }
        assert!(!repositories(3).to_ascii_lowercase().contains("mutation"));
    }

    #[test]
    fn generated_repository_query_has_one_alias_per_repository() {
        let one = repositories(1);
        assert!(one.contains("repo0:"));
        assert!(!one.contains("repo1:"));
        assert!(!one.contains("$owner1"));
        assert!(!one.contains("$name1"));
        assert!(!one.contains("$after1"));
        assert!(one.contains("owner: $owner0"));
        assert!(one.contains("name: $name0"));
        assert!(one.contains("after: $after0"));
        assert!(one.contains("fragment OpenPrs on PullRequestConnection"));
        let ten = repositories(10);
        for index in 0..10 {
            assert!(ten.contains(&format!("repo{index}:")));
        }
        assert!(!ten.contains("repo10:"));
    }

    #[test]
    fn discover_asks_for_the_viewer_with_the_searches() {
        assert!(DISCOVER.contains("viewer { login avatarUrl }"));
        assert_eq!(DISCOVER.matches(": search(").count(), 5);
        assert!(!DISCOVER.contains("issueCount"));
        assert!(!SEARCH_PAGE.contains("issueCount"));
    }

    #[test]
    fn check_queries_ask_for_the_workflow_run_number_and_event() {
        for query in [PULSE, CONTEXTS, DETAIL] {
            assert!(query.contains("workflowRun { runNumber event workflow { name } }"));
        }
    }

    #[test]
    fn detail_queries_page_comments_and_reviews_backwards() {
        assert!(DETAIL.contains("reviews(last: 100)"));
        assert!(DETAIL.contains("comments(last: 100)"));
        assert_eq!(
            DETAIL
                .matches("pageInfo { hasPreviousPage startCursor }")
                .count(),
            2
        );
        assert!(DETAIL_HISTORY.contains(
            "comments(last: 100, before: $commentsBefore) @include(if: $includeComments)"
        ));
        assert!(
            DETAIL_HISTORY.contains(
                "reviews(last: 100, before: $reviewsBefore) @include(if: $includeReviews)"
            )
        );
    }
}

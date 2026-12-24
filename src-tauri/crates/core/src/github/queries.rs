//! GraphQL query texts, kept in `.graphql` files so they can be reviewed alone.

pub(super) const DISCOVER: &str = include_str!("queries/discover.graphql");
pub(super) const SEARCH_PAGE: &str = include_str!("queries/search_page.graphql");
pub(super) const REPOSITORIES: &str = include_str!("queries/repositories.graphql");
pub(super) const PULSE: &str = include_str!("queries/pulse.graphql");
pub(super) const CONTEXTS: &str = include_str!("queries/contexts.graphql");
pub(super) const DETAIL: &str = include_str!("queries/detail.graphql");
pub(super) const THREADS: &str = include_str!("queries/threads.graphql");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_query_contains_mutation() {
        for (name, query) in [
            ("discover", DISCOVER),
            ("search page", SEARCH_PAGE),
            ("repositories", REPOSITORIES),
            ("pulse", PULSE),
            ("contexts", CONTEXTS),
            ("detail", DETAIL),
            ("threads", THREADS),
        ] {
            assert!(
                !query.to_ascii_lowercase().contains("mutation"),
                "{name} contains mutation"
            );
        }
    }

    #[test]
    fn repository_queries_keep_owner_and_name_out_of_the_query_text() {
        assert!(!REPOSITORIES.contains("acme"));
        assert!(REPOSITORIES.contains("owner: $owner0"));
        assert!(REPOSITORIES.contains("name: $name0"));
    }

    #[test]
    fn discover_asks_for_the_viewer_with_the_searches() {
        assert!(DISCOVER.contains("viewer { login avatarUrl }"));
        assert_eq!(DISCOVER.matches(": search(").count(), 5);
    }
}

//! GitHub's hourly allowance for GraphQL, read from response headers.

use std::sync::Mutex;

use http::HeaderMap;

use crate::model::{Budget, Timestamp};

#[derive(Debug, Default)]
pub struct RateBudget {
    reading: Mutex<Option<Budget>>,
}

impl RateBudget {
    pub fn new() -> Self {
        Self::default()
    }

    /// Update from response headers. Other resources' headers are left alone:
    /// PRism only shows the GraphQL allowance.
    pub fn update_from_headers(&self, headers: &HeaderMap, now: Timestamp) {
        if let Some(resource) = headers
            .get("x-ratelimit-resource")
            .and_then(|value| value.to_str().ok())
            && !resource.eq_ignore_ascii_case("graphql")
        {
            return;
        }
        let Some(remaining) = parse_i64(headers, "x-ratelimit-remaining") else {
            return;
        };
        let Some(resets_at) = parse_i64(headers, "x-ratelimit-reset") else {
            return;
        };
        let reading = Budget {
            limit: parse_i64(headers, "x-ratelimit-limit").unwrap_or(0),
            remaining,
            resets_at,
        };
        let mut kept = self
            .reading
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let take = match *kept {
            None => true,
            Some(current) => current.resets_at <= now || reading.remaining < current.remaining,
        };
        if take {
            *kept = Some(reading);
        }
    }

    /// None until GitHub has said how much is left.
    pub fn budget(&self) -> Option<Budget> {
        *self
            .reading
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

fn parse_i64(headers: &HeaderMap, name: &str) -> Option<i64> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<i64>().ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use http::{HeaderName, HeaderValue};

    const NOW: Timestamp = 1_000_000;

    fn headers(pairs: &[(&'static str, &str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.insert(
                HeaderName::from_static(name),
                HeaderValue::from_str(value).unwrap(),
            );
        }
        map
    }

    fn reading(limit: &str, remaining: &str, resets_at: &str) -> HeaderMap {
        headers(&[
            ("x-ratelimit-resource", "graphql"),
            ("x-ratelimit-limit", limit),
            ("x-ratelimit-remaining", remaining),
            ("x-ratelimit-reset", resets_at),
        ])
    }

    #[test]
    fn budget_is_none_before_any_headers() {
        assert_eq!(RateBudget::new().budget(), None);
    }

    #[test]
    fn graphql_headers_give_the_budget() {
        let budget = RateBudget::new();
        budget.update_from_headers(&reading("5000", "4321", "9999999999"), NOW);
        assert_eq!(
            budget.budget(),
            Some(Budget {
                limit: 5000,
                remaining: 4321,
                resets_at: 9999999999,
            })
        );
    }

    #[test]
    fn headers_without_a_resource_header_are_used() {
        let budget = RateBudget::new();
        budget.update_from_headers(
            &headers(&[
                ("x-ratelimit-limit", "5000"),
                ("x-ratelimit-remaining", "4999"),
                ("x-ratelimit-reset", "9999999999"),
            ]),
            NOW,
        );
        assert_eq!(budget.budget().unwrap().remaining, 4999);
    }

    #[test]
    fn a_missing_limit_is_zero() {
        let budget = RateBudget::new();
        budget.update_from_headers(
            &headers(&[
                ("x-ratelimit-remaining", "10"),
                ("x-ratelimit-reset", "9999999999"),
            ]),
            NOW,
        );
        assert_eq!(
            budget.budget(),
            Some(Budget {
                limit: 0,
                remaining: 10,
                resets_at: 9999999999,
            })
        );
    }

    #[test]
    fn headers_for_other_resources_are_ignored() {
        let budget = RateBudget::new();
        budget.update_from_headers(
            &headers(&[
                ("x-ratelimit-resource", "core"),
                ("x-ratelimit-limit", "5000"),
                ("x-ratelimit-remaining", "100"),
                ("x-ratelimit-reset", "9999999999"),
            ]),
            NOW,
        );
        assert_eq!(budget.budget(), None);
        budget.update_from_headers(
            &headers(&[
                ("x-ratelimit-resource", "search"),
                ("x-ratelimit-remaining", "5"),
                ("x-ratelimit-reset", "9999999999"),
            ]),
            NOW,
        );
        assert_eq!(budget.budget(), None);
    }

    #[test]
    fn the_two_graphql_counters_keep_the_lower_reading_until_it_resets() {
        let budget = RateBudget::new();
        budget.update_from_headers(&reading("5000", "4686", "1000"), 900);
        budget.update_from_headers(&reading("5000", "4953", "2000"), 900);
        assert_eq!(
            budget.budget(),
            Some(Budget {
                limit: 5000,
                remaining: 4686,
                resets_at: 1000,
            })
        );
        budget.update_from_headers(&reading("5000", "4684", "1000"), 900);
        assert_eq!(budget.budget().unwrap().remaining, 4684);
        budget.update_from_headers(&reading("5000", "5000", "2000"), 999);
        assert_eq!(budget.budget().unwrap().remaining, 4684);
    }

    #[test]
    fn after_the_kept_reading_resets_a_higher_reading_is_taken() {
        let budget = RateBudget::new();
        budget.update_from_headers(&reading("5000", "100", "1000"), 900);
        budget.update_from_headers(&reading("5000", "4953", "2000"), 1000);
        assert_eq!(
            budget.budget(),
            Some(Budget {
                limit: 5000,
                remaining: 4953,
                resets_at: 2000,
            })
        );
    }

    #[test]
    fn an_answer_without_remaining_or_reset_changes_nothing() {
        let budget = RateBudget::new();
        let original = Budget {
            limit: 5000,
            remaining: 100,
            resets_at: 9999999999,
        };
        budget.update_from_headers(&reading("5000", "100", "9999999999"), NOW);
        budget.update_from_headers(
            &headers(&[
                ("x-ratelimit-limit", "4000"),
                ("x-ratelimit-remaining", "90"),
            ]),
            NOW,
        );
        assert_eq!(budget.budget(), Some(original));
        budget.update_from_headers(
            &headers(&[
                ("x-ratelimit-limit", "4000"),
                ("x-ratelimit-reset", "2000000000"),
            ]),
            NOW,
        );
        assert_eq!(budget.budget(), Some(original));
    }
}

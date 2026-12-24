//! The rate-limit guard: PRism stops while an account still has some of its
//! budget left, because other tools use it too (ADR 0004).

use crate::github::{GitHubClient, RateResource};
use crate::sync::scheduler::RATE_BUDGET_GUARD_PCT;

use super::CycleError;

/// Fail unless there's enough left of the budget the next request counts
/// against. A budget nothing is known about yet passes.
pub(super) fn check(client: &GitHubClient, resource: RateResource) -> Result<(), CycleError> {
    let budget = client.rate().snapshot().for_bucket(resource);
    if remaining_pct(budget.remaining, budget.limit).is_some_and(|pct| pct < RATE_BUDGET_GUARD_PCT)
    {
        return Err(CycleError::RateLimited {
            retry_after: budget.time_until_reset(),
            resource,
        });
    }
    Ok(())
}

/// The percentage of a budget that's left, clamped to 0-100. `None` when no
/// response has reported it yet.
pub(super) fn remaining_pct(remaining: i64, limit: i64) -> Option<u8> {
    if limit <= 0 || remaining < 0 {
        return None;
    }
    let pct = (remaining * 100) / limit;
    Some(pct.clamp(0, 100) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remaining_pct_handles_unobserved_budget() {
        assert_eq!(remaining_pct(-1, -1), None);
        assert_eq!(remaining_pct(0, 0), None);
    }

    #[test]
    fn remaining_pct_computes_correct_percentage() {
        assert_eq!(remaining_pct(5000, 5000), Some(100));
        assert_eq!(remaining_pct(999, 5000), Some(19));
        assert_eq!(remaining_pct(1000, 5000), Some(20));
        assert_eq!(remaining_pct(0, 5000), Some(0));
    }
}

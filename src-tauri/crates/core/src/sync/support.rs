//! Small async helpers shared by the sync tasks and rounds.

use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use futures_util::FutureExt;
use tokio_util::sync::CancellationToken;

use crate::board::Board;
use crate::github::GitHubError;
use crate::model::AccountId;
use crate::store::StoreError;
use crate::sync::Answer;

pub(crate) async fn on_store<T, F>(f: F) -> Result<T, StoreError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, StoreError> + Send + 'static,
{
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|err| StoreError::Corrupt(format!("background task failed: {err}")))?
}

pub(crate) async fn publish(board: Arc<Board>) -> Result<(), StoreError> {
    on_store(move || board.publish()).await
}

pub(crate) async fn on_github<T>(
    cancel: &CancellationToken,
    answer: Answer<'_, T>,
) -> Option<Result<T, GitHubError>> {
    tokio::select! {
        biased;
        _ = cancel.cancelled() => None,
        result = answer => Some(result),
    }
}

/// Runs a future, turning a panic into `None`. The panic's message is dropped
/// because it can quote the pull request that caused it.
pub(crate) async fn without_panicking<T>(
    account_id: AccountId,
    future: impl Future<Output = T>,
) -> Option<T> {
    match AssertUnwindSafe(future).catch_unwind().await {
        Ok(value) => Some(value),
        Err(_) => {
            tracing::error!(account_id, "sync work panicked");
            None
        }
    }
}

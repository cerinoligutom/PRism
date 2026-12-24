//! Small async helpers shared by the sync tasks and rounds.

use std::sync::Arc;

use tokio_util::sync::CancellationToken;

use crate::board::Board;
use crate::github::GitHubError;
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

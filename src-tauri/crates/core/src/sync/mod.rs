//! Decides what to fetch and when, for each account.

use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard};

use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::board::Board;
use crate::clock::Clock;
use crate::github::{Check, Discovery, GitHubClient, GitHubError};
use crate::model::{
    Account, AccountId, Budget, Fetched, PullRequestKey, SyncPhase, SyncProblem, SyncStatus,
    Timestamp,
};
use crate::outlet::Outlet;
use crate::store::{Store, StoreError};
use crate::sync::support::on_store;

mod error;
mod pace;
mod plan;
mod refresh;
mod round;
mod support;
mod task;

#[cfg(test)]
mod tests;

/// What the sync needs from GitHub. `GitHubClient` implements it, and tests
/// have a fake.
pub trait GitHub: Send + std::marker::Sync {
    fn discover(&self, tracked: Vec<(String, String)>) -> Answer<'_, Discovery>;
    fn check(&self, ids: Vec<String>) -> Answer<'_, Vec<Check>>;
    fn fetch(&self, ids: Vec<String>) -> Answer<'_, Vec<Fetched>>;
    fn teams(&self) -> Answer<'_, Vec<String>>;
    fn budget(&self) -> Option<Budget>;
}

pub type Answer<'a, T> = Pin<Box<dyn Future<Output = Result<T, GitHubError>> + Send + 'a>>;

/// Makes the client for an account.
pub type Connect =
    Arc<dyn Fn(&Account) -> Result<Arc<dyn GitHub>, GitHubError> + Send + std::marker::Sync>;

impl GitHub for GitHubClient {
    fn discover(&self, tracked: Vec<(String, String)>) -> Answer<'_, Discovery> {
        Box::pin(async move { GitHubClient::discover(self, &tracked).await })
    }

    fn check(&self, ids: Vec<String>) -> Answer<'_, Vec<Check>> {
        Box::pin(async move { GitHubClient::check(self, &ids).await })
    }

    fn fetch(&self, ids: Vec<String>) -> Answer<'_, Vec<Fetched>> {
        Box::pin(async move { GitHubClient::fetch(self, &ids).await })
    }

    fn teams(&self) -> Answer<'_, Vec<String>> {
        Box::pin(async move { GitHubClient::teams(self).await })
    }

    fn budget(&self) -> Option<Budget> {
        self.rate().budget()
    }
}

pub(crate) struct Shared {
    pub(crate) runtime: tokio::runtime::Handle,
    pub(crate) store: Arc<Store>,
    pub(crate) board: Arc<Board>,
    pub(crate) outlet: Arc<dyn Outlet>,
    pub(crate) connect: Connect,
    pub(crate) clock: Clock,
    statuses: Mutex<BTreeMap<AccountId, SyncStatus>>,
    refreshed: Mutex<HashMap<PullRequestKey, Timestamp>>,
}

impl Shared {
    pub(crate) fn update_status(
        &self,
        account_id: AccountId,
        change: impl FnOnce(&mut SyncStatus),
    ) {
        let mut statuses = lock(&self.statuses);
        let Some(status) = statuses.get_mut(&account_id) else {
            return;
        };
        let before = status.clone();
        change(status);
        if *status != before {
            let snapshot: Vec<SyncStatus> = statuses.values().cloned().collect();
            self.outlet.sync_changed(&snapshot);
        }
    }

    fn replace_statuses(&self, add: Vec<SyncStatus>, remove: &[AccountId]) {
        let mut statuses = lock(&self.statuses);
        let before = statuses.clone();
        for id in remove {
            statuses.remove(id);
        }
        for status in add {
            statuses.insert(status.account_id, status);
        }
        if *statuses != before {
            let snapshot: Vec<SyncStatus> = statuses.values().cloned().collect();
            self.outlet.sync_changed(&snapshot);
        }
    }

    fn remove_status(&self, account_id: AccountId) {
        let mut statuses = lock(&self.statuses);
        if statuses.remove(&account_id).is_some() {
            let snapshot: Vec<SyncStatus> = statuses.values().cloned().collect();
            self.outlet.sync_changed(&snapshot);
        }
    }
}

struct Task {
    commands: mpsc::UnboundedSender<Command>,
    cancel: CancellationToken,
    join: JoinHandle<()>,
}

struct NewTask {
    account_id: AccountId,
    commands: mpsc::UnboundedSender<Command>,
    receiver: mpsc::UnboundedReceiver<Command>,
    cancel: CancellationToken,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Command {
    SyncNow,
    SyncAccount,
    SettingsChanged,
    Focused,
}

/// Runs one task for each account.
pub struct Sync {
    shared: Arc<Shared>,
    lifecycle: tokio::sync::Mutex<()>,
    tasks: Mutex<BTreeMap<AccountId, Task>>,
}

impl Sync {
    pub fn new(
        runtime: tokio::runtime::Handle,
        store: Arc<Store>,
        board: Arc<Board>,
        outlet: Arc<dyn Outlet>,
        connect: Connect,
        clock: Clock,
    ) -> Arc<Sync> {
        Arc::new(Sync {
            shared: Arc::new(Shared {
                runtime,
                store,
                board,
                outlet,
                connect,
                clock,
                statuses: Mutex::new(BTreeMap::new()),
                refreshed: Mutex::new(HashMap::new()),
            }),
            lifecycle: tokio::sync::Mutex::new(()),
            tasks: Mutex::new(BTreeMap::new()),
        })
    }

    /// Starts a task for every account that has none, and stops those whose
    /// account is gone. Also at the start of the app.
    pub async fn accounts_changed(&self) -> Result<(), StoreError> {
        let _lifecycle = self.lifecycle.lock().await;
        let accounts = self.load_accounts().await?;
        let present: HashMap<AccountId, &Account> = accounts
            .iter()
            .map(|account| (account.id, account))
            .collect();
        let existing: Vec<AccountId> = lock(&self.tasks).keys().copied().collect();
        let new_ids: Vec<AccountId> = accounts
            .iter()
            .map(|account| account.id)
            .filter(|id| !existing.contains(id))
            .collect();
        let gone_ids: Vec<AccountId> = existing
            .into_iter()
            .filter(|id| !present.contains_key(id))
            .collect();
        let times = self.last_synced(&new_ids).await?;
        self.stop_tasks(&gone_ids).await;
        let new_tasks = self.install_statuses(new_ids, &times, &gone_ids);
        self.spawn_tasks(new_tasks);
        Ok(())
    }

    async fn load_accounts(&self) -> Result<Vec<Account>, StoreError> {
        let store = Arc::clone(&self.shared.store);
        on_store(move || store.accounts()).await
    }

    async fn last_synced(
        &self,
        ids: &[AccountId],
    ) -> Result<HashMap<AccountId, Option<Timestamp>>, StoreError> {
        let store = Arc::clone(&self.shared.store);
        let ids = ids.to_vec();
        on_store(move || {
            let mut times = HashMap::new();
            for id in ids {
                times.insert(id, store.sync_times(id)?.last_synced_at);
            }
            Ok(times)
        })
        .await
    }

    async fn stop_tasks(&self, ids: &[AccountId]) {
        let gone = {
            let mut tasks = lock(&self.tasks);
            ids.iter()
                .filter_map(|id| tasks.remove(id))
                .collect::<Vec<_>>()
        };
        for task in &gone {
            task.cancel.cancel();
        }
        for task in gone {
            let _ = task.join.await;
        }
    }

    fn install_statuses(
        &self,
        ids: Vec<AccountId>,
        times: &HashMap<AccountId, Option<Timestamp>>,
        gone: &[AccountId],
    ) -> Vec<NewTask> {
        let now = (self.shared.clock)();
        let mut statuses = Vec::new();
        let mut new_tasks = Vec::new();
        for id in ids {
            let (sender, receiver) = mpsc::unbounded_channel();
            let cancel = CancellationToken::new();
            statuses.push(SyncStatus {
                account_id: id,
                phase: SyncPhase::Waiting,
                last_synced_at: times.get(&id).copied().flatten(),
                next_sync_at: Some(now),
                progress: None,
                problem: None,
                unreadable: Vec::new(),
                budget: None,
            });
            new_tasks.push(NewTask {
                account_id: id,
                commands: sender,
                receiver,
                cancel,
            });
        }
        self.shared.replace_statuses(statuses, gone);
        new_tasks
    }

    fn spawn_tasks(&self, new_tasks: Vec<NewTask>) {
        if new_tasks.is_empty() {
            return;
        }
        let mut handles = Vec::new();
        for new_task in new_tasks {
            let join = self.shared.runtime.spawn(task::run(
                Arc::clone(&self.shared),
                new_task.account_id,
                new_task.receiver,
                new_task.cancel.clone(),
            ));
            handles.push((
                new_task.account_id,
                new_task.commands,
                new_task.cancel,
                join,
            ));
        }
        let mut tasks = lock(&self.tasks);
        for (id, sender, cancel, join) in handles {
            tasks.insert(
                id,
                Task {
                    commands: sender,
                    cancel,
                    join,
                },
            );
        }
    }

    /// Ends the task of an account and returns when nothing of it runs any
    /// more. Before the account is removed.
    pub async fn stop(&self, account_id: AccountId) {
        let _lifecycle = self.lifecycle.lock().await;
        let task = lock(&self.tasks).remove(&account_id);
        if let Some(task) = task {
            task.cancel.cancel();
            let _ = task.join.await;
        }
        self.shared.remove_status(account_id);
    }

    pub fn sync_now(&self) {
        let tasks = lock(&self.tasks);
        for task in tasks.values() {
            let _ = task.commands.send(Command::SyncNow);
        }
    }

    pub fn sync_account(&self, account_id: AccountId) {
        if let Some(task) = lock(&self.tasks).get(&account_id) {
            let _ = task.commands.send(Command::SyncAccount);
        }
    }

    pub fn settings_changed(&self) {
        let tasks = lock(&self.tasks);
        for task in tasks.values() {
            let _ = task.commands.send(Command::SettingsChanged);
        }
    }

    pub fn window_focused(&self) {
        let tasks = lock(&self.tasks);
        for task in tasks.values() {
            let _ = task.commands.send(Command::Focused);
        }
    }

    /// Fetches one pull request now, for the open pane.
    pub async fn refresh(&self, key: &PullRequestKey) -> Result<(), SyncProblem> {
        refresh::refresh(Arc::clone(&self.shared), key).await
    }

    pub fn statuses(&self) -> Vec<SyncStatus> {
        lock(&self.shared.statuses).values().cloned().collect()
    }
}

impl Drop for Sync {
    fn drop(&mut self) {
        for task in lock(&self.tasks).values() {
            task.cancel.cancel();
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

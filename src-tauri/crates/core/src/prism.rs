//! The whole core behind one type. The app crate and end-to-end tests speak to
//! this and nothing deeper.

use std::collections::HashMap;
use std::fmt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use url::Url;

use crate::auth::accounts::Accounts;
use crate::auth::keychain::KeychainBackend;
use crate::auth::oauth::OAuthClient;
use crate::board::Board;
use crate::clock::Clock;
use crate::derive;
use crate::github::auth::{AccountHandle, TokenSource};
use crate::github::{GitHubClient, GitHubError};
use crate::lock;
use crate::model::{
    Account, AccountError, AccountId, ActivityItem, CommandError, HistoryStatus, Inbox,
    PullRequestDetail, PullRequestKey, Repository, Row, Settings, SignInPrompt, SignInTarget,
    SyncStatus, Timestamp, WorkSpan, WorkStats,
};
use crate::names::{valid_owner, valid_repository_name};
use crate::outlet::Outlet;
use crate::store::{Store, StoreError};
use crate::sync::{Connect, GitHub, Sync};

/// GitHub's own addresses, or those of a test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubAddresses {
    pub rest: Url,
    pub graphql: Url,
}

impl GitHubAddresses {
    pub fn github() -> Self {
        Self {
            rest: Url::parse("https://api.github.com/").expect("the address is a constant"),
            graphql: Url::parse("https://api.github.com/graphql")
                .expect("the address is a constant"),
        }
    }

    pub fn new(rest: Url, graphql: Url) -> Self {
        Self { rest, graphql }
    }
}

impl Default for GitHubAddresses {
    fn default() -> Self {
        Self::github()
    }
}

/// What [`Prism::open`] needs to build the core.
pub struct Parts {
    /// Where the database is.
    pub directory: PathBuf,
    pub keychain: Arc<dyn KeychainBackend>,
    pub oauth: OAuthClient,
    pub outlet: Arc<dyn Outlet>,
    pub clock: Clock,
    pub runtime: tokio::runtime::Handle,
    /// GitHub's own addresses, or those of a test.
    pub github: GitHubAddresses,
}

struct Clients {
    tokens: Arc<dyn TokenSource>,
    addresses: GitHubAddresses,
    by_account: Mutex<HashMap<AccountId, Arc<GitHubClient>>>,
}

impl Clients {
    fn new(tokens: Arc<dyn TokenSource>, addresses: GitHubAddresses) -> Arc<Self> {
        Arc::new(Self {
            tokens,
            addresses,
            by_account: Mutex::new(HashMap::new()),
        })
    }

    fn for_account(&self, account: &Account) -> Result<Arc<GitHubClient>, GitHubError> {
        let mut clients = lock(&self.by_account);
        if let Some(client) = clients.get(&account.id) {
            return Ok(Arc::clone(client));
        }
        let client = GitHubClient::builder()
            .account(AccountHandle::new(account.id, account.login.clone()))
            .token_source(Arc::clone(&self.tokens))
            .base_rest_url(self.addresses.rest.clone())
            .base_graphql_url(self.addresses.graphql.clone())
            .build()?;
        let client = Arc::new(client);
        clients.insert(account.id, Arc::clone(&client));
        Ok(client)
    }

    fn forget(&self, account_id: AccountId) {
        lock(&self.by_account).remove(&account_id);
    }
}

/// Store, board, sync, accounts and GitHub clients together.
pub struct Prism {
    store: Arc<Store>,
    board: Arc<Board>,
    sync: Arc<Sync>,
    accounts: Arc<Accounts>,
    clients: Arc<Clients>,
}

impl Prism {
    /// Opens the database and publishes what's stored. Blocks.
    pub fn open(parts: Parts) -> Result<Arc<Prism>, StoreError> {
        let store = Arc::new(Store::open(&parts.directory)?);
        let board = Arc::new(Board::new(
            Arc::clone(&store),
            Arc::clone(&parts.outlet),
            Arc::clone(&parts.clock),
        ));
        board.publish()?;
        let accounts = Arc::new(Accounts::new(
            Arc::clone(&store),
            parts.keychain,
            parts.oauth,
            Arc::clone(&parts.clock),
        ));
        let clients = Clients::new(accounts.tokens(), parts.github);
        let connect: Connect = {
            let clients = Arc::clone(&clients);
            Arc::new(move |account: &Account| {
                let client = clients.for_account(account)?;
                let client: Arc<dyn GitHub> = client;
                Ok(client)
            })
        };
        let sync = Sync::new(
            parts.runtime,
            Arc::clone(&store),
            Arc::clone(&board),
            Arc::clone(&parts.outlet),
            connect,
            parts.clock,
        );
        Ok(Arc::new(Prism {
            store,
            board,
            sync,
            accounts,
            clients,
        }))
    }

    /// Starts to sync every account.
    pub async fn start(&self) {
        if let Err(err) = self.sync.accounts_changed().await {
            tracing::warn!(error = %err, "couldn't start syncing the accounts");
        }
    }

    pub fn window_focused(&self) {
        self.sync.window_focused();
    }

    pub async fn get_inbox(&self) -> Inbox {
        self.board.inbox().as_ref().clone()
    }

    pub async fn get_pull_request(
        &self,
        key: PullRequestKey,
    ) -> Result<PullRequestDetail, CommandError> {
        let board = Arc::clone(&self.board);
        let detail = blocking("couldn't read a pull request", move || board.detail(&key)).await?;
        detail.ok_or(CommandError::NotFound)
    }

    pub async fn refresh_pull_request(&self, key: PullRequestKey) -> Result<(), CommandError> {
        match self.sync.refresh(&key).await {
            Ok(()) => Ok(()),
            Err(problem) => {
                tracing::warn!(?problem, "couldn't refresh a pull request");
                Err(CommandError::Internal)
            }
        }
    }

    pub async fn find_pull_request(
        &self,
        owner: String,
        repo: String,
        number: i64,
    ) -> Result<Option<PullRequestKey>, CommandError> {
        let store = Arc::clone(&self.store);
        blocking("couldn't look up a pull request", move || {
            store.find_pull_request(&owner, &repo, number)
        })
        .await
    }

    pub async fn mark_seen(
        &self,
        key: PullRequestKey,
        asks: Vec<String>,
    ) -> Result<(), CommandError> {
        let board = Arc::clone(&self.board);
        blocking("couldn't mark an ask as seen", move || {
            board.mark_seen(&key, &asks)
        })
        .await
    }

    pub async fn mark_all_seen(&self, account_id: Option<AccountId>) -> Result<(), CommandError> {
        let board = Arc::clone(&self.board);
        blocking("couldn't mark everything as seen", move || {
            board.mark_all_seen(account_id)
        })
        .await
    }

    pub async fn mark_done(
        &self,
        key: PullRequestKey,
        asks: Vec<String>,
    ) -> Result<(), CommandError> {
        let board = Arc::clone(&self.board);
        blocking("couldn't mark an ask as done", move || {
            board.mark_done(&key, &asks)
        })
        .await
    }

    pub async fn undo_done(
        &self,
        key: PullRequestKey,
        asks: Vec<String>,
    ) -> Result<(), CommandError> {
        let board = Arc::clone(&self.board);
        blocking("couldn't undo marking an ask as done", move || {
            board.undo_done(&key, &asks)
        })
        .await
    }

    pub async fn archive(&self, keys: Vec<PullRequestKey>) -> Result<(), CommandError> {
        let board = Arc::clone(&self.board);
        blocking("couldn't archive pull requests", move || {
            board.set_archived(&keys, true)
        })
        .await
    }

    pub async fn unarchive(&self, keys: Vec<PullRequestKey>) -> Result<(), CommandError> {
        let board = Arc::clone(&self.board);
        blocking("couldn't unarchive pull requests", move || {
            board.set_archived(&keys, false)
        })
        .await
    }

    pub async fn get_archive(&self) -> Result<Vec<Row>, CommandError> {
        let board = Arc::clone(&self.board);
        blocking("couldn't read the archive", move || board.archive()).await
    }

    pub async fn get_activity(&self) -> Result<Vec<ActivityItem>, CommandError> {
        let board = Arc::clone(&self.board);
        blocking("couldn't read the activity", move || board.activity()).await
    }

    pub async fn get_settings(&self) -> Result<Settings, CommandError> {
        let store = Arc::clone(&self.store);
        blocking("couldn't read the settings", move || store.settings()).await
    }

    pub async fn save_settings(&self, settings: Settings) -> Result<Settings, CommandError> {
        let store = Arc::clone(&self.store);
        let board = Arc::clone(&self.board);
        let (sync_changed, saved) = blocking("couldn't save the settings", move || {
            let before = store.settings()?.sync_seconds;
            let saved = board.save_settings(settings)?;
            Ok((before != saved.sync_seconds, saved))
        })
        .await?;
        if sync_changed {
            self.sync.settings_changed();
        }
        Ok(saved)
    }

    /// Whether to tell the person now that closing the window doesn't end PRism.
    /// Says yes once, and never while notifications are off.
    pub async fn tell_it_keeps_running(&self) -> bool {
        let board = Arc::clone(&self.board);
        blocking("couldn't record that PRism keeps running", move || {
            board.tell_it_keeps_running()
        })
        .await
        .unwrap_or(false)
    }

    pub async fn list_accounts(&self) -> Result<Vec<Account>, AccountError> {
        let accounts = Arc::clone(&self.accounts);
        blocking_account("couldn't list the accounts", move || accounts.list()).await
    }

    pub async fn sign_in(
        &self,
        target: SignInTarget,
        on_prompt: impl FnOnce(SignInPrompt) + Send,
    ) -> Result<Account, AccountError> {
        let existing = matches!(&target, SignInTarget::Existing { .. });
        let account = self.accounts.sign_in(target, on_prompt).await?;
        if let Err(err) = self.sync.accounts_changed().await {
            tracing::warn!(error = %err, "couldn't start syncing the signed-in account");
            return Err(AccountError::Internal);
        }
        if existing {
            self.sync.sync_account(account.id);
        }
        Ok(account)
    }

    pub async fn cancel_sign_in(&self) {
        self.accounts.cancel_sign_in();
    }

    pub async fn rename_account(
        &self,
        account_id: AccountId,
        label: String,
    ) -> Result<Account, AccountError> {
        let accounts = Arc::clone(&self.accounts);
        blocking_account("couldn't rename an account", move || {
            accounts.rename(account_id, &label)
        })
        .await
    }

    pub async fn remove_account(&self, account_id: AccountId) -> Result<(), AccountError> {
        self.sync.stop(account_id).await;
        let accounts = Arc::clone(&self.accounts);
        match blocking_account("couldn't remove an account", move || {
            accounts.remove(account_id)
        })
        .await
        {
            Ok(()) => {
                self.clients.forget(account_id);
                let board = Arc::clone(&self.board);
                blocking("couldn't publish the inbox", move || board.publish())
                    .await
                    .map_err(|_| AccountError::Internal)
            }
            Err(err) => {
                if let Err(restart) = self.sync.accounts_changed().await {
                    tracing::warn!(
                        error = %restart,
                        "couldn't resume syncing after a failed account removal"
                    );
                }
                Err(err)
            }
        }
    }

    pub async fn github_access_url(&self) -> String {
        self.accounts.access_url()
    }

    pub async fn list_repositories(
        &self,
        account_id: AccountId,
    ) -> Result<Vec<Repository>, CommandError> {
        let store = Arc::clone(&self.store);
        let found = blocking("couldn't list repositories", move || {
            if store.account(account_id)?.is_none() {
                return Ok(None);
            }
            store.repositories(account_id).map(Some)
        })
        .await?;
        found.ok_or(CommandError::NotFound)
    }

    pub async fn refresh_repositories(
        &self,
        account_id: AccountId,
    ) -> Result<Vec<Repository>, CommandError> {
        let store = Arc::clone(&self.store);
        let account = blocking(
            "couldn't load an account to refresh its repositories",
            move || store.account(account_id),
        )
        .await?
        .ok_or(CommandError::NotFound)?;
        let client = self.clients.for_account(&account).map_err(|err| {
            tracing::warn!(error = %err, "couldn't create a GitHub client");
            CommandError::Internal
        })?;
        let repositories = client.repositories().await.map_err(|err| {
            tracing::warn!(error = %err, "couldn't fetch repositories from GitHub");
            CommandError::Internal
        })?;
        let store = Arc::clone(&self.store);
        blocking("couldn't store repositories", move || {
            store.save_repositories(account_id, &repositories)?;
            store.repositories(account_id)
        })
        .await
    }

    pub async fn track_repository(
        &self,
        account_id: AccountId,
        owner: String,
        name: String,
        tracked: bool,
    ) -> Result<(), CommandError> {
        if !valid_owner(&owner) || !valid_repository_name(&name) {
            tracing::warn!("refusing to track a repository with an invalid owner or name");
            return Err(CommandError::NotFound);
        }
        let store = Arc::clone(&self.store);
        let exists = blocking("couldn't track a repository", move || {
            if store.account(account_id)?.is_none() {
                return Ok(None);
            }
            store.track_repository(account_id, &owner, &name, tracked)?;
            Ok(Some(()))
        })
        .await?;
        if exists.is_none() {
            return Err(CommandError::NotFound);
        }
        if tracked {
            self.sync.sync_account(account_id);
        } else {
            let board = Arc::clone(&self.board);
            blocking("couldn't publish the inbox", move || board.publish()).await?;
        }
        Ok(())
    }

    pub async fn get_sync_status(&self) -> Vec<SyncStatus> {
        self.sync.statuses()
    }

    pub async fn sync_now(&self) {
        self.sync.sync_now();
    }

    /// Your own work in that time, from what is stored.
    pub async fn get_work_stats(
        &self,
        account_id: Option<AccountId>,
        span: WorkSpan,
    ) -> Result<WorkStats, CommandError> {
        if !derive::is_valid_span(&span) {
            tracing::warn!("refusing to work out stats for a span without valid edges");
            return Err(CommandError::Internal);
        }
        let store = Arc::clone(&self.store);
        blocking("couldn't read the past for work stats", move || {
            let past = store.history(account_id, span.previous_from)?;
            Ok(derive::work(&past, &span))
        })
        .await
    }

    /// Loads what's missing of your past pull requests since then, for every
    /// account.
    pub async fn load_history(&self, since: Timestamp) {
        self.sync.load_history(since);
    }

    pub async fn get_history_status(&self) -> Vec<HistoryStatus> {
        self.sync.history_statuses()
    }
}

async fn blocking<T, F>(context: &'static str, work: F) -> Result<T, CommandError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, StoreError> + Send + 'static,
{
    match tokio::task::spawn_blocking(work).await {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(err)) => Err(command_failure(context, &err)),
        Err(err) => Err(command_failure(context, &err)),
    }
}

async fn blocking_account<T, F>(context: &'static str, work: F) -> Result<T, AccountError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, AccountError> + Send + 'static,
{
    match tokio::task::spawn_blocking(work).await {
        Ok(result) => result,
        Err(err) => {
            tracing::warn!(error = %err, "{context}");
            Err(AccountError::Internal)
        }
    }
}

fn command_failure(context: &'static str, err: &dyn fmt::Display) -> CommandError {
    tracing::warn!(error = %err, "{context}");
    CommandError::Internal
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::github::StaticTokenSource;

    #[test]
    fn github_addresses_default_to_github() {
        let addresses = GitHubAddresses::github();
        assert_eq!(addresses.rest.as_str(), "https://api.github.com/");
        assert_eq!(addresses.graphql.as_str(), "https://api.github.com/graphql");
    }

    #[test]
    fn clients_are_cached_per_account_until_the_account_is_forgotten() {
        let clients = Clients::new(
            Arc::new(StaticTokenSource::new("gho_test")),
            GitHubAddresses::github(),
        );
        let account = Account {
            id: 1,
            login: "ada".into(),
            label: "Work".into(),
            avatar_url: None,
            scopes: vec!["repo".into()],
        };
        let first = clients.for_account(&account).unwrap();
        let second = clients.for_account(&account).unwrap();
        assert!(Arc::ptr_eq(&first, &second));

        clients.forget(account.id);

        let third = clients.for_account(&account).unwrap();
        assert!(!Arc::ptr_eq(&first, &third));
    }
}

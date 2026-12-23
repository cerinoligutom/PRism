//! "Sign in with GitHub", from asking for a code to saving the account.

use serde::{Deserialize, Serialize};

use crate::auth::commands::{internal, AuthCommandError, AuthState};
use crate::auth::oauth::Grant;
use crate::auth::store::{Account, AccountId, AccountStore};

/// The only host PRism's OAuth app is registered on.
const GITHUB_HOST: &str = "github.com";

/// What a sign-in is for.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SignInTarget {
    /// Connect an account. A blank label falls back to the GitHub login.
    New { label: String },
    /// Sign in again to an account that's already connected.
    Existing { account_id: AccountId },
}

/// What the person needs to approve the request on GitHub.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SignInPrompt {
    pub user_code: String,
    pub verification_uri: String,
}

pub async fn run(
    state: &AuthState,
    target: SignInTarget,
    on_prompt: impl FnOnce(SignInPrompt),
) -> Result<Account, AuthCommandError> {
    match target {
        SignInTarget::New { label } => {
            let (login, grant) = approve(state, on_prompt).await?;
            add_account(state, &label, login, grant)
        }
        SignInTarget::Existing { account_id } => {
            // Checked up front so nobody approves a request that can't work.
            find_renewable_account(state, account_id)?;
            let (login, grant) = approve(state, on_prompt).await?;
            sign_in_again(state, account_id, login, grant)
        }
    }
}

/// Get a request approved on GitHub, and find out who approved it.
async fn approve(
    state: &AuthState,
    on_prompt: impl FnOnce(SignInPrompt),
) -> Result<(String, Grant), AuthCommandError> {
    let cancellation = state.start_sign_in();
    let approval = async {
        let code = state.oauth.request_device_code().await?;
        on_prompt(SignInPrompt {
            user_code: code.user_code.clone(),
            verification_uri: code.verification_uri.clone(),
        });
        let grant = state.oauth.wait_for_approval(&code).await?;

        let missing = grant.missing_scopes();
        if !missing.is_empty() {
            return Err(AuthCommandError::MissingScopes { missing });
        }
        let login = state
            .oauth
            .fetch_login(&grant.credential.access_token)
            .await?;
        Ok((login, grant))
    };
    tokio::select! {
        biased;
        () = cancellation.cancelled() => Err(AuthCommandError::Cancelled),
        result = approval => result,
    }
}

/// Commits both the keychain entry and the metadata, or neither.
fn add_account(
    state: &AuthState,
    label: &str,
    login: String,
    grant: Grant,
) -> Result<Account, AuthCommandError> {
    // Checked before writing so the keychain stays untouched and the error can
    // name the account, which the table's own constraint can't do.
    if let Some(existing) = find_duplicate(state.store.as_ref(), GITHUB_HOST, &login)? {
        return Err(AuthCommandError::DuplicateAccount {
            existing_label: existing.label,
            login,
        });
    }

    let id = state
        .store
        .next_id()
        .map_err(|e| internal(&format!("allocate account id: {e}")))?;
    let label = match label.trim() {
        "" => login.clone(),
        label => label.to_string(),
    };
    let account = Account {
        id,
        label,
        host: GITHUB_HOST.into(),
        login,
        scopes: grant.scopes,
        expires_at: None,
        // Avatar resolves at read time via `list_accounts`. A freshly added
        // account has no `users` row until the first sync cycle populates it.
        avatar_url: None,
    };

    let handle = account.handle();
    state.token_source.store(&handle, &grant.credential)?;
    if let Err(e) = state.store.upsert(account.clone()) {
        // Roll the keychain write back so the account doesn't half-exist.
        let _ = state.token_source.remove(&handle);
        return Err(internal(&format!("persist account metadata: {e}")));
    }

    state.notify_added(&account);
    Ok(account)
}

/// Swap an account's credential, keeping its identity and everything PRism
/// has recorded against it.
fn sign_in_again(
    state: &AuthState,
    account_id: AccountId,
    login: String,
    grant: Grant,
) -> Result<Account, AuthCommandError> {
    // Read after the wait: the account may have been removed in the meantime,
    // and saving a copy from before it would bring the account back.
    let account = find_renewable_account(state, account_id)?;
    if login != account.login {
        return Err(AuthCommandError::LoginMismatch {
            expected_login: account.login,
            actual_login: login,
        });
    }

    state
        .token_source
        .store(&account.handle(), &grant.credential)?;
    let account = Account {
        scopes: grant.scopes,
        expires_at: None,
        ..account
    };
    if let Err(e) = state.store.upsert(account.clone()) {
        // The new credential is stored and works, so stale metadata isn't a
        // reason to report the sign-in as failed.
        tracing::warn!(account_id, err = %e, "sign-in: refresh metadata failed");
    }

    state.notify_token_updated(account_id);
    Ok(account)
}

fn find_renewable_account(
    state: &AuthState,
    account_id: AccountId,
) -> Result<Account, AuthCommandError> {
    let account = state.find_account(account_id)?;
    if account.host != GITHUB_HOST {
        return Err(AuthCommandError::UnsupportedHost { host: account.host });
    }
    Ok(account)
}

fn find_duplicate(
    store: &dyn AccountStore,
    host: &str,
    login: &str,
) -> Result<Option<Account>, AuthCommandError> {
    let accounts = store
        .list()
        .map_err(|e| internal(&format!("list accounts: {e}")))?;
    Ok(accounts
        .into_iter()
        .find(|a| a.host == host && a.login == login))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::commands::AccountChangeListener;
    use crate::auth::keychain::{KeychainBackend, MockFailure, MockKeychain};
    use crate::auth::oauth::OAuthClient;
    use crate::auth::store::{SqlAccountStore, StoreError};
    use crate::db::migrate;
    use rusqlite::Connection;
    use secrecy::ExposeSecret;
    use serde_json::json;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[derive(Default)]
    struct RecordingListener {
        events: Mutex<Vec<String>>,
    }

    impl AccountChangeListener for RecordingListener {
        fn on_added(&self, account: &Account) {
            self.push(format!("added {}", account.id));
        }
        fn on_removed(&self, account_id: AccountId) {
            self.push(format!("removed {account_id}"));
        }
        fn on_token_updated(&self, account_id: AccountId) {
            self.push(format!("updated {account_id}"));
        }
    }

    impl RecordingListener {
        fn push(&self, event: String) {
            self.events.lock().unwrap().push(event);
        }
    }

    /// Store whose writes fail, for exercising what happens around them.
    struct ReadOnlyStore(Arc<SqlAccountStore>);

    impl AccountStore for ReadOnlyStore {
        fn list(&self) -> Result<Vec<Account>, StoreError> {
            self.0.list()
        }
        fn upsert(&self, _account: Account) -> Result<(), StoreError> {
            Err(StoreError::Io("simulated".into()))
        }
        fn remove(&self, id: AccountId) -> Result<(), StoreError> {
            self.0.remove(id)
        }
        fn next_id(&self) -> Result<AccountId, StoreError> {
            self.0.next_id()
        }
    }

    struct Harness {
        server: MockServer,
        accounts: Arc<SqlAccountStore>,
        keychain: Arc<MockKeychain>,
        listener: Arc<RecordingListener>,
        state: AuthState,
    }

    impl Harness {
        async fn new() -> Self {
            Self::with_store(|accounts| accounts).await
        }

        async fn with_store<S: AccountStore + 'static>(
            wrap: impl FnOnce(Arc<SqlAccountStore>) -> Arc<S>,
        ) -> Self {
            let mut conn = Connection::open_in_memory().expect("open in-memory db");
            migrate::run(&mut conn).expect("run migrations");
            let accounts = Arc::new(SqlAccountStore::new(Arc::new(Mutex::new(conn))));
            let keychain = Arc::new(MockKeychain::new());
            let server = MockServer::start().await;
            let oauth = OAuthClient::new("test-client", &server.uri(), &server.uri()).unwrap();
            let state = AuthState::from_parts(wrap(accounts.clone()), keychain.clone(), oauth);
            let listener = Arc::new(RecordingListener::default());
            state.set_listener(listener.clone());
            Self {
                server,
                accounts,
                keychain,
                listener,
                state,
            }
        }

        /// GitHub hands out a code, and `login` approves it straight away.
        async fn approved_by(self, login: &str) -> Self {
            self.approved_with(login, "repo,read:org").await
        }

        async fn approved_with(self, login: &str, scope: &str) -> Self {
            self.mount_code().await;
            self.mount_token_reply(json!({
                "access_token": "gho_new",
                "refresh_token": "ghr_new",
                "scope": scope,
            }))
            .await;
            Mock::given(method("GET"))
                .and(path("/user"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "login": login })))
                .mount(&self.server)
                .await;
            self
        }

        /// GitHub hands out a code that nobody ever approves.
        async fn never_approved(self) -> Self {
            self.mount_code().await;
            self.mount_token_reply(json!({ "error": "authorization_pending" }))
                .await;
            self
        }

        async fn mount_code(&self) {
            Mock::given(method("POST"))
                .and(path("/login/device/code"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "device_code": "device-secret",
                    "user_code": "WDJB-MJHT",
                    "verification_uri": "https://github.com/login/device",
                    "expires_in": 60,
                    "interval": 0,
                })))
                .mount(&self.server)
                .await;
        }

        async fn mount_token_reply(&self, body: serde_json::Value) {
            Mock::given(method("POST"))
                .and(path("/login/oauth/access_token"))
                .respond_with(
                    // A small delay keeps the zero-second poll loop from spinning.
                    ResponseTemplate::new(200)
                        .set_body_json(body)
                        .set_delay(Duration::from_millis(5)),
                )
                .mount(&self.server)
                .await;
        }

        fn seed(&self, id: AccountId, host: &str, login: &str) {
            self.accounts
                .upsert(Account {
                    id,
                    label: "Work".into(),
                    host: host.into(),
                    login: login.into(),
                    scopes: vec!["repo".into()],
                    expires_at: Some("2026-01-01T00:00:00Z".into()),
                    avatar_url: None,
                })
                .unwrap();
            self.keychain.set(&id, "ghp_old").unwrap();
        }

        async fn add(&self, label: &str) -> Result<Account, AuthCommandError> {
            let label = label.into();
            run(&self.state, SignInTarget::New { label }, |_| {}).await
        }

        async fn renew(&self, account_id: AccountId) -> Result<Account, AuthCommandError> {
            run(&self.state, SignInTarget::Existing { account_id }, |_| {}).await
        }

        fn stored(&self, id: AccountId) -> Option<String> {
            let entry = self.keychain.get(&id).unwrap()?;
            Some(entry.expose_secret().to_string())
        }

        fn account(&self, id: AccountId) -> Option<Account> {
            self.accounts
                .list()
                .unwrap()
                .into_iter()
                .find(|a| a.id == id)
        }

        fn events(&self) -> Vec<String> {
            self.listener.events.lock().unwrap().clone()
        }
    }

    // ────── Adding an account ──────

    #[tokio::test]
    async fn adding_saves_the_account_and_both_tokens() {
        let h = Harness::new().await.approved_by("ada").await;

        let account = h.add("  Work  ").await.unwrap();

        assert_eq!(account.label, "Work");
        assert_eq!(account.login, "ada");
        assert_eq!(account.host, "github.com");
        assert_eq!(account.scopes, vec!["repo", "read:org"]);
        assert_eq!(account.expires_at, None);
        assert_eq!(h.account(account.id), Some(account.clone()));
        let stored = h.stored(account.id).unwrap();
        assert!(stored.contains("gho_new") && stored.contains("ghr_new"));
        assert_eq!(h.events(), vec!["added 1"]);
    }

    #[tokio::test]
    async fn a_blank_label_falls_back_to_the_login() {
        let h = Harness::new().await.approved_by("ada").await;

        assert_eq!(h.add("   ").await.unwrap().label, "ada");
    }

    #[tokio::test]
    async fn the_prompt_carries_only_what_the_person_needs() {
        let h = Harness::new().await.approved_by("ada").await;
        let mut prompt = None;

        let target = SignInTarget::New { label: "".into() };
        run(&h.state, target, |p| prompt = Some(p)).await.unwrap();

        assert_eq!(
            serde_json::to_value(prompt.unwrap()).unwrap(),
            json!({
                "user_code": "WDJB-MJHT",
                "verification_uri": "https://github.com/login/device",
            })
        );
    }

    #[tokio::test]
    async fn adding_a_connected_user_names_the_account_and_changes_nothing() {
        let h = Harness::new().await.approved_by("ada").await;
        h.seed(1, "github.com", "ada");

        let err = h.add("Second").await.unwrap_err();

        assert!(
            matches!(&err, AuthCommandError::DuplicateAccount { existing_label, login }
                if existing_label == "Work" && login == "ada"),
            "got {err:?}"
        );
        assert_eq!(h.stored(1).as_deref(), Some("ghp_old"));
        assert_eq!(h.accounts.list().unwrap().len(), 1);
        assert!(h.events().is_empty());
    }

    #[tokio::test]
    async fn the_same_login_on_another_host_is_a_different_account() {
        let h = Harness::new().await.approved_by("ada").await;
        h.seed(1, "github.acme.corp", "ada");

        assert_eq!(h.add("").await.unwrap().id, 2);
    }

    #[tokio::test]
    async fn adding_rolls_the_keychain_back_when_the_account_cannot_be_saved() {
        let h = Harness::with_store(|accounts| Arc::new(ReadOnlyStore(accounts)))
            .await
            .approved_by("ada")
            .await;

        let err = h.add("").await.unwrap_err();

        assert!(matches!(err, AuthCommandError::Internal), "got {err:?}");
        assert_eq!(h.stored(1), None);
    }

    #[tokio::test]
    async fn a_locked_keychain_is_reported_with_its_hint() {
        let h = Harness::new().await.approved_by("ada").await;
        h.keychain.inject_failure(MockFailure::BackendUnavailable {
            hint: "Install libsecret/gnome-keyring and ensure it's running.".into(),
        });

        let err = h.add("").await.unwrap_err();

        assert!(
            matches!(&err, AuthCommandError::KeychainUnavailable { hint }
                if hint.contains("libsecret")),
            "got {err:?}"
        );
        assert!(h.accounts.list().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_grant_without_the_needed_scopes_is_refused() {
        let h = Harness::new().await.approved_with("ada", "repo").await;

        let err = h.add("").await.unwrap_err();

        assert!(
            matches!(&err, AuthCommandError::MissingScopes { missing }
                if missing == &["read:org"]),
            "got {err:?}"
        );
        assert!(h.accounts.list().unwrap().is_empty());
        assert_eq!(h.stored(1), None);
    }

    // ────── Signing in again ──────

    #[tokio::test]
    async fn signing_in_again_replaces_the_token_and_keeps_the_identity() {
        let h = Harness::new().await.approved_by("ada").await;
        h.seed(1, "github.com", "ada");

        h.renew(1).await.unwrap();

        assert!(h.stored(1).unwrap().contains("gho_new"));
        let account = h.account(1).unwrap();
        assert_eq!(account.label, "Work");
        assert_eq!(account.login, "ada");
        assert_eq!(account.scopes, vec!["repo", "read:org"]);
        // An old token's expiry would mark the renewed account as expired.
        assert_eq!(account.expires_at, None);
        assert_eq!(h.events(), vec!["updated 1"]);
    }

    #[tokio::test]
    async fn signing_in_again_as_someone_else_changes_nothing() {
        let h = Harness::new().await.approved_by("grace").await;
        h.seed(1, "github.com", "ada");
        let before = h.account(1);

        let err = h.renew(1).await.unwrap_err();

        assert!(
            matches!(&err, AuthCommandError::LoginMismatch { expected_login, actual_login }
                if expected_login == "ada" && actual_login == "grace"),
            "got {err:?}"
        );
        assert_eq!(h.stored(1).as_deref(), Some("ghp_old"));
        assert_eq!(h.account(1), before);
        assert!(h.events().is_empty());
    }

    #[tokio::test]
    async fn signing_in_again_succeeds_even_if_the_metadata_cannot_be_saved() {
        let h = Harness::with_store(|accounts| Arc::new(ReadOnlyStore(accounts)))
            .await
            .approved_by("ada")
            .await;
        h.seed(1, "github.com", "ada");

        h.renew(1).await.unwrap();

        assert!(h.stored(1).unwrap().contains("gho_new"));
        assert_eq!(h.events(), vec!["updated 1"]);
    }

    #[tokio::test]
    async fn an_enterprise_account_is_turned_away_before_asking_github() {
        let h = Harness::new().await;
        h.seed(1, "github.acme.corp", "ada");

        let err = h.renew(1).await.unwrap_err();

        assert!(
            matches!(&err, AuthCommandError::UnsupportedHost { host }
                if host == "github.acme.corp"),
            "got {err:?}"
        );
        assert!(h.server.received_requests().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn an_account_removed_during_the_wait_stays_removed() {
        let h = Harness::new().await.approved_by("ada").await;
        h.seed(1, "github.com", "ada");

        let target = SignInTarget::Existing { account_id: 1 };
        let err = run(&h.state, target, |_| {
            h.accounts.remove(1).unwrap();
            h.keychain.delete(&1).unwrap();
        })
        .await
        .unwrap_err();

        assert!(matches!(err, AuthCommandError::NotFound), "got {err:?}");
        assert_eq!(h.account(1), None);
        assert_eq!(h.stored(1), None);
    }

    // ────── Cancelling ──────

    #[tokio::test]
    async fn cancelling_stops_the_wait_and_saves_nothing() {
        let h = Harness::new().await.never_approved().await;

        let target = SignInTarget::New { label: "".into() };
        let err = run(&h.state, target, |_| h.state.cancel_sign_in())
            .await
            .unwrap_err();

        assert!(matches!(err, AuthCommandError::Cancelled), "got {err:?}");
        assert!(h.accounts.list().unwrap().is_empty());
    }

    #[tokio::test]
    async fn starting_again_cancels_the_sign_in_in_progress() {
        let h = Harness::new().await.never_approved().await;

        let first = h.add("");
        let second = async {
            tokio::time::sleep(Duration::from_millis(50)).await;
            tokio::time::timeout(Duration::from_millis(50), h.add("")).await
        };
        let (first, second) = tokio::join!(first, second);

        assert!(matches!(first, Err(AuthCommandError::Cancelled)));
        assert!(
            second.is_err(),
            "the second sign-in should still be waiting"
        );
    }

    #[test]
    fn targets_deserialise_from_the_shape_the_renderer_sends() {
        let new = serde_json::from_value(json!({ "kind": "new", "label": "Work" })).unwrap();
        assert!(matches!(new, SignInTarget::New { label } if label == "Work"));

        let existing =
            serde_json::from_value(json!({ "kind": "existing", "account_id": 3 })).unwrap();
        assert!(matches!(existing, SignInTarget::Existing { account_id: 3 }));
    }
}

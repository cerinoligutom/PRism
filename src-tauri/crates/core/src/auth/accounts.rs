//! The GitHub accounts PRism connects to, and the operations on them.

use std::sync::{Arc, Mutex, MutexGuard};

use tokio_util::sync::CancellationToken;

use crate::auth::keychain::{KeychainBackend, KeychainError};
use crate::auth::oauth::{OAuthClient, OAuthError};
use crate::auth::sign_in;
use crate::auth::token_source::KeychainTokenSource;
use crate::clock::Clock;
use crate::github::auth::{AccountHandle, AuthError, TokenSource};
use crate::model::{Account, AccountError, AccountId, SignInPrompt, SignInTarget};
use crate::store::{Store, StoreError};

const MAX_LABEL_CHARS: usize = 100;

/// Connects GitHub accounts and keeps them signed in.
pub struct Accounts {
    pub(super) store: Arc<Store>,
    pub(super) oauth: OAuthClient,
    pub(super) clock: Clock,
    pub(super) tokens: Arc<KeychainTokenSource>,
    sign_in: Mutex<CancellationToken>,
}

impl Accounts {
    pub fn new(
        store: Arc<Store>,
        keychain: Arc<dyn KeychainBackend>,
        oauth: OAuthClient,
        clock: Clock,
    ) -> Accounts {
        let tokens = Arc::new(KeychainTokenSource::new(keychain, oauth.clone()));
        Accounts {
            store,
            oauth,
            clock,
            tokens,
            sign_in: Mutex::new(CancellationToken::new()),
        }
    }

    /// For the GitHub clients, so that they use the tokens this stores.
    pub fn tokens(&self) -> Arc<dyn TokenSource> {
        self.tokens.clone()
    }

    pub fn list(&self) -> Result<Vec<Account>, AccountError> {
        Ok(self.store.accounts()?)
    }

    /// Calls `on_prompt` once with the code, then waits until the person
    /// approves or declines it on GitHub.
    pub async fn sign_in(
        &self,
        target: SignInTarget,
        on_prompt: impl FnOnce(SignInPrompt) + Send,
    ) -> Result<Account, AccountError> {
        let cancellation = self.start_sign_in();
        sign_in::run(self, target, on_prompt, cancellation).await
    }

    /// Stops the sign-in in progress, if there is one.
    pub fn cancel_sign_in(&self) {
        self.lock_sign_in().cancel();
    }

    pub fn rename(&self, id: AccountId, label: &str) -> Result<Account, AccountError> {
        let account = self.store.account(id)?.ok_or(AccountError::NotFound)?;
        let label = label_from(label, &account.login);
        self.store
            .rename_account(id, &label)?
            .ok_or(AccountError::NotFound)
    }

    pub fn remove(&self, id: AccountId) -> Result<(), AccountError> {
        let account = self.store.account(id)?.ok_or(AccountError::NotFound)?;
        let handle = AccountHandle::new(account.id, account.login);
        self.tokens.remove(&handle)?;
        if !self.store.remove_account(id)? {
            return Err(AccountError::NotFound);
        }
        Ok(())
    }

    /// The page on GitHub where the person reviews what PRism can access.
    pub fn access_url(&self) -> String {
        self.oauth.access_url()
    }

    fn start_sign_in(&self) -> CancellationToken {
        let current = CancellationToken::new();
        let previous = std::mem::replace(&mut *self.lock_sign_in(), current.clone());
        previous.cancel();
        current
    }

    fn lock_sign_in(&self) -> MutexGuard<'_, CancellationToken> {
        self.sign_in
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Trims a label and keeps it to 100 characters. An empty one becomes the login.
pub(super) fn label_from(raw: &str, login: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return login.to_string();
    }
    let label: String = trimmed.chars().take(MAX_LABEL_CHARS).collect();
    label.trim_end().to_string()
}

impl From<OAuthError> for AccountError {
    fn from(err: OAuthError) -> Self {
        match err {
            OAuthError::Unreachable(reason) => {
                tracing::warn!(%reason, "sign-in couldn't reach GitHub");
                AccountError::Network
            }
            OAuthError::UnknownClient => {
                tracing::error!("GitHub doesn't recognise the client ID in auth/oauth.rs");
                AccountError::BuildNotAccepted
            }
            OAuthError::DeviceFlowDisabled => AccountError::BuildNotAccepted,
            OAuthError::Declined => AccountError::Declined,
            OAuthError::CodeExpired => AccountError::CodeExpired,
            OAuthError::Refused(code) => AccountError::Refused { code },
        }
    }
}

impl From<KeychainError> for AccountError {
    fn from(err: KeychainError) -> Self {
        match err {
            KeychainError::BackendUnavailable { hint } => {
                AccountError::KeychainUnavailable { hint }
            }
            KeychainError::AccessDenied => AccountError::KeychainDenied,
            other => internal("keychain", &other),
        }
    }
}

impl From<AuthError> for AccountError {
    fn from(err: AuthError) -> Self {
        match err {
            AuthError::Keychain(err) => err.into(),
            other => internal("auth", &other),
        }
    }
}

impl From<StoreError> for AccountError {
    fn from(err: StoreError) -> Self {
        match err {
            // A duplicate from the store carries no login. The sign-in path
            // fills both fields in before it returns `AlreadyConnected`.
            StoreError::Duplicate => AccountError::AlreadyConnected {
                login: String::new(),
                label: String::new(),
            },
            other => internal("store", &other),
        }
    }
}

fn internal(context: &str, err: &dyn std::fmt::Display) -> AccountError {
    tracing::error!(error = %err, "auth failed while reading the {context}");
    AccountError::Internal
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::keychain::{MockFailure, MockKeychain};
    use crate::auth::test_support::{AVATAR, Harness, assert_no_secret, expected_prompt};
    use crate::auth::tokens::Credential;
    use crate::store::NewAccount;
    use secrecy::{ExposeSecret, SecretString};
    use serde_json::json;

    const NOW: crate::model::Timestamp = 1_000_000;

    fn accounts_with(store: Arc<Store>, keychain: Arc<dyn KeychainBackend>) -> Accounts {
        let oauth = OAuthClient::new(
            "test-client",
            "https://github.com",
            "https://api.github.com",
        )
        .unwrap();
        let clock: Clock = Arc::new(|| NOW);
        Accounts::new(store, keychain, oauth, clock)
    }

    fn accounts(keychain: Arc<MockKeychain>) -> (Accounts, Arc<Store>) {
        let store = Arc::new(Store::in_memory());
        (accounts_with(Arc::clone(&store), keychain), store)
    }

    fn seed(store: &Store, login: &str, label: &str) -> Account {
        store
            .add_account(
                &NewAccount {
                    login: login.into(),
                    label: label.into(),
                    avatar_url: None,
                    scopes: vec!["repo".into()],
                },
                NOW,
            )
            .unwrap()
    }

    fn seed_token(keychain: &MockKeychain, id: AccountId) {
        let credential = Credential {
            access_token: SecretString::from("gho_old"),
            refresh_token: Some(SecretString::from("ghr_old")),
        };
        keychain
            .set(&id, credential.encode().expose_secret())
            .unwrap();
    }

    #[test]
    fn accounts_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Accounts>();
    }

    #[test]
    fn list_returns_the_accounts_in_the_store() {
        let keychain = Arc::new(MockKeychain::new());
        let (accounts, store) = accounts(keychain);
        let ada = seed(&store, "ada", "Work");

        assert_eq!(accounts.list().unwrap(), vec![ada]);
    }

    #[tokio::test]
    async fn connecting_a_new_account_saves_it_and_its_tokens() {
        let h = Harness::new().await;
        h.approved_by("ada", "repo,read:org").await;

        let (result, prompt) = h.add_with_prompt("  Work  ").await;
        let account = result.unwrap();

        assert_eq!(
            account,
            Account {
                id: 1,
                login: "ada".into(),
                label: "Work".into(),
                avatar_url: Some(AVATAR.into()),
                scopes: vec!["repo".into(), "read:org".into()],
            }
        );
        assert_eq!(h.store.accounts().unwrap(), vec![account]);
        assert_eq!(
            h.stored(1),
            Some(("gho_new".into(), Some("ghr_new".into())))
        );
        assert_eq!(prompt, Some(expected_prompt()));
        let token = h
            .accounts
            .tokens()
            .token(&AccountHandle::new(1, "ada"))
            .unwrap();
        assert_eq!(token.expose_secret(), "gho_new");
    }

    #[tokio::test]
    async fn a_blank_label_becomes_the_login_and_a_long_one_is_cut_to_100_characters() {
        let h = Harness::new().await;
        h.approved_by("ada", "repo,read:org").await;
        assert_eq!(h.add("   ").await.unwrap().label, "ada");

        let h = Harness::new().await;
        h.approved_by("ben", "repo,read:org").await;
        let long = format!("  {}  ", "x".repeat(120));
        let cut = h.add(&long).await.unwrap();
        assert_eq!(cut.label, "x".repeat(100));
        assert_eq!(
            h.store.account(cut.id).unwrap().unwrap().label,
            "x".repeat(100)
        );
    }

    #[tokio::test]
    async fn signing_in_again_replaces_the_tokens_and_profile() {
        let h = Harness::new().await;
        let ada = h.seed("Ada", "Work");
        h.approved_by("ada", "repo,read:org,gist").await;

        let (result, prompt) = h.renew_with_prompt(ada.id).await;
        let account = result.unwrap();

        assert_eq!(account.login, "Ada");
        assert_eq!(account.label, "Work");
        assert_eq!(account.avatar_url, Some(AVATAR.into()));
        assert_eq!(
            account.scopes,
            vec!["repo".to_string(), "read:org".into(), "gist".into()]
        );
        assert_eq!(h.store.account(ada.id).unwrap(), Some(account));
        assert_eq!(
            h.stored(ada.id),
            Some(("gho_new".into(), Some("ghr_new".into())))
        );
        assert_eq!(prompt, Some(expected_prompt()));
    }

    #[tokio::test]
    async fn connecting_a_login_in_other_letters_is_already_connected() {
        let h = Harness::new().await;
        let ada = h.seed("Ada", "Work");
        h.approved_by("ada", "repo,read:org").await;

        let err = h.add("Second").await.unwrap_err();

        assert_eq!(
            err,
            AccountError::AlreadyConnected {
                login: "ada".into(),
                label: "Work".into(),
            }
        );
        assert_no_secret(&err);
        assert_eq!(h.store.accounts().unwrap(), vec![ada]);
        assert_eq!(
            h.stored(1),
            Some(("gho_old".into(), Some("ghr_old".into())))
        );
        assert!(h.keychain.get(&2).unwrap().is_none());
    }

    #[test]
    fn tokens_reads_what_is_in_the_keychain() {
        let keychain = Arc::new(MockKeychain::new());
        let (accounts, _store) = accounts(keychain.clone());
        seed_token(&keychain, 7);

        let token = accounts
            .tokens()
            .token(&AccountHandle::new(7, "ada"))
            .unwrap();

        assert_eq!(token.expose_secret(), "gho_old");
    }

    #[test]
    fn access_url_is_this_apps_page() {
        let keychain = Arc::new(MockKeychain::new());
        let (accounts, _store) = accounts(keychain);

        assert_eq!(
            accounts.access_url(),
            "https://github.com/settings/connections/applications/test-client"
        );
    }

    #[test]
    fn rename_trims_keeps_100_characters_and_falls_back_to_the_login() {
        let keychain = Arc::new(MockKeychain::new());
        let (accounts, store) = accounts(keychain);
        let ada = seed(&store, "ada", "Work");

        assert_eq!(accounts.rename(ada.id, "  Home  ").unwrap().label, "Home");
        assert_eq!(accounts.rename(ada.id, "   ").unwrap().label, "ada");
        let long = "x".repeat(120);
        assert_eq!(
            accounts.rename(ada.id, &long).unwrap().label,
            "x".repeat(100)
        );
        assert_eq!(
            store.account(ada.id).unwrap().unwrap().label,
            "x".repeat(100)
        );
    }

    #[test]
    fn rename_returns_not_found_for_an_unknown_account() {
        let keychain = Arc::new(MockKeychain::new());
        let (accounts, store) = accounts(keychain);

        assert_eq!(
            accounts.rename(99, "Nope").unwrap_err(),
            AccountError::NotFound
        );
        assert!(store.accounts().unwrap().is_empty());
    }

    #[test]
    fn remove_deletes_the_keychain_entry_then_the_account() {
        let keychain = Arc::new(MockKeychain::new());
        let (accounts, store) = accounts(keychain.clone());
        let ada = seed(&store, "ada", "Work");
        seed_token(&keychain, ada.id);

        accounts.remove(ada.id).unwrap();

        assert_eq!(store.account(ada.id).unwrap(), None);
        assert!(keychain.get(&ada.id).unwrap().is_none());
    }

    #[test]
    fn remove_counts_a_missing_keychain_entry_as_removed() {
        let keychain = Arc::new(MockKeychain::new());
        let (accounts, store) = accounts(keychain.clone());
        let ada = seed(&store, "ada", "Work");

        accounts.remove(ada.id).unwrap();

        assert_eq!(store.account(ada.id).unwrap(), None);
        assert!(keychain.get(&ada.id).unwrap().is_none());
    }

    #[test]
    fn remove_leaves_the_account_when_the_keychain_fails() {
        let keychain = Arc::new(MockKeychain::new());
        let (accounts, store) = accounts(keychain.clone());
        let ada = seed(&store, "ada", "Work");
        seed_token(&keychain, ada.id);
        keychain.inject_failure(MockFailure::AccessDenied);

        let err = accounts.remove(ada.id).unwrap_err();

        assert_eq!(err, AccountError::KeychainDenied);
        assert_eq!(store.account(ada.id).unwrap(), Some(ada.clone()));
        assert!(keychain.get(&ada.id).is_err());

        keychain.clear_failure();
        assert!(keychain.get(&ada.id).unwrap().is_some());
        accounts.remove(ada.id).unwrap();
        assert_eq!(store.account(ada.id).unwrap(), None);
    }

    #[test]
    fn remove_reports_an_unknown_account_as_not_found() {
        let keychain = Arc::new(MockKeychain::new());
        let (accounts, store) = accounts(keychain);

        assert_eq!(accounts.remove(99).unwrap_err(), AccountError::NotFound);
        assert!(store.accounts().unwrap().is_empty());
    }

    #[test]
    fn oauth_errors_map_to_their_cases() {
        let cases: Vec<(OAuthError, AccountError)> = vec![
            (
                OAuthError::Unreachable("offline".into()),
                AccountError::Network,
            ),
            (OAuthError::UnknownClient, AccountError::BuildNotAccepted),
            (
                OAuthError::DeviceFlowDisabled,
                AccountError::BuildNotAccepted,
            ),
            (OAuthError::Declined, AccountError::Declined),
            (OAuthError::CodeExpired, AccountError::CodeExpired),
            (
                OAuthError::Refused("unverified_user_email".into()),
                AccountError::Refused {
                    code: "unverified_user_email".into(),
                },
            ),
        ];

        for (input, expected) in cases {
            assert_eq!(AccountError::from(input), expected);
        }
    }

    #[test]
    fn keychain_errors_map_to_their_cases() {
        assert_eq!(
            AccountError::from(KeychainError::BackendUnavailable {
                hint: "unlock it".into(),
            }),
            AccountError::KeychainUnavailable {
                hint: "unlock it".into(),
            }
        );
        assert_eq!(
            AccountError::from(KeychainError::AccessDenied),
            AccountError::KeychainDenied
        );
        assert_eq!(
            AccountError::from(KeychainError::Corrupted),
            AccountError::Internal
        );
        assert_eq!(
            AccountError::from(KeychainError::Other("detail".into())),
            AccountError::Internal
        );
    }

    #[test]
    fn auth_errors_map_to_their_cases() {
        assert_eq!(
            AccountError::from(AuthError::Keychain(KeychainError::BackendUnavailable {
                hint: "unlock it".into(),
            })),
            AccountError::KeychainUnavailable {
                hint: "unlock it".into(),
            }
        );
        assert_eq!(
            AccountError::from(AuthError::Keychain(KeychainError::AccessDenied)),
            AccountError::KeychainDenied
        );
        assert_eq!(
            AccountError::from(AuthError::Missing(1)),
            AccountError::Internal
        );
        assert_eq!(
            AccountError::from(AuthError::Empty(1)),
            AccountError::Internal
        );
        assert_eq!(
            AccountError::from(AuthError::RenewalFailed("detail".into())),
            AccountError::Internal
        );
    }

    #[test]
    fn store_errors_map_to_their_cases() {
        assert!(matches!(
            AccountError::from(StoreError::Duplicate),
            AccountError::AlreadyConnected { .. }
        ));
        let errors = [
            StoreError::NewerVersion { found: 2, known: 1 },
            StoreError::Sqlite(rusqlite::Error::InvalidQuery),
            StoreError::Io(std::io::Error::other("detail")),
            StoreError::Json(serde_json::from_str::<i32>("nope").unwrap_err()),
            StoreError::Corrupt("detail".into()),
        ];
        for err in errors {
            assert_eq!(AccountError::from(err), AccountError::Internal);
        }
    }

    #[test]
    fn errors_serialise_with_a_snake_case_kind() {
        let cases = [
            (AccountError::Network, json!({ "kind": "network" })),
            (AccountError::Cancelled, json!({ "kind": "cancelled" })),
            (AccountError::Declined, json!({ "kind": "declined" })),
            (AccountError::CodeExpired, json!({ "kind": "code_expired" })),
            (
                AccountError::BuildNotAccepted,
                json!({ "kind": "build_not_accepted" }),
            ),
            (
                AccountError::Refused { code: "x".into() },
                json!({ "kind": "refused", "code": "x" }),
            ),
            (
                AccountError::MissingScopes {
                    missing: vec!["repo".into()],
                },
                json!({ "kind": "missing_scopes", "missing": ["repo"] }),
            ),
            (
                AccountError::DifferentLogin {
                    expected: "ada".into(),
                    actual: "grace".into(),
                },
                json!({
                    "kind": "different_login",
                    "expected": "ada",
                    "actual": "grace",
                }),
            ),
            (
                AccountError::AlreadyConnected {
                    login: "ada".into(),
                    label: "Work".into(),
                },
                json!({
                    "kind": "already_connected",
                    "login": "ada",
                    "label": "Work",
                }),
            ),
            (AccountError::NotFound, json!({ "kind": "not_found" })),
            (
                AccountError::KeychainUnavailable {
                    hint: "unlock".into(),
                },
                json!({ "kind": "keychain_unavailable", "hint": "unlock" }),
            ),
            (
                AccountError::KeychainDenied,
                json!({ "kind": "keychain_denied" }),
            ),
            (AccountError::Internal, json!({ "kind": "internal" })),
        ];
        for (error, expected) in cases {
            assert_eq!(serde_json::to_value(&error).unwrap(), expected);
        }
    }

    #[test]
    fn sign_in_targets_and_prompts_use_the_shape_the_renderer_sends() {
        let new = serde_json::from_value(json!({ "kind": "new", "label": "Work" })).unwrap();
        assert!(matches!(new, SignInTarget::New { label } if label == "Work"));
        let existing =
            serde_json::from_value(json!({ "kind": "existing", "account_id": 3 })).unwrap();
        assert!(matches!(existing, SignInTarget::Existing { account_id: 3 }));
        assert_eq!(
            serde_json::to_value(expected_prompt()).unwrap(),
            json!({
                "user_code": "WDJB-MJHT",
                "verification_uri": "https://github.com/login/device",
            })
        );
    }

    #[test]
    fn no_error_shows_a_token_in_its_debug_or_display() {
        let tokens = ["gho_new", "ghr_new", "device-secret"];
        let errors = vec![
            AccountError::Network,
            AccountError::Cancelled,
            AccountError::Declined,
            AccountError::CodeExpired,
            AccountError::BuildNotAccepted,
            AccountError::Refused {
                code: "unverified_user_email".into(),
            },
            AccountError::MissingScopes {
                missing: vec!["read:org".into()],
            },
            AccountError::DifferentLogin {
                expected: "ada".into(),
                actual: "grace".into(),
            },
            AccountError::AlreadyConnected {
                login: "ada".into(),
                label: "Work".into(),
            },
            AccountError::NotFound,
            AccountError::KeychainUnavailable {
                hint: "unlock".into(),
            },
            AccountError::KeychainDenied,
            AccountError::Internal,
            AccountError::from(OAuthError::Unreachable("gho_new".into())),
            AccountError::from(KeychainError::Other("ghr_new".into())),
            AccountError::from(AuthError::RenewalFailed("device-secret".into())),
            AccountError::from(StoreError::Corrupt("gho_new".into())),
            AccountError::from(StoreError::Duplicate),
        ];

        for error in errors {
            let outputs = [error.to_string(), format!("{error:?}")];
            for output in outputs {
                for token in tokens {
                    assert!(!output.contains(token), "{output}");
                }
            }
        }
    }
}

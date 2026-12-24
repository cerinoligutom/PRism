//! One sign-in with GitHub, from the code it hands out to the account it saves.

use std::sync::Arc;

use tokio_util::sync::CancellationToken;

use crate::auth::accounts::{Accounts, label_from};
use crate::auth::oauth::{Grant, OAuthClient, User};
use crate::github::auth::AccountHandle;
use crate::model::{Account, AccountError, AccountId, SignInPrompt, SignInTarget};
use crate::store::{NewAccount, StoreError};

pub(super) async fn run(
    accounts: &Accounts,
    target: SignInTarget,
    on_prompt: impl FnOnce(SignInPrompt) + Send,
    cancellation: CancellationToken,
) -> Result<Account, AccountError> {
    if let SignInTarget::Existing { account_id } = &target {
        // Checked before asking for a code so nobody approves a request that
        // can't work.
        load_account(accounts, *account_id).await?;
    }

    let approved = approve(accounts, &cancellation, on_prompt).await?;
    if cancellation.is_cancelled() {
        return Err(AccountError::Cancelled);
    }

    match target {
        SignInTarget::New { label } => add_account(accounts, &label, approved, &cancellation).await,
        SignInTarget::Existing { account_id } => {
            let account = load_account(accounts, account_id).await?;
            sign_in_again(accounts, account, approved, &cancellation).await
        }
    }
}

struct Approved {
    user: User,
    grant: Grant,
}

async fn approve(
    accounts: &Accounts,
    cancellation: &CancellationToken,
    on_prompt: impl FnOnce(SignInPrompt) + Send,
) -> Result<Approved, AccountError> {
    tokio::select! {
        biased;
        () = cancellation.cancelled() => Err(AccountError::Cancelled),
        result = approve_on_github(&accounts.oauth, cancellation, on_prompt) => result,
    }
}

async fn approve_on_github(
    oauth: &OAuthClient,
    cancellation: &CancellationToken,
    on_prompt: impl FnOnce(SignInPrompt) + Send,
) -> Result<Approved, AccountError> {
    let code = oauth.request_device_code().await?;
    on_prompt(SignInPrompt {
        user_code: code.user_code.clone(),
        verification_uri: code.verification_uri.clone(),
    });
    if cancellation.is_cancelled() {
        return Err(AccountError::Cancelled);
    }
    let grant = oauth.wait_for_approval(&code).await?;
    let missing = grant.missing_scopes();
    if !missing.is_empty() {
        return Err(AccountError::MissingScopes { missing });
    }
    let user = oauth.fetch_login(&grant.credential.access_token).await?;
    Ok(Approved { user, grant })
}

async fn add_account(
    accounts: &Accounts,
    raw_label: &str,
    approved: Approved,
    cancellation: &CancellationToken,
) -> Result<Account, AccountError> {
    let Approved { user, grant } = approved;
    let existing = find_by_login(accounts, &user.login).await?;
    if let Some(existing) = existing {
        return Err(AccountError::AlreadyConnected {
            login: user.login,
            label: existing.label,
        });
    }
    if cancellation.is_cancelled() {
        return Err(AccountError::Cancelled);
    }

    let label = label_from(raw_label, &user.login);
    let Grant { credential, scopes } = grant;
    let new = NewAccount {
        login: user.login.clone(),
        label,
        avatar_url: user.avatar_url,
        scopes,
    };
    let now = (accounts.clock)();
    let login = new.login.clone();
    let store = Arc::clone(&accounts.store);
    let added = blocking(move || store.add_account(&new, now)).await?;
    let account = match added {
        Ok(account) => account,
        Err(StoreError::Duplicate) => {
            let label = existing_label(accounts, &login).await;
            return Err(AccountError::AlreadyConnected { login, label });
        }
        Err(err) => return Err(err.into()),
    };

    let handle = AccountHandle::new(account.id, account.login.clone());
    let tokens = Arc::clone(&accounts.tokens);
    let saved = blocking(move || tokens.store(&handle, &credential)).await?;
    if let Err(err) = saved {
        remove_after_failed_keychain(accounts, account.id).await;
        return Err(err.into());
    }
    Ok(account)
}

async fn sign_in_again(
    accounts: &Accounts,
    account: Account,
    approved: Approved,
    cancellation: &CancellationToken,
) -> Result<Account, AccountError> {
    let Approved { user, grant } = approved;
    if cancellation.is_cancelled() {
        return Err(AccountError::Cancelled);
    }
    if !account.login.eq_ignore_ascii_case(&user.login) {
        return Err(AccountError::DifferentLogin {
            expected: account.login,
            actual: user.login,
        });
    }

    let Grant { credential, scopes } = grant;
    let id = account.id;
    let handle = AccountHandle::new(id, account.login.clone());
    let tokens = Arc::clone(&accounts.tokens);
    let saved = blocking(move || tokens.store(&handle, &credential)).await?;
    saved.map_err(AccountError::from)?;

    let updated = Account {
        avatar_url: user.avatar_url.clone(),
        scopes: scopes.clone(),
        ..account
    };
    let store = Arc::clone(&accounts.store);
    let result =
        blocking(move || store.update_sign_in(id, user.avatar_url.as_deref(), &scopes)).await?;
    match result {
        Ok(Some(saved)) => Ok(saved),
        Ok(None) => {
            tracing::warn!(
                account_id = id,
                "sign-in: the account was removed while saving its picture and scopes"
            );
            Ok(updated)
        }
        Err(err) => {
            tracing::warn!(
                account_id = id,
                error = %err,
                "sign-in: couldn't save the picture and scopes"
            );
            Ok(updated)
        }
    }
}

async fn load_account(accounts: &Accounts, id: AccountId) -> Result<Account, AccountError> {
    let store = Arc::clone(&accounts.store);
    let found = blocking(move || store.account(id)).await??;
    found.ok_or(AccountError::NotFound)
}

async fn find_by_login(accounts: &Accounts, login: &str) -> Result<Option<Account>, AccountError> {
    let store = Arc::clone(&accounts.store);
    let login = login.to_string();
    let found = blocking(move || store.account_by_login(&login)).await??;
    Ok(found)
}

async fn existing_label(accounts: &Accounts, login: &str) -> String {
    let store = Arc::clone(&accounts.store);
    let query = login.to_string();
    match blocking(move || store.account_by_login(&query)).await {
        Ok(Ok(Some(existing))) => existing.label,
        Ok(Ok(None)) => login.to_string(),
        Ok(Err(err)) => {
            tracing::warn!(error = %err, "couldn't look up the account that already has a login");
            login.to_string()
        }
        Err(_) => login.to_string(),
    }
}

async fn remove_after_failed_keychain(accounts: &Accounts, id: AccountId) {
    let store = Arc::clone(&accounts.store);
    match blocking(move || store.remove_account(id)).await {
        Ok(Ok(_)) => {}
        Ok(Err(err)) => {
            tracing::error!(
                account_id = id,
                error = %err,
                "couldn't remove the account after the keychain failed"
            );
        }
        Err(_) => {}
    }
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, AccountError> {
    tokio::task::spawn_blocking(work).await.map_err(|err| {
        tracing::error!(error = %err, "an auth background task failed");
        AccountError::Internal
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use secrecy::{ExposeSecret, SecretString};
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use crate::auth::keychain::{KeychainBackend, KeychainError, MockFailure, MockKeychain};
    use crate::auth::test_support::{
        AVATAR, Harness, NOW, assert_no_secret, build, expected_prompt,
    };
    use crate::auth::tokens::Credential;
    use crate::store::{NewAccount, Store};

    #[tokio::test]
    async fn signing_in_again_as_someone_else_changes_nothing() {
        let h = Harness::new().await;
        let ada = h.seed("ada", "Work");
        h.approved_by("grace", "repo,read:org").await;

        let err = h.renew(ada.id).await.unwrap_err();

        assert_eq!(
            err,
            AccountError::DifferentLogin {
                expected: "ada".into(),
                actual: "grace".into(),
            }
        );
        assert_no_secret(&err);
        assert_eq!(h.store.account(ada.id).unwrap(), Some(ada));
        assert_eq!(
            h.stored(1),
            Some(("gho_old".into(), Some("ghr_old".into())))
        );
    }

    #[tokio::test]
    async fn missing_scopes_are_reported_and_nothing_is_saved() {
        let h = Harness::new().await;
        h.mount_code(0).await;
        h.mount_token_body(json!({
            "access_token": "gho_new",
            "refresh_token": "ghr_new",
            "scope": "repo",
        }))
        .await;

        let (result, prompt) = h.add_with_prompt("Work").await;
        let err = result.unwrap_err();

        assert_eq!(
            err,
            AccountError::MissingScopes {
                missing: vec!["read:org".into()],
            }
        );
        assert_no_secret(&err);
        assert_eq!(prompt, Some(expected_prompt()));
        h.assert_nothing_saved();
        let requests = h.server.received_requests().await.unwrap();
        assert!(requests.iter().all(|r| r.url.path() != "/user"));
    }

    #[tokio::test]
    async fn device_code_failures_map_to_their_errors_and_save_nothing() {
        let cases = [
            (ResponseTemplate::new(503), AccountError::Network),
            (
                ResponseTemplate::new(200)
                    .set_body_json(json!({ "error": "incorrect_client_credentials" })),
                AccountError::BuildNotAccepted,
            ),
            (
                ResponseTemplate::new(200)
                    .set_body_json(json!({ "error": "device_flow_disabled" })),
                AccountError::BuildNotAccepted,
            ),
        ];
        for (reply, expected) in cases {
            let h = Harness::new().await;
            h.mount_code_response(reply).await;
            let mut prompted = false;

            let err = h
                .accounts
                .sign_in(
                    SignInTarget::New {
                        label: "Work".into(),
                    },
                    |_| prompted = true,
                )
                .await
                .unwrap_err();

            assert_eq!(err, expected);
            assert!(!prompted);
            h.assert_nothing_saved();
        }
    }

    #[tokio::test]
    async fn token_refusals_map_to_their_errors_and_save_nothing() {
        let cases = [
            (json!({ "error": "access_denied" }), AccountError::Declined),
            (
                json!({ "error": "expired_token" }),
                AccountError::CodeExpired,
            ),
            (
                json!({ "error": "unverified_user_email" }),
                AccountError::Refused {
                    code: "unverified_user_email".into(),
                },
            ),
        ];
        for (body, expected) in cases {
            let h = Harness::new().await;
            h.mount_code(0).await;
            h.mount_token_body(body).await;

            let (result, prompt) = h.add_with_prompt("Work").await;
            let err = result.unwrap_err();

            assert_eq!(err, expected);
            assert_no_secret(&err);
            assert!(prompt.is_some());
            h.assert_nothing_saved();
        }
    }

    #[tokio::test]
    async fn an_unknown_account_is_not_found_before_github_is_asked() {
        let h = Harness::new().await;
        h.mount_code(0).await;

        let err = h.renew(99).await.unwrap_err();

        assert_eq!(err, AccountError::NotFound);
        assert!(h.server.received_requests().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn an_account_removed_while_approving_a_new_sign_in_is_not_found() {
        let h = Harness::new().await;
        let ada = h.seed("ada", "Work");
        h.approved_by("ada", "repo,read:org").await;
        let (store, keychain, id) = (Arc::clone(&h.store), Arc::clone(&h.keychain), ada.id);

        let err = h
            .accounts
            .sign_in(SignInTarget::Existing { account_id: id }, move |_| {
                store.remove_account(id).unwrap();
                keychain.delete(&id).unwrap();
            })
            .await
            .unwrap_err();

        assert_eq!(err, AccountError::NotFound);
        assert_eq!(h.store.account(id).unwrap(), None);
        assert!(h.keychain.get(&id).unwrap().is_none());
    }

    #[tokio::test]
    async fn keychain_failures_roll_back_the_new_account() {
        let cases = [
            (
                MockFailure::BackendUnavailable {
                    hint: "unlock it".into(),
                },
                AccountError::KeychainUnavailable {
                    hint: "unlock it".into(),
                },
            ),
            (MockFailure::AccessDenied, AccountError::KeychainDenied),
            (MockFailure::Corrupted, AccountError::Internal),
            (MockFailure::Other("detail".into()), AccountError::Internal),
        ];
        for (failure, expected) in cases {
            let h = Harness::new().await;
            h.approved_by("ada", "repo,read:org").await;
            h.keychain.inject_failure(failure);

            let err = h.add("Work").await.unwrap_err();

            assert_eq!(err, expected);
            assert_no_secret(&err);
            h.keychain.clear_failure();
            h.assert_nothing_saved();
        }
    }

    #[tokio::test]
    async fn a_keychain_failure_while_signing_in_again_keeps_the_old_state() {
        let h = Harness::new().await;
        let ada = h.seed("ada", "Work");
        h.approved_by("ada", "repo,read:org").await;
        h.keychain.inject_failure(MockFailure::AccessDenied);

        let err = h.renew(ada.id).await.unwrap_err();

        assert_eq!(err, AccountError::KeychainDenied);
        assert_no_secret(&err);
        assert_eq!(h.store.account(ada.id).unwrap(), Some(ada));
        h.keychain.clear_failure();
        assert_eq!(
            h.stored(1),
            Some(("gho_old".into(), Some("ghr_old".into())))
        );
    }

    #[tokio::test]
    async fn cancelling_from_the_prompt_callback_stops_the_sign_in() {
        let h = Harness::new().await;
        h.never_approved().await;

        let err = h
            .accounts
            .sign_in(
                SignInTarget::New {
                    label: String::new(),
                },
                |_| h.accounts.cancel_sign_in(),
            )
            .await
            .unwrap_err();

        assert_eq!(err, AccountError::Cancelled);
        h.assert_nothing_saved();
    }

    #[tokio::test]
    async fn cancelling_while_waiting_ends_with_cancelled_and_saves_nothing() {
        let h = Harness::new().await;
        h.never_approved().await;
        let (tx, rx) = tokio::sync::oneshot::channel();
        let accounts = &h.accounts;
        let sign_in = accounts.sign_in(
            SignInTarget::New {
                label: "Work".into(),
            },
            move |_| {
                let _ = tx.send(());
            },
        );
        let canceller = async move {
            rx.await.unwrap();
            tokio::time::sleep(Duration::from_millis(20)).await;
            accounts.cancel_sign_in();
        };
        let (result, ()) = tokio::join!(sign_in, canceller);

        assert_eq!(result.unwrap_err(), AccountError::Cancelled);
        h.assert_nothing_saved();
    }

    #[tokio::test]
    async fn a_second_sign_in_cancels_the_first() {
        let h = Harness::new().await;
        h.never_approved().await;
        let accounts = &h.accounts;
        let (tx, rx) = tokio::sync::oneshot::channel();
        let first = accounts.sign_in(
            SignInTarget::New {
                label: "First".into(),
            },
            move |_| {
                let _ = tx.send(());
            },
        );
        tokio::pin!(first);
        tokio::select! {
            result = &mut first => panic!("the first sign-in finished early: {result:?}"),
            _ = rx => {}
        }
        let second = accounts.sign_in(
            SignInTarget::New {
                label: "Second".into(),
            },
            |_| {},
        );
        let (first_result, second_result) = tokio::join!(
            &mut first,
            tokio::time::timeout(Duration::from_millis(80), second),
        );

        assert_eq!(first_result.unwrap_err(), AccountError::Cancelled);
        assert!(
            second_result.is_err(),
            "the second sign-in should still be waiting"
        );
        h.assert_nothing_saved();
    }

    #[tokio::test]
    async fn dropping_the_sign_in_future_stops_it() {
        let h = Harness::new().await;
        h.mount_code(0).await;
        Mock::given(method("POST"))
            .and(path("/login/oauth/access_token"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_millis(100))
                    .set_body_json(json!({
                        "access_token": "gho_new",
                        "refresh_token": "ghr_new",
                        "scope": "repo,read:org",
                    })),
            )
            .mount(&h.server)
            .await;
        h.mount_user("ada", Some(AVATAR)).await;
        let (tx, rx) = tokio::sync::oneshot::channel();
        {
            let sign_in = h.accounts.sign_in(
                SignInTarget::New {
                    label: "Work".into(),
                },
                move |_| {
                    let _ = tx.send(());
                },
            );
            tokio::pin!(sign_in);
            tokio::select! {
                result = &mut sign_in => panic!("the sign-in finished early: {result:?}"),
                _ = rx => {}
            }
        }

        tokio::time::sleep(Duration::from_millis(200)).await;

        h.assert_nothing_saved();
    }

    struct RemovingKeychain {
        inner: Arc<MockKeychain>,
        store: Arc<Store>,
    }

    impl KeychainBackend for RemovingKeychain {
        fn get(&self, account: &AccountId) -> Result<Option<SecretString>, KeychainError> {
            self.inner.get(account)
        }

        fn set(&self, account: &AccountId, token: &str) -> Result<(), KeychainError> {
            let _ = self.store.remove_account(*account);
            self.inner.set(account, token)
        }

        fn delete(&self, account: &AccountId) -> Result<(), KeychainError> {
            self.inner.delete(account)
        }
    }

    #[tokio::test]
    async fn signing_in_again_returns_the_account_when_saving_its_profile_fails() {
        let server = MockServer::start().await;
        let store = Arc::new(Store::in_memory());
        let inner = Arc::new(MockKeychain::new());
        let keychain = Arc::new(RemovingKeychain {
            inner: Arc::clone(&inner),
            store: Arc::clone(&store),
        });
        let accounts = build(&server, Arc::clone(&store), keychain);
        let ada = store
            .add_account(
                &NewAccount {
                    login: "ada".into(),
                    label: "Work".into(),
                    avatar_url: None,
                    scopes: vec!["repo".into()],
                },
                NOW,
            )
            .unwrap();
        let old = Credential {
            access_token: SecretString::from("gho_old"),
            refresh_token: Some(SecretString::from("ghr_old")),
        };
        inner.set(&ada.id, old.encode().expose_secret()).unwrap();
        let h = Harness {
            server,
            store,
            keychain: inner,
            accounts,
        };
        h.approved_by("ada", "repo,read:org").await;

        let account = h.renew(ada.id).await.unwrap();

        assert_eq!(account.avatar_url, Some(AVATAR.into()));
        assert_eq!(account.scopes, vec!["repo".to_string(), "read:org".into()]);
        assert_eq!(h.store.account(ada.id).unwrap(), None);
        assert_eq!(
            h.stored(ada.id),
            Some(("gho_new".into(), Some("ghr_new".into())))
        );
    }

    struct SlowKeychain {
        inner: MockKeychain,
        runtime_stayed_free: Arc<AtomicBool>,
    }

    impl KeychainBackend for SlowKeychain {
        fn get(&self, account: &AccountId) -> Result<Option<SecretString>, KeychainError> {
            self.inner.get(account)
        }

        fn set(&self, account: &AccountId, token: &str) -> Result<(), KeychainError> {
            std::thread::sleep(Duration::from_millis(100));
            assert!(
                self.runtime_stayed_free.load(Ordering::SeqCst),
                "the async runtime was blocked while the keychain was busy"
            );
            self.inner.set(account, token)
        }

        fn delete(&self, account: &AccountId) -> Result<(), KeychainError> {
            self.inner.delete(account)
        }
    }

    #[tokio::test]
    async fn sign_in_keeps_the_keychain_off_the_async_thread() {
        let server = MockServer::start().await;
        let store = Arc::new(Store::in_memory());
        let free = Arc::new(AtomicBool::new(false));
        let keychain = Arc::new(SlowKeychain {
            inner: MockKeychain::new(),
            runtime_stayed_free: Arc::clone(&free),
        });
        let accounts = build(&server, Arc::clone(&store), keychain);
        let h = Harness {
            server,
            store,
            keychain: Arc::new(MockKeychain::new()),
            accounts,
        };
        h.approved_by("ada", "repo,read:org").await;

        let ticker = async {
            tokio::time::sleep(Duration::from_millis(20)).await;
            free.store(true, Ordering::SeqCst);
        };
        let (result, ()) = tokio::join!(h.add("Work"), ticker);

        assert_eq!(result.unwrap().login, "ada");
    }
}

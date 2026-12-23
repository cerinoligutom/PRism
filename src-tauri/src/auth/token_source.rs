//! `KeychainTokenSource` — production [`TokenSource`] backed by the OS keychain.
//!
//! The trait, `AccountHandle`, and `AuthError` live at the canonical path
//! [`crate::github::auth`] (shipped by issue #11). This module re-exports them
//! for convenience and provides the concrete keychain-backed impl.

use std::sync::{Arc, Mutex, MutexGuard};

use secrecy::{ExposeSecret, SecretString};

pub use crate::github::auth::{AccountHandle, AccountId, AuthError, Renewal, TokenSource};

use crate::auth::keychain::KeychainBackend;
use crate::auth::oauth::{OAuthClient, OAuthError};
use crate::auth::tokens::Credential;

/// Production `TokenSource` backed by the OS keychain. Entries are addressed
/// by `(service, user)` where `service = SERVICE` and `user = account id`.
pub struct KeychainTokenSource {
    backend: Arc<dyn KeychainBackend>,
    oauth: OAuthClient,
    /// Serialises keychain access across accounts so the OS "Allow keychain
    /// access?" prompt fires once per launch instead of once per per-account
    /// sync loop. Held only across backend calls (sync, brief) so it is safe
    /// to use a `std::sync::Mutex` from async tasks.
    prompt_lock: Mutex<()>,
    /// Held for a whole renewal, so requests that are rejected together share
    /// one. GitHub accepts a refresh token once, and a second attempt with the
    /// same one would sign the account out.
    renewal_lock: tokio::sync::Mutex<()>,
}

impl KeychainTokenSource {
    pub fn new(backend: Arc<dyn KeychainBackend>, oauth: OAuthClient) -> Self {
        Self {
            backend,
            oauth,
            prompt_lock: Mutex::new(()),
            renewal_lock: tokio::sync::Mutex::new(()),
        }
    }

    pub fn store(&self, account: &AccountHandle, credential: &Credential) -> Result<(), AuthError> {
        let _guard = self.lock_keychain();
        self.write(account.id, credential)
    }

    pub fn remove(&self, account: &AccountHandle) -> Result<(), AuthError> {
        let _guard = self.lock_keychain();
        self.backend.delete(&account.id).map_err(AuthError::from)
    }

    fn lock_keychain(&self) -> MutexGuard<'_, ()> {
        // Recover from a poisoned lock: the inner data is `()`, so a panic in
        // a previous holder cannot have left state inconsistent.
        self.prompt_lock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Callers hold the keychain lock.
    fn read(&self, account_id: AccountId) -> Result<Option<Credential>, AuthError> {
        Ok(self.backend.get(&account_id)?.map(Credential::decode))
    }

    /// Callers hold the keychain lock.
    fn write(&self, account_id: AccountId, credential: &Credential) -> Result<(), AuthError> {
        self.backend
            .set(&account_id, credential.encode().expose_secret())
            .map_err(AuthError::from)
    }

    fn load(&self, account_id: AccountId) -> Result<Option<Credential>, AuthError> {
        let _guard = self.lock_keychain();
        self.read(account_id)
    }

    /// Save a renewed credential over the one it came from, and return what is
    /// stored afterwards. If the account was removed or signed in again while
    /// GitHub was answering, that newer state wins.
    fn replace(
        &self,
        account_id: AccountId,
        old: &Credential,
        renewed: Credential,
    ) -> Result<Option<Credential>, AuthError> {
        let _guard = self.lock_keychain();
        let stored = self.read(account_id)?;
        if !stored
            .as_ref()
            .is_some_and(|stored| stored.has_access_token(&old.access_token))
        {
            return Ok(stored);
        }
        self.write(account_id, &renewed)?;
        Ok(Some(renewed))
    }

    async fn renew_stored(
        &self,
        account_id: AccountId,
        rejected: &SecretString,
    ) -> Result<Option<SecretString>, AuthError> {
        let _renewing = self.renewal_lock.lock().await;
        let Some(stored) = self.load(account_id)? else {
            return Ok(None);
        };
        if !stored.has_access_token(rejected) {
            // Another request renewed it, or the person signed in again.
            return Ok(Some(stored.access_token));
        }
        let Some(refresh_token) = &stored.refresh_token else {
            return Ok(None);
        };

        let current = match self.oauth.refresh(refresh_token).await {
            Ok(renewed) => self.replace(account_id, &stored, renewed)?,
            Err(OAuthError::Unreachable(reason)) => return Err(AuthError::RenewalFailed(reason)),
            Err(err) => {
                tracing::warn!(account_id, %err, "github refused to renew a sign-in");
                // A second copy of PRism sharing this keychain may have spent
                // the refresh token first and stored a working pair.
                self.load(account_id)?
                    .filter(|latest| !latest.has_access_token(rejected))
            }
        };
        Ok(current.map(|credential| credential.access_token))
    }
}

impl TokenSource for KeychainTokenSource {
    fn token(&self, account: &AccountHandle) -> Result<SecretString, AuthError> {
        self.load(account.id)?
            .map(|credential| credential.access_token)
            .ok_or(AuthError::Missing(account.id))
    }

    fn renew(self: Arc<Self>, account: &AccountHandle, rejected: SecretString) -> Renewal {
        let account_id = account.id;
        // On its own task because the sync worker times its requests out. The
        // old tokens die the moment GitHub issues new ones, so a renewal
        // dropped before it's saved would sign the account out.
        let renewal = tokio::spawn(async move { self.renew_stored(account_id, &rejected).await });
        Box::pin(async move {
            renewal
                .await
                .unwrap_or_else(|e| Err(AuthError::RenewalFailed(e.to_string())))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::keychain::{KeychainError, MockKeychain};
    use serde_json::json;
    use std::time::Duration;
    use wiremock::matchers::{body_string_contains, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn handle(id: AccountId) -> AccountHandle {
        AccountHandle::new(id, "github.com", "Test")
    }

    fn credential(access: &str, refresh: Option<&str>) -> Credential {
        Credential {
            access_token: SecretString::from(access),
            refresh_token: refresh.map(SecretString::from),
        }
    }

    fn secret(token: &str) -> SecretString {
        SecretString::from(token)
    }

    /// A source with no GitHub behind it. Anything that calls out fails.
    fn offline_source(backend: Arc<dyn KeychainBackend>) -> Arc<KeychainTokenSource> {
        source_against("http://127.0.0.1:1", backend)
    }

    fn source_against(url: &str, backend: Arc<dyn KeychainBackend>) -> Arc<KeychainTokenSource> {
        let oauth = OAuthClient::new("test-client", url, url).unwrap();
        Arc::new(KeychainTokenSource::new(backend, oauth))
    }

    async fn renew(
        source: &Arc<KeychainTokenSource>,
        rejected: &str,
    ) -> Result<Option<String>, AuthError> {
        let renewed = Arc::clone(source)
            .renew(&handle(1), secret(rejected))
            .await?;
        Ok(renewed.map(|token| token.expose_secret().to_string()))
    }

    /// The access and refresh token stored for account 1.
    fn stored(source: &KeychainTokenSource) -> Option<(String, Option<String>)> {
        source.load(1).unwrap().map(|c| {
            (
                c.access_token.expose_secret().to_string(),
                c.refresh_token.map(|t| t.expose_secret().to_string()),
            )
        })
    }

    fn new_pair() -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_json(json!({
            "access_token": "gho_new",
            "refresh_token": "ghr_new",
            "scope": "repo,read:org",
        }))
    }

    async fn mount_refresh(server: &MockServer, reply: impl wiremock::Respond + 'static) {
        Mock::given(method("POST"))
            .and(path("/login/oauth/access_token"))
            .and(body_string_contains("refresh_token=ghr_old"))
            .respond_with(reply)
            .expect(1)
            .mount(server)
            .await;
    }

    #[test]
    fn store_then_fetch_returns_the_access_token() {
        let source = offline_source(Arc::new(MockKeychain::new()));

        source
            .store(&handle(7), &credential("gho_a", Some("ghr_b")))
            .unwrap();

        let token = source.token(&handle(7)).unwrap();
        assert_eq!(token.expose_secret(), "gho_a");
    }

    #[test]
    fn fetch_returns_missing_when_no_token_stored() {
        let source = offline_source(Arc::new(MockKeychain::new()));

        let err = source.token(&handle(42)).expect_err("expected missing");

        assert!(matches!(err, AuthError::Missing(42)));
    }

    #[test]
    fn remove_clears_the_token() {
        let source = offline_source(Arc::new(MockKeychain::new()));
        source.store(&handle(1), &credential("a", None)).unwrap();

        source.remove(&handle(1)).unwrap();

        let err = source
            .token(&handle(1))
            .expect_err("expected missing after remove");
        assert!(matches!(err, AuthError::Missing(1)));
    }

    #[tokio::test]
    async fn renewing_stores_and_returns_the_new_pair() {
        let server = MockServer::start().await;
        mount_refresh(&server, new_pair()).await;
        let source = source_against(&server.uri(), Arc::new(MockKeychain::new()));
        source
            .store(&handle(1), &credential("gho_old", Some("ghr_old")))
            .unwrap();

        let renewed = renew(&source, "gho_old").await.unwrap();

        assert_eq!(renewed.as_deref(), Some("gho_new"));
        assert_eq!(
            stored(&source),
            Some(("gho_new".into(), Some("ghr_new".into())))
        );
    }

    #[tokio::test]
    async fn requests_rejected_together_share_one_renewal() {
        let server = MockServer::start().await;
        // `mount_refresh` expects exactly one call.
        mount_refresh(&server, new_pair().set_delay(Duration::from_millis(50))).await;
        let source = source_against(&server.uri(), Arc::new(MockKeychain::new()));
        source
            .store(&handle(1), &credential("gho_old", Some("ghr_old")))
            .unwrap();

        let (a, b, c) = tokio::join!(
            renew(&source, "gho_old"),
            renew(&source, "gho_old"),
            renew(&source, "gho_old"),
        );

        for renewed in [a, b, c] {
            assert_eq!(renewed.unwrap().as_deref(), Some("gho_new"));
        }
    }

    #[tokio::test]
    async fn a_renewal_is_saved_even_if_the_caller_gives_up() {
        let server = MockServer::start().await;
        mount_refresh(&server, new_pair().set_delay(Duration::from_millis(200))).await;
        let source = source_against(&server.uri(), Arc::new(MockKeychain::new()));
        source
            .store(&handle(1), &credential("gho_old", Some("ghr_old")))
            .unwrap();

        let gave_up =
            tokio::time::timeout(Duration::from_millis(20), renew(&source, "gho_old")).await;
        assert!(gave_up.is_err(), "the caller should have timed out");

        for _ in 0..100 {
            if stored(&source).is_some_and(|(access, _)| access == "gho_new") {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("the new pair was never stored: {:?}", stored(&source));
    }

    #[tokio::test]
    async fn an_outage_is_an_error_and_keeps_the_stored_pair() {
        let source = offline_source(Arc::new(MockKeychain::new()));
        source
            .store(&handle(1), &credential("gho_old", Some("ghr_old")))
            .unwrap();

        let result = renew(&source, "gho_old").await;

        assert!(matches!(result, Err(AuthError::RenewalFailed(_))));
        assert_eq!(
            stored(&source),
            Some(("gho_old".into(), Some("ghr_old".into())))
        );
    }

    #[tokio::test]
    async fn a_refused_refresh_token_means_signing_in_again() {
        let server = MockServer::start().await;
        let refused = json!({ "error": "bad_refresh_token" });
        mount_refresh(&server, ResponseTemplate::new(200).set_body_json(refused)).await;
        let source = source_against(&server.uri(), Arc::new(MockKeychain::new()));
        source
            .store(&handle(1), &credential("gho_old", Some("ghr_old")))
            .unwrap();

        assert_eq!(renew(&source, "gho_old").await.unwrap(), None);
    }

    #[tokio::test]
    async fn a_personal_access_token_cannot_be_renewed() {
        let backend = MockKeychain::new();
        backend.set(&1, "ghp_old").unwrap();
        let source = offline_source(Arc::new(backend));

        // Reaching for GitHub would be an error here, not `None`.
        assert_eq!(renew(&source, "ghp_old").await.unwrap(), None);
    }

    #[tokio::test]
    async fn a_token_that_was_already_replaced_is_returned_without_renewing() {
        let source = offline_source(Arc::new(MockKeychain::new()));
        source
            .store(&handle(1), &credential("gho_current", Some("ghr_current")))
            .unwrap();

        let renewed = renew(&source, "gho_old").await.unwrap();

        assert_eq!(renewed.as_deref(), Some("gho_current"));
    }

    #[tokio::test]
    async fn a_pair_stored_by_another_copy_of_the_app_is_picked_up() {
        let server = MockServer::start().await;
        let backend = Arc::new(MockKeychain::new());
        let other_copy = Arc::clone(&backend);
        mount_refresh(&server, move |_: &wiremock::Request| {
            let theirs = credential("gho_theirs", Some("ghr_theirs"));
            other_copy.set(&1, theirs.encode().expose_secret()).unwrap();
            ResponseTemplate::new(200).set_body_json(json!({ "error": "bad_refresh_token" }))
        })
        .await;
        let source = source_against(&server.uri(), backend);
        source
            .store(&handle(1), &credential("gho_old", Some("ghr_old")))
            .unwrap();

        let renewed = renew(&source, "gho_old").await.unwrap();

        assert_eq!(renewed.as_deref(), Some("gho_theirs"));
    }

    #[tokio::test]
    async fn removing_an_account_mid_renewal_leaves_nothing_behind() {
        let server = MockServer::start().await;
        let backend = Arc::new(MockKeychain::new());
        let removing = Arc::clone(&backend);
        mount_refresh(&server, move |_: &wiremock::Request| {
            removing.delete(&1).unwrap();
            new_pair()
        })
        .await;
        let source = source_against(&server.uri(), backend);
        source
            .store(&handle(1), &credential("gho_old", Some("ghr_old")))
            .unwrap();

        assert_eq!(renew(&source, "gho_old").await.unwrap(), None);
        assert_eq!(stored(&source), None);
    }

    #[tokio::test]
    async fn signing_in_again_mid_renewal_keeps_the_newer_sign_in() {
        let server = MockServer::start().await;
        let backend = Arc::new(MockKeychain::new());
        let signing_in = Arc::clone(&backend);
        mount_refresh(&server, move |_: &wiremock::Request| {
            let newer = credential("gho_newer", Some("ghr_newer"));
            signing_in.set(&1, newer.encode().expose_secret()).unwrap();
            new_pair()
        })
        .await;
        let source = source_against(&server.uri(), backend);
        source
            .store(&handle(1), &credential("gho_old", Some("ghr_old")))
            .unwrap();

        let renewed = renew(&source, "gho_old").await.unwrap();

        assert_eq!(renewed.as_deref(), Some("gho_newer"));
        assert_eq!(
            stored(&source),
            Some(("gho_newer".into(), Some("ghr_newer".into())))
        );
    }

    /// Backend that records the peak number of concurrently-active `get`
    /// calls, with a short sleep inside each read to widen the race window.
    #[derive(Default)]
    struct ConcurrencyProbe {
        active: std::sync::atomic::AtomicUsize,
        peak: std::sync::atomic::AtomicUsize,
    }

    impl KeychainBackend for ConcurrencyProbe {
        fn get(&self, _account: &AccountId) -> Result<Option<SecretString>, KeychainError> {
            use std::sync::atomic::Ordering::SeqCst;
            let now = self.active.fetch_add(1, SeqCst) + 1;
            // Track the high-water mark of concurrent callers inside `get`.
            self.peak.fetch_max(now, SeqCst);
            // Stall long enough that, absent serialisation, other threads
            // would observe each other inside the critical section.
            std::thread::sleep(Duration::from_millis(20));
            self.active.fetch_sub(1, SeqCst);
            Ok(Some(secret("gho_xyz")))
        }

        fn set(&self, _account: &AccountId, _token: &str) -> Result<(), KeychainError> {
            Ok(())
        }

        fn delete(&self, _account: &AccountId) -> Result<(), KeychainError> {
            Ok(())
        }
    }

    #[test]
    fn concurrent_token_calls_serialise_through_prompt_lock() {
        let probe = Arc::new(ConcurrencyProbe::default());
        let source = offline_source(probe.clone());
        let mut handles = Vec::new();
        for id in 0..8u64 {
            let source = Arc::clone(&source);
            handles.push(std::thread::spawn(move || {
                source.token(&handle(id)).unwrap();
            }));
        }
        for h in handles {
            h.join().unwrap();
        }

        assert_eq!(
            probe.peak.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "prompt_lock should hold concurrent token() calls to one at a time"
        );
    }
}

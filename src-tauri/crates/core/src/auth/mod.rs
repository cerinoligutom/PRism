//! Signing in with GitHub and keeping the tokens in the keychain.

pub mod accounts;
pub mod keychain;
pub mod oauth;
pub mod sign_in;
pub mod token_source;
pub mod tokens;

pub use accounts::Accounts;
pub use token_source::KeychainTokenSource;

#[cfg(test)]
pub(crate) mod test_support {
    use std::sync::Arc;
    use std::time::Duration;

    use secrecy::{ExposeSecret, SecretString};
    use serde_json::{Value, json};
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use crate::auth::accounts::Accounts;
    use crate::auth::keychain::{KeychainBackend, MockKeychain};
    use crate::auth::oauth::OAuthClient;
    use crate::auth::tokens::Credential;
    use crate::clock::Clock;
    use crate::model::{Account, AccountError, AccountId, SignInPrompt, SignInTarget, Timestamp};
    use crate::store::{NewAccount, Store};

    pub(crate) const NOW: Timestamp = 1_000_000;
    pub(crate) const CODE: &str = "WDJB-MJHT";
    pub(crate) const DEVICE: &str = "https://github.com/login/device";
    pub(crate) const AVATAR: &str = "https://example.test/ada.png";

    pub(crate) struct Harness {
        pub(crate) server: MockServer,
        pub(crate) store: Arc<Store>,
        pub(crate) keychain: Arc<MockKeychain>,
        pub(crate) accounts: Accounts,
    }

    pub(crate) fn build(
        server: &MockServer,
        store: Arc<Store>,
        keychain: Arc<dyn KeychainBackend>,
    ) -> Accounts {
        let oauth = OAuthClient::new("test-client", &server.uri(), &server.uri()).unwrap();
        let clock: Clock = Arc::new(|| NOW);
        Accounts::new(store, keychain, oauth, clock)
    }

    pub(crate) fn expected_prompt() -> SignInPrompt {
        SignInPrompt {
            user_code: CODE.into(),
            verification_uri: DEVICE.into(),
        }
    }

    pub(crate) fn assert_no_secret(error: &AccountError) {
        for output in [error.to_string(), format!("{error:?}")] {
            for secret in ["gho_new", "ghr_new", "gho_old", "ghr_old", "device-secret"] {
                assert!(!output.contains(secret), "{output}");
            }
        }
    }

    impl Harness {
        pub(crate) async fn new() -> Self {
            let server = MockServer::start().await;
            let store = Arc::new(Store::in_memory());
            let keychain = Arc::new(MockKeychain::new());
            let accounts = build(&server, Arc::clone(&store), keychain.clone());
            Self {
                server,
                store,
                keychain,
                accounts,
            }
        }

        pub(crate) async fn mount_code(&self, interval: u64) {
            Mock::given(method("POST"))
                .and(path("/login/device/code"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "device_code": "device-secret",
                    "user_code": CODE,
                    "verification_uri": DEVICE,
                    "expires_in": 60,
                    "interval": interval,
                })))
                .mount(&self.server)
                .await;
        }

        pub(crate) async fn mount_code_response(&self, reply: ResponseTemplate) {
            Mock::given(method("POST"))
                .and(path("/login/device/code"))
                .respond_with(reply)
                .mount(&self.server)
                .await;
        }

        pub(crate) async fn mount_token_body(&self, body: Value) {
            Mock::given(method("POST"))
                .and(path("/login/oauth/access_token"))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_body_json(body)
                        .set_delay(Duration::from_millis(5)),
                )
                .mount(&self.server)
                .await;
        }

        pub(crate) async fn mount_user(&self, login: &str, avatar: Option<&str>) {
            Mock::given(method("GET"))
                .and(path("/user"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "login": login,
                    "avatar_url": avatar,
                })))
                .mount(&self.server)
                .await;
        }

        pub(crate) async fn approved_by(&self, login: &str, scope: &str) {
            self.mount_code(0).await;
            self.mount_token_body(json!({
                "access_token": "gho_new",
                "refresh_token": "ghr_new",
                "scope": scope,
            }))
            .await;
            self.mount_user(login, Some(AVATAR)).await;
        }

        pub(crate) async fn never_approved(&self) {
            self.mount_code(0).await;
            self.mount_token_body(json!({ "error": "authorization_pending" }))
                .await;
        }

        pub(crate) fn seed(&self, login: &str, label: &str) -> Account {
            let account = self
                .store
                .add_account(
                    &NewAccount {
                        login: login.into(),
                        label: label.into(),
                        avatar_url: None,
                        scopes: vec!["repo".into()],
                    },
                    NOW,
                )
                .unwrap();
            let credential = Credential {
                access_token: SecretString::from("gho_old"),
                refresh_token: Some(SecretString::from("ghr_old")),
            };
            self.keychain
                .set(&account.id, credential.encode().expose_secret())
                .unwrap();
            account
        }

        pub(crate) fn stored(&self, id: AccountId) -> Option<(String, Option<String>)> {
            let entry = self.keychain.get(&id).unwrap()?;
            let credential = Credential::decode(entry);
            Some((
                credential.access_token.expose_secret().to_string(),
                credential
                    .refresh_token
                    .map(|token| token.expose_secret().to_string()),
            ))
        }

        pub(crate) async fn add(&self, label: &str) -> Result<Account, AccountError> {
            self.accounts
                .sign_in(
                    SignInTarget::New {
                        label: label.into(),
                    },
                    |_| {},
                )
                .await
        }

        pub(crate) async fn renew(&self, account_id: AccountId) -> Result<Account, AccountError> {
            self.accounts
                .sign_in(SignInTarget::Existing { account_id }, |_| {})
                .await
        }

        pub(crate) async fn add_with_prompt(
            &self,
            label: &str,
        ) -> (Result<Account, AccountError>, Option<SignInPrompt>) {
            let mut prompt = None;
            let result = self
                .accounts
                .sign_in(
                    SignInTarget::New {
                        label: label.into(),
                    },
                    |p| prompt = Some(p),
                )
                .await;
            (result, prompt)
        }

        pub(crate) async fn renew_with_prompt(
            &self,
            account_id: AccountId,
        ) -> (Result<Account, AccountError>, Option<SignInPrompt>) {
            let mut prompt = None;
            let result = self
                .accounts
                .sign_in(SignInTarget::Existing { account_id }, |p| prompt = Some(p))
                .await;
            (result, prompt)
        }

        pub(crate) fn assert_nothing_saved(&self) {
            assert!(self.store.accounts().unwrap().is_empty());
            assert!(self.keychain.get(&1).unwrap().is_none());
        }
    }
}

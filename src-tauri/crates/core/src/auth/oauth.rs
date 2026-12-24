//! GitHub's OAuth device flow, and renewing the tokens it hands out.
//!
//! The device flow needs only a client ID. GitHub's redirect flow wants a
//! client secret as well, which a desktop app can't keep.

use std::time::Duration;

use reqwest::header::{ACCEPT, CONTENT_TYPE};
use reqwest::{RequestBuilder, StatusCode};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use thiserror::Error;
use tokio::time::{Instant, sleep};
use url::form_urlencoded;

use crate::auth::tokens::Credential;
use crate::github::client::DEFAULT_USER_AGENT;

/// Client ID of PRism's OAuth app on github.com. It names the app and isn't a
/// secret. `docs/wiki/Releasing.md` covers registering the app.
const CLIENT_ID: &str = "Ov23li5H30zwkzooPFOS";
const WEB_URL: &str = "https://github.com";
const API_URL: &str = "https://api.github.com";

/// `repo` is the only scope that reads private pull requests, and `read:org`
/// resolves the teams asked to review. PRism can't work without both.
const REQUIRED_SCOPES: [&str; 2] = ["repo", "read:org"];

/// Asks for short-lived tokens with a refresh token, whichever way the OAuth
/// app itself is configured.
const OFFLINE_ACCESS_SCOPE: &str = "offline_access";

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Ceiling for the poll delay while GitHub can't be reached.
const MAX_RETRY_DELAY: Duration = Duration::from_secs(60);

/// Added to the poll interval when GitHub asks to slow down without naming a
/// new one (RFC 8628, section 3.5).
const SLOW_DOWN_STEP: Duration = Duration::from_secs(5);

#[derive(Debug, Error)]
pub enum OAuthError {
    /// Offline, timed out, or an outage. Trying again may work.
    #[error("couldn't reach GitHub: {0}")]
    Unreachable(String),
    /// The client ID is missing, mistyped, or belongs to a deleted app.
    /// GitHub gives the same answer for all three.
    #[error("GitHub doesn't recognise this build's client ID")]
    UnknownClient,
    #[error("the device flow is turned off for this build's OAuth app")]
    DeviceFlowDisabled,
    #[error("the request was declined on GitHub")]
    Declined,
    #[error("the code expired before it was approved")]
    CodeExpired,
    #[error("GitHub refused the request: {0}")]
    Refused(String),
}

/// GitHub's answer to a request for a device code.
#[derive(Clone, Debug, Deserialize)]
pub struct DeviceCode {
    /// Exchanged for the tokens once approved, so it never leaves the backend.
    device_code: SecretString,
    /// What the person types on GitHub.
    pub user_code: String,
    pub verification_uri: String,
    expires_in: u64,
    interval: u64,
}

/// An approved sign-in.
#[derive(Debug)]
pub struct Grant {
    pub credential: Credential,
    pub scopes: Vec<String>,
}

impl Grant {
    /// Scopes PRism needs that weren't granted.
    pub fn missing_scopes(&self) -> Vec<String> {
        REQUIRED_SCOPES
            .into_iter()
            .filter(|required| !self.scopes.iter().any(|granted| granted == required))
            .map(String::from)
            .collect()
    }
}

#[derive(Deserialize)]
struct TokenReply {
    #[serde(flatten)]
    credential: Credential,
    #[serde(default)]
    scope: String,
}

/// The token endpoints answer 200 for refusals too, so the body decides.
#[derive(Deserialize)]
#[serde(untagged)]
enum Reply<T> {
    Refused {
        error: String,
        interval: Option<u64>,
    },
    Ok(T),
}

/// The GitHub user a token belongs to.
#[derive(Debug, Deserialize)]
pub struct User {
    pub login: String,
    #[serde(default)]
    pub avatar_url: Option<String>,
}

enum Poll {
    Approved(Grant),
    Pending,
    SlowDown { interval: Option<u64> },
}

/// Speaks to GitHub's sign-in endpoints. Cheap to clone.
#[derive(Clone)]
pub struct OAuthClient {
    http: reqwest::Client,
    client_id: String,
    web_url: String,
    api_url: String,
}

impl OAuthClient {
    /// The client PRism ships with, for github.com.
    pub fn github() -> Result<Self, String> {
        Self::new(CLIENT_ID, WEB_URL, API_URL)
    }

    pub fn new(client_id: &str, web_url: &str, api_url: &str) -> Result<Self, String> {
        let http = reqwest::Client::builder()
            .user_agent(DEFAULT_USER_AGENT)
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(|e| format!("build sign-in client: {e}"))?;
        Ok(Self {
            http,
            client_id: client_id.into(),
            web_url: web_url.into(),
            api_url: api_url.into(),
        })
    }

    /// Where the person reviews PRism's access on GitHub, asks an organisation
    /// to approve it, or revokes it.
    pub fn access_url(&self) -> String {
        format!(
            "{}/settings/connections/applications/{}",
            self.web_url, self.client_id
        )
    }

    pub async fn request_device_code(&self) -> Result<DeviceCode, OAuthError> {
        let scope = format!("{} {OFFLINE_ACCESS_SCOPE}", REQUIRED_SCOPES.join(" "));
        let form = [("client_id", self.client_id.as_str()), ("scope", &scope)];
        match self.post("/login/device/code", &form).await? {
            Reply::Ok(code) => Ok(code),
            Reply::Refused { error, .. } => Err(refusal(error)),
        }
    }

    /// Poll until the person approves or declines, or the code expires.
    ///
    /// Losing the connection isn't fatal: people switch networks or VPNs while
    /// they're off approving the request.
    pub async fn wait_for_approval(&self, code: &DeviceCode) -> Result<Grant, OAuthError> {
        let started = Instant::now();
        let lifetime = Duration::from_secs(code.expires_in);
        let mut interval = Duration::from_secs(code.interval);
        let mut delay = interval;
        while started.elapsed().saturating_add(delay) < lifetime {
            sleep(delay).await;
            match self.poll(code).await {
                Ok(Poll::Approved(grant)) => return Ok(grant),
                Ok(Poll::Pending) => delay = interval,
                Ok(Poll::SlowDown { interval: asked }) => {
                    interval =
                        asked.map_or(interval.saturating_add(SLOW_DOWN_STEP), Duration::from_secs);
                    delay = interval;
                }
                Err(OAuthError::Unreachable(reason)) => {
                    tracing::warn!(%reason, "sign-in poll failed, trying again");
                    delay = delay.saturating_mul(2).min(MAX_RETRY_DELAY);
                }
                Err(other) => return Err(other),
            }
        }
        Err(OAuthError::CodeExpired)
    }

    async fn poll(&self, code: &DeviceCode) -> Result<Poll, OAuthError> {
        let form = [
            ("client_id", self.client_id.as_str()),
            ("device_code", code.device_code.expose_secret()),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ];
        match self.post("/login/oauth/access_token", &form).await? {
            Reply::Ok(reply) => Ok(Poll::Approved(grant(reply))),
            Reply::Refused { error, interval } => match error.as_str() {
                "authorization_pending" => Ok(Poll::Pending),
                "slow_down" => Ok(Poll::SlowDown { interval }),
                _ => Err(refusal(error)),
            },
        }
    }

    /// Trade a refresh token for a new pair. GitHub accepts each refresh token
    /// once, so the caller has to store the result before anything else.
    pub async fn refresh(&self, refresh_token: &SecretString) -> Result<Credential, OAuthError> {
        let form = [
            ("client_id", self.client_id.as_str()),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token.expose_secret()),
        ];
        match self.post("/login/oauth/access_token", &form).await? {
            Reply::Ok(reply) => Ok(grant(reply).credential),
            Reply::Refused { error, .. } => Err(refusal(error)),
        }
    }

    /// The GitHub user a token belongs to. The browser decides who approves a
    /// request, so this has to be checked every time.
    pub async fn fetch_login(&self, token: &SecretString) -> Result<User, OAuthError> {
        let request = self
            .http
            .get(format!("{}/user", self.api_url))
            .bearer_auth(token.expose_secret())
            .header(ACCEPT, "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
        let (status, body) = exchange(request).await?;
        if !status.is_success() {
            return Err(OAuthError::Refused(status.to_string()));
        }
        parse::<User>(&body)
    }

    async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        form: &[(&str, &str)],
    ) -> Result<Reply<T>, OAuthError> {
        let body = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(form)
            .finish();
        let request = self
            .http
            .post(format!("{}{path}", self.web_url))
            .header(ACCEPT, "application/json")
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(body);
        let (_, body) = exchange(request).await?;
        parse(&body)
    }
}

/// Send a request, treating an outage the same as being offline.
async fn exchange(request: RequestBuilder) -> Result<(StatusCode, Vec<u8>), OAuthError> {
    let unreachable = |e: reqwest::Error| OAuthError::Unreachable(e.to_string());
    let response = request.send().await.map_err(unreachable)?;
    let status = response.status();
    if status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS {
        return Err(OAuthError::Unreachable(status.to_string()));
    }
    let body = response.bytes().await.map_err(unreachable)?;
    Ok((status, body.to_vec()))
}

/// An unreadable reply usually comes from something in between, such as a
/// proxy. The parse error is dropped because it can quote the body, which may
/// hold a token.
fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T, OAuthError> {
    serde_json::from_slice(body)
        .map_err(|_| OAuthError::Unreachable("the reply couldn't be read".into()))
}

fn grant(reply: TokenReply) -> Grant {
    Grant {
        credential: reply.credential,
        scopes: reply
            .scope
            .split([',', ' '])
            .filter(|scope| !scope.is_empty())
            .map(String::from)
            .collect(),
    }
}

fn refusal(code: String) -> OAuthError {
    match code.as_str() {
        "access_denied" => OAuthError::Declined,
        "expired_token" => OAuthError::CodeExpired,
        "device_flow_disabled" => OAuthError::DeviceFlowDisabled,
        "Not Found" | "incorrect_client_credentials" => OAuthError::UnknownClient,
        _ => OAuthError::Refused(code),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{body_string_contains, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn client(server: &MockServer) -> OAuthClient {
        OAuthClient::new("test-client", &server.uri(), &server.uri()).unwrap()
    }

    fn device_code(expires_in: u64) -> DeviceCode {
        DeviceCode {
            device_code: SecretString::from("device-secret"),
            user_code: "WDJB-MJHT".into(),
            verification_uri: "https://github.com/login/device".into(),
            expires_in,
            interval: 0,
        }
    }

    fn approved() -> serde_json::Value {
        json!({
            "access_token": "gho_new",
            "token_type": "bearer",
            "scope": "repo,read:org",
            "expires_in": 28800,
            "refresh_token": "ghr_new",
            "refresh_token_expires_in": 15897600,
        })
    }

    /// Queue one reply from the token endpoint. Replies are served in the
    /// order they're queued, and the last one can be left to repeat.
    async fn queue_token_reply(server: &MockServer, reply: ResponseTemplate, times: u64) {
        Mock::given(method("POST"))
            .and(path("/login/oauth/access_token"))
            .respond_with(reply)
            .up_to_n_times(times)
            .expect(times)
            .mount(server)
            .await;
    }

    fn ok(body: serde_json::Value) -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_json(body)
    }

    #[tokio::test]
    async fn requesting_a_code_sends_the_client_id_and_scopes() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/login/device/code"))
            .and(header("accept", "application/json"))
            .and(body_string_contains("client_id=test-client"))
            .and(body_string_contains("scope=repo+read%3Aorg+offline_access"))
            .respond_with(ok(json!({
                "device_code": "device-secret",
                "user_code": "WDJB-MJHT",
                "verification_uri": "https://github.com/login/device",
                "expires_in": 900,
                "interval": 5,
            })))
            .mount(&server)
            .await;

        let code = client(&server).request_device_code().await.unwrap();

        assert_eq!(code.user_code, "WDJB-MJHT");
        assert_eq!(code.verification_uri, "https://github.com/login/device");
    }

    #[tokio::test]
    async fn waiting_keeps_polling_while_pending_then_returns_the_grant() {
        let server = MockServer::start().await;
        queue_token_reply(&server, ok(json!({ "error": "authorization_pending" })), 2).await;
        queue_token_reply(&server, ok(approved()), 1).await;

        let grant = client(&server)
            .wait_for_approval(&device_code(60))
            .await
            .unwrap();

        assert_eq!(grant.credential.access_token.expose_secret(), "gho_new");
        let refresh = grant.credential.refresh_token.as_ref().unwrap();
        assert_eq!(refresh.expose_secret(), "ghr_new");
        assert_eq!(grant.scopes, vec!["repo", "read:org"]);
    }

    #[tokio::test]
    async fn a_grant_without_a_refresh_token_is_accepted() {
        let server = MockServer::start().await;
        let reply = json!({ "access_token": "gho_new", "scope": "repo,read:org" });
        queue_token_reply(&server, ok(reply), 1).await;

        let grant = client(&server)
            .wait_for_approval(&device_code(60))
            .await
            .unwrap();

        assert!(grant.credential.refresh_token.is_none());
    }

    #[tokio::test]
    async fn waiting_slows_down_when_asked() {
        let server = MockServer::start().await;
        let slow_down = json!({ "error": "slow_down", "interval": 1 });
        queue_token_reply(&server, ok(slow_down), 1).await;
        queue_token_reply(&server, ok(approved()), 1).await;

        let started = std::time::Instant::now();
        client(&server)
            .wait_for_approval(&device_code(60))
            .await
            .unwrap();

        assert!(started.elapsed() >= Duration::from_secs(1));
    }

    #[tokio::test]
    async fn waiting_survives_an_outage() {
        let server = MockServer::start().await;
        queue_token_reply(&server, ResponseTemplate::new(502), 1).await;
        let html = ResponseTemplate::new(200).set_body_string("<html>proxy</html>");
        queue_token_reply(&server, html, 1).await;
        queue_token_reply(&server, ok(approved()), 1).await;

        let grant = client(&server).wait_for_approval(&device_code(60)).await;

        assert!(grant.is_ok(), "got {grant:?}");
    }

    #[tokio::test]
    async fn waiting_gives_up_when_the_code_runs_out() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ok(json!({ "error": "authorization_pending" })))
            .mount(&server)
            .await;

        let result = client(&server).wait_for_approval(&device_code(1)).await;

        assert!(matches!(result, Err(OAuthError::CodeExpired)));
    }

    #[tokio::test]
    async fn an_absurd_interval_ends_the_wait_instead_of_overflowing() {
        let server = MockServer::start().await;
        let slow_down = json!({ "error": "slow_down", "interval": u64::MAX });
        queue_token_reply(&server, ok(slow_down), 1).await;

        let result = client(&server)
            .wait_for_approval(&device_code(u64::MAX))
            .await;

        assert!(matches!(result, Err(OAuthError::CodeExpired)));
    }

    #[tokio::test]
    async fn refusals_map_to_distinct_errors() {
        type Check = fn(&OAuthError) -> bool;
        let cases: [(u16, &str, Check); 6] = [
            (200, "access_denied", |e| matches!(e, OAuthError::Declined)),
            (200, "expired_token", |e| {
                matches!(e, OAuthError::CodeExpired)
            }),
            (200, "device_flow_disabled", |e| {
                matches!(e, OAuthError::DeviceFlowDisabled)
            }),
            (200, "incorrect_client_credentials", |e| {
                matches!(e, OAuthError::UnknownClient)
            }),
            // What GitHub sends for a client ID it has never seen.
            (404, "Not Found", |e| matches!(e, OAuthError::UnknownClient)),
            (
                200,
                "unverified_user_email",
                |e| matches!(e, OAuthError::Refused(code) if code == "unverified_user_email"),
            ),
        ];

        for (status, code, matches_expected) in cases {
            let server = MockServer::start().await;
            let reply = ResponseTemplate::new(status).set_body_json(json!({ "error": code }));
            queue_token_reply(&server, reply, 1).await;

            let err = client(&server)
                .wait_for_approval(&device_code(60))
                .await
                .unwrap_err();

            assert!(matches_expected(&err), "{code} mapped to {err:?}");
        }
    }

    #[tokio::test]
    async fn refreshing_sends_the_refresh_token_and_returns_the_new_pair() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/login/oauth/access_token"))
            .and(body_string_contains("client_id=test-client"))
            .and(body_string_contains("grant_type=refresh_token"))
            .and(body_string_contains("refresh_token=ghr_old"))
            .respond_with(ok(approved()))
            .mount(&server)
            .await;

        let renewed = client(&server)
            .refresh(&SecretString::from("ghr_old"))
            .await
            .unwrap();

        assert_eq!(renewed.access_token.expose_secret(), "gho_new");
        assert_eq!(renewed.refresh_token.unwrap().expose_secret(), "ghr_new");
    }

    #[tokio::test]
    async fn fetch_login_reads_the_token_owner_and_picture() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/user"))
            .and(header("authorization", "Bearer gho_new"))
            .respond_with(ok(json!({
                "login": "ada",
                "avatar_url": "https://example.test/ada.png",
                "id": 1,
            })))
            .mount(&server)
            .await;

        let user = client(&server)
            .fetch_login(&SecretString::from("gho_new"))
            .await
            .unwrap();

        assert_eq!(user.login, "ada");
        assert_eq!(
            user.avatar_url.as_deref(),
            Some("https://example.test/ada.png")
        );
    }

    #[tokio::test]
    async fn fetch_login_allows_a_user_without_a_picture() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/user"))
            .respond_with(ok(json!({ "login": "ada" })))
            .mount(&server)
            .await;

        let user = client(&server)
            .fetch_login(&SecretString::from("gho_new"))
            .await
            .unwrap();

        assert_eq!(user.avatar_url, None);
    }

    #[tokio::test]
    async fn an_unreachable_server_is_reported_as_unreachable() {
        let offline =
            OAuthClient::new("test-client", "http://127.0.0.1:1", "http://127.0.0.1:1").unwrap();

        let err = offline.request_device_code().await.unwrap_err();

        assert!(matches!(err, OAuthError::Unreachable(_)), "got {err:?}");
    }

    #[test]
    fn missing_scopes_lists_only_what_was_not_granted() {
        let grant = |scopes: &[&str]| Grant {
            credential: Credential::decode(SecretString::from("gho_new")),
            scopes: scopes.iter().map(|s| (*s).to_string()).collect(),
        };

        assert!(
            grant(&["read:org", "repo", "offline_access"])
                .missing_scopes()
                .is_empty()
        );
        assert_eq!(grant(&["repo"]).missing_scopes(), vec!["read:org"]);
        assert_eq!(grant(&[]).missing_scopes(), vec!["repo", "read:org"]);
    }

    #[test]
    fn access_url_points_at_this_app() {
        let client = OAuthClient::new("test-client", WEB_URL, API_URL).unwrap();

        assert_eq!(
            client.access_url(),
            "https://github.com/settings/connections/applications/test-client"
        );
    }
}

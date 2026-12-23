//! Shared HTTP client for the GraphQL and REST surfaces.
//!
//! One `GitHubClient` per account. The struct holds a `reqwest::Client`, the
//! account context, the rate-limit budget, and an ETag store; it does **not**
//! hold the token (auth headers are injected per-request via the
//! [`TokenSource`] trait, so a leaked client never carries the secret).

use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use http::HeaderMap;
use reqwest::header::{HeaderName, HeaderValue, ACCEPT, AUTHORIZATION, USER_AGENT};
use reqwest::{Method, RequestBuilder, Response, StatusCode};
use secrecy::{ExposeSecret, SecretString};
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};
use url::Url;

use crate::github::auth::{AccountHandle, TokenSource};
use crate::github::error::{GitHubError, GraphqlError};
use crate::github::etag::{graphql_key, rest_key, EtagEntry, EtagStore, InMemoryEtagStore};
use crate::github::rate_limit::RateBudget;

/// Default `User-Agent` sent with every request.
pub(crate) const DEFAULT_USER_AGENT: &str = concat!("PRism/", env!("CARGO_PKG_VERSION"));

/// Result of a conditional GET.
#[derive(Debug)]
pub enum Conditional<T> {
    /// Upstream returned 304 — the cached copy is still valid.
    NotModified,
    /// Upstream returned 200 (or another success) — fresh body, the new ETag
    /// if the server provided one, and the response headers (needed for
    /// `Link`-driven pagination on REST list endpoints, per RFC 5988).
    Modified {
        body: T,
        etag: Option<String>,
        headers: HeaderMap,
    },
}

impl<T> Conditional<T> {
    pub fn is_modified(&self) -> bool {
        matches!(self, Conditional::Modified { .. })
    }
}

/// Extract the URL targeted by `rel="next"` from an RFC 5988 `Link` header,
/// if present. Returns `None` when the header is missing or has no `next` rel.
pub fn parse_next_link(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get(http::header::LINK)?.to_str().ok()?;
    for entry in raw.split(',') {
        let entry = entry.trim();
        let is_next = entry
            .split(';')
            .skip(1)
            .map(str::trim)
            .any(|p| p == "rel=\"next\"" || p == "rel=next");
        if !is_next {
            continue;
        }
        let start = entry.find('<')?;
        let end = entry[start + 1..].find('>')?;
        return Some(entry[start + 1..start + 1 + end].to_string());
    }
    None
}

/// Per-account HTTP entrypoint. Cheap to clone (everything inside is `Arc`).
pub struct GitHubClient {
    inner: reqwest::Client,
    account: AccountHandle,
    token_source: Arc<dyn TokenSource>,
    rate: Arc<RateBudget>,
    etags: Arc<dyn EtagStore>,
    base_rest_url: Url,
    base_graphql_url: Url,
}

impl std::fmt::Debug for GitHubClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GitHubClient")
            .field("account", &self.account)
            .field("base_rest_url", &self.base_rest_url.as_str())
            .field("base_graphql_url", &self.base_graphql_url.as_str())
            .finish_non_exhaustive()
    }
}

impl GitHubClient {
    pub fn builder() -> GitHubClientBuilder {
        GitHubClientBuilder::default()
    }

    pub fn account(&self) -> &AccountHandle {
        &self.account
    }

    pub fn rate(&self) -> &RateBudget {
        &self.rate
    }

    pub fn etags(&self) -> &Arc<dyn EtagStore> {
        &self.etags
    }

    /// Conditional GET against the REST surface.
    ///
    /// Sends `If-None-Match` if we have a stored ETag for `path`. A 304 response
    /// resolves to [`Conditional::NotModified`] without reading a body; a 200
    /// stores the new ETag (if any) and resolves to [`Conditional::Modified`].
    pub async fn get_conditional(&self, path: &str) -> Result<Conditional<Bytes>, GitHubError> {
        let url = self.base_rest_url.join(path.trim_start_matches('/'))?;
        let key = rest_key(self.account.id, "GET", path);
        let cached = self.etags.get(&key);

        let mut req = self
            .inner
            .request(Method::GET, url)
            .header(ACCEPT, "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(entry) = cached.as_ref() {
            req = req.header(http::header::IF_NONE_MATCH, entry.etag.as_str());
        }

        let response = self.send(req).await?;
        match response.status() {
            StatusCode::NOT_MODIFIED => Ok(Conditional::NotModified),
            s if s.is_success() => {
                let etag = extract_etag(response.headers());
                let headers = response.headers().clone();
                let body = response.bytes().await?;
                if let Some(etag) = etag.clone() {
                    let entry = EtagEntry::new(etag).with_body_sha256(sha256(&body));
                    self.etags.put(&key, entry);
                }
                Ok(Conditional::Modified {
                    body,
                    etag,
                    headers,
                })
            }
            _ => Err(map_error_status(response).await),
        }
    }

    /// POST a GraphQL query and deserialise the `data` payload into `T`.
    ///
    /// Errors in the GraphQL response's `errors` array surface as
    /// [`GitHubError::Graphql`] even if the HTTP status is 200. The exception
    /// is a field the account can't read: it comes back `null`, so `T` has to
    /// allow for that wherever GitHub may withhold something.
    pub async fn post_graphql<T>(
        &self,
        query: &str,
        vars: serde_json::Value,
    ) -> Result<T, GitHubError>
    where
        T: DeserializeOwned,
    {
        let (data, _body) = self.post_graphql_with_raw(query, vars).await?;
        Ok(data)
    }

    /// Variant of [`post_graphql`] that returns the raw response bytes alongside
    /// the parsed payload. The body-hash cache (issue #234) uses these bytes as
    /// the canonical "did the upstream answer change since last poll" signal
    /// before deciding whether to run the per-node DB writes.
    pub async fn post_graphql_with_raw<T>(
        &self,
        query: &str,
        vars: serde_json::Value,
    ) -> Result<(T, Bytes), GitHubError>
    where
        T: DeserializeOwned,
    {
        let payload = serde_json::json!({
            "query": query,
            "variables": vars,
        });

        let req = self
            .inner
            .request(Method::POST, self.base_graphql_url.clone())
            .header(ACCEPT, "application/json")
            .json(&payload);

        let response = self.send(req).await?;
        if !response.status().is_success() {
            return Err(map_error_status(response).await);
        }

        let body = response.bytes().await?;
        let envelope: GraphqlEnvelope<T> = serde_json::from_slice(&body)?;
        let errors = envelope.errors.unwrap_or_default();
        if !errors.iter().all(GraphqlError::is_unreadable_field) {
            return Err(GitHubError::Graphql(errors));
        }
        let Some(data) = envelope.data else {
            return Err(GitHubError::Graphql(if errors.is_empty() {
                vec![GraphqlError {
                    message: "graphql response had neither data nor errors".to_string(),
                    path: None,
                    kind: None,
                }]
            } else {
                errors
            }));
        };
        if let Some(first) = errors.first() {
            tracing::warn!(
                account_id = self.account.id,
                withheld = errors.len(),
                reason = %first.message,
                "github left out part of a response this account can't read"
            );
        }
        Ok((data, body))
    }

    /// Cache the body of a GraphQL response keyed by `query_hash`.
    ///
    /// The GraphQL endpoint doesn't honour `If-None-Match`; the worker uses
    /// this as a "did the canonical query body change since last poll" check.
    pub fn cache_graphql_body(&self, query_hash: &str, body: &[u8]) {
        let key = graphql_key(self.account.id, query_hash);
        let entry =
            EtagEntry::new(format!("sha256:{}", hex(sha256(body)))).with_body_sha256(sha256(body));
        self.etags.put(&key, entry);
    }

    /// Look up the previously-cached GraphQL response metadata.
    pub fn graphql_cache_entry(&self, query_hash: &str) -> Option<EtagEntry> {
        self.etags.get(&graphql_key(self.account.id, query_hash))
    }

    /// Compare `body` against the cached SHA for `query_hash`. Writes the new
    /// hash back on miss. Returns `true` when the body is byte-identical to
    /// the previous cycle's response (a 304-equivalent skip per ADR 0004).
    pub fn graphql_body_unchanged(&self, query_hash: &str, body: &[u8]) -> bool {
        let new_sha = sha256(body);
        let matched = self
            .graphql_cache_entry(query_hash)
            .and_then(|e| e.body_sha256)
            .is_some_and(|prev| prev == new_sha);
        if !matched {
            self.cache_graphql_body(query_hash, body);
        }
        matched
    }

    /// Send a request with the account's token, renewing the token and trying
    /// once more if GitHub rejects it.
    async fn send(&self, req: RequestBuilder) -> Result<Response, GitHubError> {
        let token = self.token_source.token(&self.account)?;
        let retry = req.try_clone();
        let mut response = authorise(req, &token)?.send().await?;

        if response.status() == StatusCode::UNAUTHORIZED {
            let renewed = Arc::clone(&self.token_source)
                .renew(&self.account, token)
                .await?;
            if let (Some(retry), Some(renewed)) = (retry, renewed) {
                response = authorise(retry, &renewed)?.send().await?;
            }
        }

        self.rate.update_from_headers(response.headers());
        Ok(response)
    }
}

fn authorise(req: RequestBuilder, token: &SecretString) -> Result<RequestBuilder, GitHubError> {
    let mut value = HeaderValue::from_str(&format!("Bearer {}", token.expose_secret()))
        .map_err(|e| GitHubError::InvalidHeader(e.to_string()))?;
    value.set_sensitive(true);
    Ok(req.header(AUTHORIZATION, value))
}

/// GraphQL response envelope. `data` is generic so callers pick the shape.
#[derive(Debug, serde::Deserialize)]
struct GraphqlEnvelope<T> {
    #[serde(default = "default_none::<T>")]
    data: Option<T>,
    #[serde(default)]
    errors: Option<Vec<GraphqlError>>,
}

fn default_none<T>() -> Option<T> {
    None
}

async fn map_error_status(response: Response) -> GitHubError {
    let retry_after = parse_retry_after(response.headers());
    match response.status() {
        StatusCode::UNAUTHORIZED => GitHubError::Unauthorized,
        StatusCode::NOT_FOUND => GitHubError::NotFound,
        StatusCode::TOO_MANY_REQUESTS => GitHubError::RateLimited { retry_after },
        StatusCode::FORBIDDEN => {
            if is_rate_limit(response).await {
                GitHubError::RateLimited { retry_after }
            } else {
                GitHubError::Forbidden
            }
        }
        s => GitHubError::Server { status: s.as_u16() },
    }
}

/// Tell a rate limit from a refusal, since GitHub answers both with a 403.
/// Most limits show in the headers; some secondary limits only say so in the
/// message.
async fn is_rate_limit(response: Response) -> bool {
    let headers = response.headers();
    if headers.contains_key("retry-after")
        || headers
            .get("x-ratelimit-remaining")
            .is_some_and(|remaining| remaining == "0")
    {
        return true;
    }
    let message = response.text().await.unwrap_or_default();
    message.to_ascii_lowercase().contains("rate limit")
}

/// Parse the `Retry-After` header (RFC 9110 §10.2.3, formerly RFC 7231
/// §7.1.3). The value is either:
///
///   - `delta-seconds`: a non-negative integer count of seconds, or
///   - `HTTP-date`: an IMF-fixdate timestamp (`Sun, 06 Nov 1994 08:49:37 GMT`),
///     plus the two obsolete RFC 850 + asctime formats accepted by the spec.
///
/// Returns `None` when the header is absent or unparseable. Secondary
/// rate-limit (abuse detection) responses use this same header for their
/// pause hint, so the GraphQL / REST surfaces don't need to peek at the body.
fn parse_retry_after(headers: &HeaderMap) -> Option<Duration> {
    let raw = headers.get("retry-after").and_then(|v| v.to_str().ok())?;
    let trimmed = raw.trim();
    if let Ok(secs) = trimmed.parse::<u64>() {
        return Some(Duration::from_secs(secs));
    }
    parse_retry_after_date(trimmed)
}

/// Parse an `HTTP-date` value and return the duration from now until then.
/// Returns `None` for unparseable input or a date already in the past.
fn parse_retry_after_date(raw: &str) -> Option<Duration> {
    use time::format_description::well_known::Rfc2822;
    use time::OffsetDateTime;

    // RFC 9110 mandates IMF-fixdate (`Sun, 06 Nov 1994 08:49:37 GMT`), which
    // is RFC 5322 / 2822 with `GMT` as the only legal timezone. `time`'s
    // RFC 2822 parser accepts this form. The two obsolete forms (RFC 850 +
    // asctime) are absent in practice from modern HTTP intermediaries and
    // GitHub itself; surfacing them would require hand-rolling parsers for
    // each. We bail rather than ship dead branches.
    let parsed = OffsetDateTime::parse(raw, &Rfc2822).ok()?;
    let now = OffsetDateTime::now_utc();
    let delta = parsed - now;
    if delta.is_negative() {
        return None;
    }
    delta.try_into().ok()
}

fn extract_etag(headers: &HeaderMap) -> Option<String> {
    headers
        .get(http::header::ETAG)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
}

pub(crate) fn sha256(bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().into()
}

pub(crate) fn hex(bytes: [u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0F) as usize] as char);
    }
    out
}

/// Fluent builder for [`GitHubClient`].
pub struct GitHubClientBuilder {
    account: Option<AccountHandle>,
    token_source: Option<Arc<dyn TokenSource>>,
    etags: Option<Arc<dyn EtagStore>>,
    rate: Option<Arc<RateBudget>>,
    user_agent: Option<String>,
    base_rest_url: Option<Url>,
    base_graphql_url: Option<Url>,
    extra_headers: Vec<(HeaderName, HeaderValue)>,
    timeout: Option<Duration>,
}

impl Default for GitHubClientBuilder {
    fn default() -> Self {
        Self {
            account: None,
            token_source: None,
            etags: None,
            rate: None,
            user_agent: None,
            base_rest_url: None,
            base_graphql_url: None,
            extra_headers: Vec::new(),
            timeout: Some(Duration::from_secs(30)),
        }
    }
}

impl GitHubClientBuilder {
    pub fn account(mut self, account: AccountHandle) -> Self {
        self.account = Some(account);
        self
    }

    pub fn token_source(mut self, source: Arc<dyn TokenSource>) -> Self {
        self.token_source = Some(source);
        self
    }

    pub fn etag_store(mut self, store: Arc<dyn EtagStore>) -> Self {
        self.etags = Some(store);
        self
    }

    pub fn rate_budget(mut self, budget: Arc<RateBudget>) -> Self {
        self.rate = Some(budget);
        self
    }

    pub fn user_agent(mut self, ua: impl Into<String>) -> Self {
        self.user_agent = Some(ua.into());
        self
    }

    pub fn base_rest_url(mut self, url: Url) -> Self {
        self.base_rest_url = Some(url);
        self
    }

    pub fn base_graphql_url(mut self, url: Url) -> Self {
        self.base_graphql_url = Some(url);
        self
    }

    pub fn timeout(mut self, t: Duration) -> Self {
        self.timeout = Some(t);
        self
    }

    pub fn build(self) -> Result<GitHubClient, GitHubError> {
        let account = self
            .account
            .ok_or_else(|| GitHubError::InvalidHeader("account is required".into()))?;
        let token_source = self
            .token_source
            .ok_or_else(|| GitHubError::InvalidHeader("token_source is required".into()))?;
        let etags: Arc<dyn EtagStore> = self
            .etags
            .unwrap_or_else(|| Arc::new(InMemoryEtagStore::new()));
        let rate = self.rate.unwrap_or_else(|| Arc::new(RateBudget::new()));
        let ua = self
            .user_agent
            .unwrap_or_else(|| DEFAULT_USER_AGENT.to_string());

        let (rest_url, graphql_url) =
            resolve_endpoints(&account.host, self.base_rest_url, self.base_graphql_url)?;

        let mut default_headers = HeaderMap::new();
        default_headers.insert(
            USER_AGENT,
            HeaderValue::from_str(&ua)
                .map_err(|e| GitHubError::InvalidHeader(format!("user-agent: {e}")))?,
        );
        for (name, value) in self.extra_headers {
            default_headers.insert(name, value);
        }

        let mut builder = reqwest::Client::builder().default_headers(default_headers);
        if let Some(t) = self.timeout {
            builder = builder.timeout(t);
        }
        let inner = builder.build().map_err(GitHubError::Network)?;

        Ok(GitHubClient {
            inner,
            account,
            token_source,
            rate,
            etags,
            base_rest_url: rest_url,
            base_graphql_url: graphql_url,
        })
    }
}

/// Derive REST + GraphQL base URLs from a host string, honouring explicit overrides.
fn resolve_endpoints(
    host: &str,
    rest_override: Option<Url>,
    graphql_override: Option<Url>,
) -> Result<(Url, Url), GitHubError> {
    let (rest, graphql) = match host {
        "github.com" => (
            Url::parse("https://api.github.com/").unwrap(),
            Url::parse("https://api.github.com/graphql").unwrap(),
        ),
        enterprise => (
            Url::parse(&format!("https://{enterprise}/api/v3/"))?,
            Url::parse(&format!("https://{enterprise}/api/graphql"))?,
        ),
    };
    Ok((
        rest_override.unwrap_or(rest),
        graphql_override.unwrap_or(graphql),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::github::auth::StaticTokenSource;

    #[test]
    fn resolve_endpoints_for_dotcom_uses_api_subdomain() {
        let (rest, gql) = resolve_endpoints("github.com", None, None).unwrap();
        assert_eq!(rest.as_str(), "https://api.github.com/");
        assert_eq!(gql.as_str(), "https://api.github.com/graphql");
    }

    #[test]
    fn resolve_endpoints_for_enterprise_uses_api_v3_path() {
        let (rest, gql) = resolve_endpoints("ghe.acme.io", None, None).unwrap();
        assert_eq!(rest.as_str(), "https://ghe.acme.io/api/v3/");
        assert_eq!(gql.as_str(), "https://ghe.acme.io/api/graphql");
    }

    #[test]
    fn resolve_endpoints_honours_overrides() {
        let rest = Url::parse("https://example.test/rest/").unwrap();
        let gql = Url::parse("https://example.test/gql").unwrap();
        let (r, g) =
            resolve_endpoints("github.com", Some(rest.clone()), Some(gql.clone())).unwrap();
        assert_eq!(r, rest);
        assert_eq!(g, gql);
    }

    #[test]
    fn builder_requires_account_and_token_source() {
        let err = GitHubClient::builder().build().unwrap_err();
        assert!(matches!(err, GitHubError::InvalidHeader(_)));

        let err = GitHubClient::builder()
            .account(AccountHandle::new(1, "github.com", "alice"))
            .build()
            .unwrap_err();
        assert!(matches!(err, GitHubError::InvalidHeader(_)));
    }

    #[test]
    fn builder_defaults_provide_etag_store_and_rate_budget() {
        let client = GitHubClient::builder()
            .account(AccountHandle::new(1, "github.com", "alice"))
            .token_source(Arc::new(StaticTokenSource::new("ghp_test")))
            .build()
            .unwrap();
        assert_eq!(client.account().id, 1);
        assert!(!client.rate().snapshot().is_observed());
    }

    #[test]
    fn parse_next_link_pulls_url_from_rel_next() {
        let mut h = HeaderMap::new();
        h.insert(
            http::header::LINK,
            HeaderValue::from_static(
                "<https://api.github.com/repos/x/y/issues/1/timeline?page=2>; rel=\"next\", \
                 <https://api.github.com/repos/x/y/issues/1/timeline?page=5>; rel=\"last\"",
            ),
        );
        assert_eq!(
            parse_next_link(&h).as_deref(),
            Some("https://api.github.com/repos/x/y/issues/1/timeline?page=2"),
        );
    }

    #[test]
    fn parse_next_link_returns_none_when_only_prev_and_first() {
        let mut h = HeaderMap::new();
        h.insert(
            http::header::LINK,
            HeaderValue::from_static(
                "<https://api.github.com/x?page=4>; rel=\"prev\", \
                 <https://api.github.com/x?page=1>; rel=\"first\"",
            ),
        );
        assert!(parse_next_link(&h).is_none());
    }

    #[test]
    fn parse_next_link_returns_none_when_header_absent() {
        let h = HeaderMap::new();
        assert!(parse_next_link(&h).is_none());
    }

    #[test]
    fn hex_roundtrips_known_bytes() {
        let h = hex([
            0xDE, 0xAD, 0xBE, 0xEF, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0,
        ]);
        assert!(h.starts_with("deadbeef"));
        assert_eq!(h.len(), 64);
    }

    fn retry_after(value: &'static str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert("retry-after", HeaderValue::from_static(value));
        h
    }

    #[test]
    fn parse_retry_after_handles_numeric_seconds() {
        let d = parse_retry_after(&retry_after("60")).expect("parsed");
        assert_eq!(d, Duration::from_secs(60));
    }

    #[test]
    fn parse_retry_after_handles_zero() {
        let d = parse_retry_after(&retry_after("0")).expect("parsed");
        assert_eq!(d, Duration::from_secs(0));
    }

    #[test]
    fn parse_retry_after_handles_http_date_in_future() {
        // A date well past wall-clock now should yield a positive duration.
        // Use 2099 so this test stays stable through any plausible CI clock.
        let d = parse_retry_after(&retry_after("Wed, 21 Oct 2099 07:28:00 GMT"))
            .expect("future date parses");
        // Without a faked clock we can't assert an exact value, only that the
        // result is plausibly far away (well over a year).
        assert!(d > Duration::from_secs(60 * 60 * 24 * 365));
    }

    #[test]
    fn parse_retry_after_returns_none_for_past_http_date() {
        let d = parse_retry_after(&retry_after("Wed, 21 Oct 1970 07:28:00 GMT"));
        assert!(d.is_none(), "past date must not produce a Duration");
    }

    #[test]
    fn parse_retry_after_returns_none_for_garbage() {
        assert!(parse_retry_after(&retry_after("not-a-date")).is_none());
    }

    #[test]
    fn parse_retry_after_returns_none_when_header_absent() {
        assert!(parse_retry_after(&HeaderMap::new()).is_none());
    }

    #[test]
    fn parse_retry_after_trims_whitespace_around_numeric_value() {
        // wiremock and various proxies normalise whitespace differently; we
        // accept either side trimmed.
        let d = parse_retry_after(&retry_after("  90  ")).expect("trimmed numeric parses");
        assert_eq!(d, Duration::from_secs(90));
    }
}

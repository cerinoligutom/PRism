//! Addresses PRism opens outside itself, and `prism://` links, which open a
//! pull request in the window when PRism knows it.

use std::future::Future;
use std::sync::{Arc, Mutex};

use prism_core::model::{CommandError, OpenPullRequest, PullRequestKey};
use prism_core::names::{valid_owner, valid_repository_name};
use tauri::{AppHandle, Runtime, Url};
use tauri_plugin_deep_link::DeepLinkExt;

use crate::desktop::Desktop;

const PRISM_SCHEME: &str = "prism";
const PRISM_HOST: &str = "pr";
const OPEN_HOST: &str = "open";

/// An address of a pull request on GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullAddress {
    pub owner: String,
    pub repo: String,
    pub number: i64,
}

impl PullAddress {
    pub fn new(owner: &str, repo: &str, number: i64) -> Option<Self> {
        (valid_owner(owner) && valid_repository_name(repo) && number > 0).then(|| Self {
            owner: owner.to_string(),
            repo: repo.to_string(),
            number,
        })
    }

    pub fn github_url(&self) -> String {
        format!(
            "https://github.com/{}/{}/pull/{}",
            self.owner, self.repo, self.number
        )
    }
}

/// What a `prism://` link points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    /// An address of a pull request on GitHub.
    PullRequest(PullAddress),
    /// The way PRism names a pull request in its own notifications on macOS and
    /// Windows.
    Open(OpenPullRequest),
    Other,
}

pub fn parse(raw: &str) -> Link {
    let Ok(url) = Url::parse(raw) else {
        return Link::Other;
    };
    if url.scheme() != PRISM_SCHEME
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return Link::Other;
    }
    match url.host_str() {
        Some(host) if host.eq_ignore_ascii_case(PRISM_HOST) => parse_pull_request(&url),
        Some(host) if host.eq_ignore_ascii_case(OPEN_HOST) => parse_open(&url),
        _ => Link::Other,
    }
}

fn parse_pull_request(url: &Url) -> Link {
    let Some(segments) = url.path_segments() else {
        return Link::Other;
    };
    let mut parts: Vec<&str> = segments.collect();
    if parts.last() == Some(&"") {
        parts.pop();
    }
    if parts.len() != 3 {
        return Link::Other;
    }
    let Some(number) = valid_number(parts[2]) else {
        return Link::Other;
    };
    match PullAddress::new(parts[0], parts[1], number) {
        Some(address) => Link::PullRequest(address),
        None => Link::Other,
    }
}

fn parse_open(url: &Url) -> Link {
    if !matches!(url.path(), "" | "/") {
        return Link::Other;
    }
    let Some(account) = query_value(url, "account").and_then(|raw| valid_number(&raw)) else {
        return Link::Other;
    };
    let Some(pull_request) = query_value(url, "pull_request").filter(|id| !id.is_empty()) else {
        return Link::Other;
    };
    let ask = query_value(url, "ask").filter(|ask| !ask.is_empty());
    Link::Open(OpenPullRequest {
        pull_request: PullRequestKey {
            account_id: account,
            id: pull_request,
        },
        ask,
    })
}

fn query_value(url: &Url, name: &str) -> Option<String> {
    url.query_pairs()
        .find(|(key, _)| key.as_ref() == name)
        .map(|(_, value)| value.into_owned())
}

fn valid_number(raw: &str) -> Option<i64> {
    if raw.is_empty() || !raw.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let number: i64 = raw.parse().ok()?;
    (number > 0).then_some(number)
}

/// The link a notification carries on macOS and Windows. `None` only brings
/// PRism forward.
#[cfg(any(target_os = "macos", target_os = "windows", test))]
pub(crate) fn open_link(opens: Option<&OpenPullRequest>) -> String {
    const OPEN: &str = "prism://open";
    let Ok(mut url) = Url::parse(OPEN) else {
        return OPEN.to_string();
    };
    if let Some(request) = opens {
        let mut query = url.query_pairs_mut();
        query.append_pair("account", &request.pull_request.account_id.to_string());
        query.append_pair("pull_request", &request.pull_request.id);
        if let Some(ask) = request.ask.as_deref().filter(|ask| !ask.is_empty()) {
            query.append_pair("ask", ask);
        }
    }
    url.to_string()
}

/// What following a link should do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    PullRequest(OpenPullRequest),
    Github(String),
    Front,
}

pub async fn resolve<F, Fut>(raw: &str, find: F) -> Target
where
    F: FnOnce(String, String, i64) -> Fut,
    Fut: Future<Output = Option<PullRequestKey>>,
{
    match parse(raw) {
        Link::PullRequest(address) => {
            let github_url = address.github_url();
            let found = find(address.owner, address.repo, address.number).await;
            match found {
                Some(pull_request) => Target::PullRequest(OpenPullRequest {
                    pull_request,
                    ask: None,
                }),
                None => Target::Github(github_url),
            }
        }
        Link::Open(request) => Target::PullRequest(request),
        Link::Other => Target::Front,
    }
}

async fn handle<R, F, Fut>(raw: String, find: F, desktop: Arc<Desktop<R>>)
where
    R: Runtime,
    F: FnOnce(String, String, i64) -> Fut,
    Fut: Future<Output = Option<PullRequestKey>>,
{
    match resolve(&raw, find).await {
        Target::Front => desktop.open(None),
        Target::PullRequest(request) => desktop.open(Some(request)),
        Target::Github(address) => {
            if let Err(err) = open(address).await {
                tracing::warn!(error = ?err, "couldn't open a pull request link on GitHub");
            }
        }
    }
}

fn dispatch<R, F, Fut>(raw: String, find: Arc<F>, desktop: Arc<Desktop<R>>)
where
    R: Runtime,
    F: Fn(String, String, i64) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Option<PullRequestKey>> + Send + 'static,
{
    tauri::async_runtime::spawn(async move {
        handle(
            raw,
            move |owner, repo, number| find(owner, repo, number),
            desktop,
        )
        .await;
    });
}

/// Starts handling `prism://` links. The link that started the app is read
/// from `get_current`, because the plugin's first `deep-link://new-url` event
/// can be emitted before this listener exists on every platform. Later links
/// arrive through `on_open_url`.
pub fn listen<R, F, Fut>(app: &AppHandle<R>, desktop: Arc<Desktop<R>>, find: F)
where
    R: Runtime,
    F: Fn(String, String, i64) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Option<PullRequestKey>> + Send + 'static,
{
    struct Startup {
        accepting_events: bool,
        from_events: Vec<String>,
    }

    let find = Arc::new(find);
    let find_for_event = Arc::clone(&find);
    let desktop_for_event = Arc::clone(&desktop);
    let startup = Arc::new(Mutex::new(Startup {
        accepting_events: true,
        from_events: Vec::new(),
    }));
    let startup_for_event = Arc::clone(&startup);
    let _ = app.deep_link().on_open_url(move |event| {
        for url in event.urls() {
            let raw = url.to_string();
            let mut startup = startup_for_event
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if startup.accepting_events {
                startup.from_events.push(raw.clone());
            }
            drop(startup);
            dispatch(
                raw,
                Arc::clone(&find_for_event),
                Arc::clone(&desktop_for_event),
            );
        }
    });
    let initial = app
        .deep_link()
        .get_current()
        .ok()
        .flatten()
        .unwrap_or_default();
    let mut startup = startup
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    for url in initial {
        let raw = url.to_string();
        if !startup.from_events.iter().any(|seen| seen == &raw) {
            dispatch(raw, Arc::clone(&find), Arc::clone(&desktop));
        }
    }
    startup.accepting_events = false;
    startup.from_events.clear();
}

fn checked_url(raw: &str) -> Result<Url, CommandError> {
    let url = Url::parse(raw).map_err(|_| {
        tracing::warn!("refusing to open an address PRism can't read");
        CommandError::Internal
    })?;
    if !matches!(url.scheme(), "http" | "https" | "mailto") {
        tracing::warn!(
            scheme = url.scheme(),
            "refusing to open a link with an unsupported scheme"
        );
        return Err(CommandError::Internal);
    }
    Ok(url)
}

fn open_blocking(raw: &str) -> Result<(), CommandError> {
    let url = checked_url(raw)?;
    tauri_plugin_opener::open_url(url.as_str(), None::<&str>).map_err(|err| {
        tracing::warn!(%err, "couldn't open a link outside PRism");
        CommandError::Internal
    })
}

/// Opens an address outside PRism on a blocking thread.
pub async fn open(raw: String) -> Result<(), CommandError> {
    match tauri::async_runtime::spawn_blocking(move || open_blocking(&raw)).await {
        Ok(result) => result,
        Err(err) => {
            tracing::warn!(%err, "opening a link failed to run");
            Err(CommandError::Internal)
        }
    }
}

#[tauri::command]
pub async fn open_url(url: String) -> Result<(), CommandError> {
    open(url).await
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use prism_core::model::PullRequestKey;
    use prism_core::outlet::Notice;
    use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
    use tauri::{Emitter, Listener};

    use super::*;
    use crate::desktop::OPEN_PULL_REQUEST;
    use crate::notifications::Notifier;
    use crate::tray::NoTray;
    use crate::window::InitialShow;

    struct NoopNotifier;

    impl Notifier for NoopNotifier {
        fn show(&self, _notice: &Notice) {}
    }

    fn key(id: &str) -> PullRequestKey {
        PullRequestKey {
            account_id: 1,
            id: id.into(),
        }
    }

    fn open_request(ask: Option<&str>) -> OpenPullRequest {
        OpenPullRequest {
            pull_request: key("PR_kwDOA"),
            ask: ask.map(str::to_string),
        }
    }

    #[test]
    fn a_link_with_an_optional_trailing_slash_parses() {
        for raw in [
            "prism://pr/acme/web/12",
            "prism://pr/acme/web/12/",
            "prism://pr/acme/web/12?tab=files",
            "PRISM://PR/acme/web/12/?tab=files#top",
        ] {
            assert_eq!(
                parse(raw),
                Link::PullRequest(PullAddress {
                    owner: "acme".into(),
                    repo: "web".into(),
                    number: 12,
                }),
                "{raw}"
            );
        }
    }

    #[test]
    fn anything_else_after_the_scheme_is_not_a_pull_request() {
        for raw in [
            "prism://pr",
            "prism://pr/",
            "prism://pr/acme/web",
            "prism://pr/acme/web/12/extra",
            "prism://pr/acme/web/12//",
            "prism://other/acme/web/12",
            "prism://user@pr/acme/web/12",
            "prism://pr:443/acme/web/12",
            "prism:pr/acme/web/12",
            "https://github.com/acme/web/pull/12",
            "not a link",
        ] {
            assert_eq!(parse(raw), Link::Other, "{raw}");
        }
    }

    #[test]
    fn numbers_must_be_positive_decimal_integers() {
        for raw in [
            "prism://pr/acme/web/0",
            "prism://pr/acme/web/-1",
            "prism://pr/acme/web/+1",
            "prism://pr/acme/web/1a",
            "prism://pr/acme/web/999999999999999999999999",
        ] {
            assert_eq!(parse(raw), Link::Other, "{raw}");
        }
    }

    #[test]
    fn what_a_notification_link_writes_is_what_it_reads() {
        let with_ask = open_request(Some("stream:PRR_kwDOA="));
        assert_eq!(
            open_link(Some(&with_ask)),
            "prism://open?account=1&pull_request=PR_kwDOA&ask=stream%3APRR_kwDOA%3D"
        );
        assert_eq!(parse(&open_link(Some(&with_ask))), Link::Open(with_ask));

        let without_ask = open_request(None);
        assert_eq!(
            open_link(Some(&without_ask)),
            "prism://open?account=1&pull_request=PR_kwDOA"
        );
        assert_eq!(
            parse(&open_link(Some(&without_ask))),
            Link::Open(without_ask)
        );

        assert_eq!(open_link(None), "prism://open");
        assert_eq!(parse("prism://open"), Link::Other);
    }

    #[test]
    fn open_links_need_an_account_and_a_pull_request() {
        for raw in [
            "prism://open",
            "prism://open?pull_request=PR_kwDOA",
            "prism://open?account=1",
            "prism://open?account=0&pull_request=PR_kwDOA",
            "prism://open?account=x&pull_request=PR_kwDOA",
            "prism://open?account=1&pull_request=",
            "prism://user@open?account=1&pull_request=PR_kwDOA",
            "prism://user:secret@open?account=1&pull_request=PR_kwDOA",
            "prism://open:443?account=1&pull_request=PR_kwDOA",
            "prism://open/extra?account=1&pull_request=PR_kwDOA",
        ] {
            assert_eq!(parse(raw), Link::Other, "{raw}");
        }
    }

    #[test]
    fn an_open_link_may_have_a_slash_before_its_query() {
        let raw = "prism://open/?account=1&pull_request=PR_kwDOA&ask=stream%3APRR_kwDOA%3D";
        assert_eq!(
            parse(raw),
            Link::Open(open_request(Some("stream:PRR_kwDOA=")))
        );
    }

    #[test]
    fn owners_follow_github_logins() {
        for owner in [
            "acme",
            "ada_acme",
            "-old-",
            "two--hyphens",
            "acme-web",
            "a1",
            "A-Z",
            "a",
        ] {
            assert!(
                PullAddress::new(owner, "web", 1).is_some(),
                "should accept {owner}"
            );
        }
        for owner in ["", "acme.web", "acme web", "acme/web", "acme\u{e9}"] {
            assert!(
                PullAddress::new(owner, "web", 1).is_none(),
                "should reject {owner}"
            );
        }
        assert!(PullAddress::new(&"a".repeat(101), "web", 1).is_none());
        assert!(PullAddress::new(&"a".repeat(100), "web", 1).is_some());
    }

    #[test]
    fn repositories_follow_github_names() {
        for repo in [
            "web",
            "my_repo-2",
            "A1",
            "-old-",
            "a--b",
            ".github",
            "web.js",
            "node-v0.x-archive",
        ] {
            assert!(
                PullAddress::new("acme", repo, 1).is_some(),
                "should accept {repo}"
            );
        }
        for repo in ["", ".", "..", "web app", "web/app", "web$"] {
            assert!(
                PullAddress::new("acme", repo, 1).is_none(),
                "should reject {repo}"
            );
        }
        assert!(PullAddress::new("acme", &"r".repeat(101), 1).is_none());
        assert!(PullAddress::new("acme", &"r".repeat(100), 1).is_some());
    }

    #[test]
    fn addresses_are_built_after_checking() {
        let address = PullAddress::new("ada_acme", "web.js", 482).unwrap();
        assert_eq!(
            address.github_url(),
            "https://github.com/ada_acme/web.js/pull/482"
        );
    }

    #[tokio::test]
    async fn following_a_link_opens_the_pull_request_when_prism_has_it() {
        let target = resolve("prism://pr/acme/web/12", |owner, repo, number| {
            let found = (owner == "acme" && repo == "web" && number == 12).then(|| key("PR_1"));
            std::future::ready(found)
        })
        .await;

        assert_eq!(
            target,
            Target::PullRequest(OpenPullRequest {
                pull_request: key("PR_1"),
                ask: None,
            })
        );
    }

    #[tokio::test]
    async fn following_a_link_prism_does_not_have_opens_its_github_page() {
        let target = resolve("prism://pr/acme/web/12?x=1", |_, _, _| {
            std::future::ready(None)
        })
        .await;

        assert_eq!(
            target,
            Target::Github("https://github.com/acme/web/pull/12".into())
        );
    }

    #[tokio::test]
    async fn a_link_that_is_not_a_pull_request_never_looks_one_up() {
        let target = resolve(
            "prism://elsewhere",
            |_, _, _| -> std::future::Ready<Option<PullRequestKey>> {
                panic!("nothing should be looked up");
            },
        )
        .await;

        assert_eq!(target, Target::Front);
    }

    #[tokio::test]
    async fn an_open_link_opens_its_request_without_looking_anything_up() {
        let request = open_request(Some("stream:PRR_kwDOA="));
        let target = resolve(
            &open_link(Some(&request)),
            |_, _, _| -> std::future::Ready<Option<PullRequestKey>> {
                panic!("nothing should be looked up");
            },
        )
        .await;

        assert_eq!(target, Target::PullRequest(request));
    }

    #[test]
    fn only_web_and_mail_addresses_open_outside_prism() {
        for allowed in [
            "https://github.com/acme/web/pull/1",
            "http://example.test/",
            "mailto:ada@example.test",
        ] {
            assert!(checked_url(allowed).is_ok(), "{allowed}");
        }
        for refused in [
            "javascript:alert(1)",
            "file:///etc/hosts",
            "ftp://example.test/",
            "prism://pr/acme/web/1",
            "not a link",
        ] {
            assert_eq!(
                checked_url(refused),
                Err(CommandError::Internal),
                "{refused}"
            );
        }
    }

    #[test]
    fn refusing_an_address_happens_before_the_browser_is_asked() {
        assert_eq!(
            open_blocking("file:///etc/hosts"),
            Err(CommandError::Internal)
        );
    }

    #[test]
    fn links_received_while_running_open_their_pull_request() {
        let app = mock_builder()
            .plugin(tauri_plugin_deep_link::init())
            .build(mock_context(noop_assets()))
            .unwrap();
        let desktop = Arc::new(Desktop::<MockRuntime>::new(
            app.handle().clone(),
            Arc::new(NoopNotifier),
            Arc::new(NoTray),
            Arc::new(InitialShow::new()),
        ));
        assert_eq!(desktop.page_ready(), None);
        let (sender, receiver) = std::sync::mpsc::channel();
        app.listen(OPEN_PULL_REQUEST, move |event| {
            let payload: prism_core::model::OpenPullRequest =
                serde_json::from_str(event.payload()).unwrap();
            let _ = sender.send(payload);
        });
        listen(app.handle(), Arc::clone(&desktop), |owner, repo, number| {
            let found = (owner == "acme" && repo == "web" && number == 12).then(|| key("PR_1"));
            std::future::ready(found)
        });

        app.emit(
            "deep-link://new-url",
            vec![Url::parse("prism://pr/acme/web/12?tab=files").unwrap()],
        )
        .unwrap();

        let opened = receiver
            .recv_timeout(Duration::from_secs(2))
            .expect("the link opens its pull request");
        assert_eq!(
            opened,
            OpenPullRequest {
                pull_request: key("PR_1"),
                ask: None,
            }
        );
    }

    #[test]
    fn notification_links_received_while_running_open_their_pull_request() {
        let app = mock_builder()
            .plugin(tauri_plugin_deep_link::init())
            .build(mock_context(noop_assets()))
            .unwrap();
        let desktop = Arc::new(Desktop::<MockRuntime>::new(
            app.handle().clone(),
            Arc::new(NoopNotifier),
            Arc::new(NoTray),
            Arc::new(InitialShow::new()),
        ));
        assert_eq!(desktop.page_ready(), None);
        let (sender, receiver) = std::sync::mpsc::channel();
        app.listen(OPEN_PULL_REQUEST, move |event| {
            let payload: prism_core::model::OpenPullRequest =
                serde_json::from_str(event.payload()).unwrap();
            let _ = sender.send(payload);
        });
        listen(
            app.handle(),
            Arc::clone(&desktop),
            |_, _, _| -> std::future::Ready<Option<PullRequestKey>> {
                panic!("nothing should be looked up")
            },
        );
        let expected = open_request(Some("stream:PRR_kwDOA="));
        app.emit(
            "deep-link://new-url",
            vec![Url::parse(&open_link(Some(&expected))).unwrap()],
        )
        .unwrap();

        let opened = receiver
            .recv_timeout(Duration::from_secs(2))
            .expect("the link opens its pull request");
        assert_eq!(opened, expected);
    }
}

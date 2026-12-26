//! Desktop notifications and the `OpenPullRequest` a click hands back.

#[cfg(not(target_os = "windows"))]
use prism_core::model::OpenPullRequest;
use prism_core::outlet::Notice;
#[cfg(not(target_os = "windows"))]
use tauri::{AppHandle, Runtime};
#[cfg(not(target_os = "windows"))]
use tauri_plugin_notification::{ActionPerformed, NotificationExt};

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
pub use windows::Notifications;

/// Where a notification keeps the pull request it opens.
#[cfg(not(target_os = "windows"))]
pub(crate) const OPENS_KEY: &str = "opens";

#[cfg(not(target_os = "windows"))]
const TAP_ACTION: &str = "tap";

/// Anything that can show a notice. Production shows a system notification;
/// tests record it.
pub trait Notifier: Send + Sync {
    fn show(&self, notice: &Notice);
}

/// What a click on a notification asks PRism to do.
#[cfg(not(target_os = "windows"))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Click {
    /// The action wasn't a click on the notification itself.
    Ignore,
    /// The notification had nothing to open.
    Front,
    /// The notification pointed at a pull request.
    Open(OpenPullRequest),
}

#[cfg(not(target_os = "windows"))]
pub fn click(performed: &ActionPerformed) -> Click {
    if performed.action_id() != TAP_ACTION {
        return Click::Ignore;
    }
    let Some(value) = performed
        .notification()
        .and_then(|notification| notification.extra().get(OPENS_KEY))
    else {
        return Click::Front;
    };
    match serde_json::from_value::<OpenPullRequest>(value.clone()) {
        Ok(request) => Click::Open(request),
        Err(err) => {
            tracing::warn!(%err, "a notification carried an unreadable pull request");
            Click::Front
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub struct Notifications<R: Runtime> {
    app: AppHandle<R>,
}

#[cfg(not(target_os = "windows"))]
impl<R: Runtime> Notifications<R> {
    pub fn new(app: AppHandle<R>) -> Self {
        Self { app }
    }

    /// Reports every click on a notification through `on_click`. `None` means
    /// the notification didn't point at a pull request.
    pub fn listen_clicks(
        &self,
        on_click: impl Fn(Option<OpenPullRequest>) + Send + Sync + 'static,
    ) -> tauri_plugin_notification::Result<()> {
        self.app
            .notification()
            .on_action(move |performed| match click(performed) {
                Click::Ignore => {}
                Click::Front => on_click(None),
                Click::Open(request) => on_click(Some(request)),
            })
    }
}

#[cfg(not(target_os = "windows"))]
impl<R: Runtime> Notifier for Notifications<R> {
    fn show(&self, notice: &Notice) {
        let mut builder = self
            .app
            .notification()
            .builder()
            .title(notice.title.clone())
            .body(notice.body.clone());
        if let Some(opens) = &notice.opens {
            builder = builder.extra(OPENS_KEY, opens);
        }
        if let Err(err) = builder.show() {
            tracing::warn!(%err, "couldn't show a notification");
        }
    }
}

#[cfg(all(test, not(target_os = "windows")))]
mod tests {
    use serde_json::json;

    use super::*;

    fn performed(action_id: &str, extra: serde_json::Value) -> ActionPerformed {
        serde_json::from_value(json!({
            "actionId": action_id,
            "inputValue": null,
            "notification": { "id": 7, "title": "New reply", "extra": extra },
        }))
        .unwrap()
    }

    fn request() -> OpenPullRequest {
        OpenPullRequest {
            pull_request: prism_core::model::PullRequestKey {
                account_id: 1,
                id: "PR_1".into(),
            },
            ask: Some("ask-1".into()),
        }
    }

    #[test]
    fn a_tap_returns_the_request_its_notification_carried() {
        let click = click(&performed("tap", json!({ OPENS_KEY: request() })));

        assert_eq!(click, Click::Open(request()));
    }

    #[test]
    fn a_tap_without_a_request_brings_only_the_window() {
        assert_eq!(click(&performed("tap", json!({}))), Click::Front);
        assert_eq!(
            click(&performed("tap", json!({ OPENS_KEY: "not a request" }))),
            Click::Front
        );
    }

    #[test]
    fn a_dismissal_does_nothing() {
        assert_eq!(
            click(&performed("dismiss", json!({ OPENS_KEY: request() }))),
            Click::Ignore
        );
    }

    #[test]
    fn what_a_notification_puts_in_its_extra_is_what_a_click_reads() {
        let notice = Notice {
            title: "New comment".into(),
            body: "acme/web #1".into(),
            opens: Some(request()),
        };
        let extra = json!({ OPENS_KEY: notice.opens });
        assert_eq!(click(&performed("tap", extra)), Click::Open(request()));
    }
}

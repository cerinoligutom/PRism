//! Opens a toast's PR when the toast is clicked (ADR 0017 decision 4).
//!
//! Every toast carries its deep-link payload, and the plugin hands it back with
//! the click. The frontend's `useNotificationRouter` composable listens to
//! `notification://open-pr` and routes.

use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_notification::{ActionPerformed, NotificationExt};

const NOTIFICATION_OPEN_PR_EVENT: &str = "notification://open-pr";

/// Where a toast keeps its deep-link payload.
pub(super) const PAYLOAD_KEY: &str = "payload";

/// Have clicks on toasts open their PR. The plugin only reports clicks on
/// toasts that are shown after this.
pub fn open_pr_on_click<R: Runtime>(app: &AppHandle<R>) -> tauri_plugin_notification::Result<()> {
    let handle = app.clone();
    app.notification().on_action(move |performed| {
        if let Some(payload) = clicked_payload(performed) {
            open_pr(&handle, payload);
        }
    })
}

/// The payload of a toast that was clicked itself, as opposed to dismissed.
fn clicked_payload(performed: &ActionPerformed) -> Option<&Value> {
    if performed.action_id() != "tap" {
        return None;
    }
    performed.notification()?.extra().get(PAYLOAD_KEY)
}

fn open_pr<R: Runtime>(app: &AppHandle<R>, payload: &Value) {
    // Only ids cross this boundary, no titles or other content (issue #410).
    tracing::info!(
        target: "prism::notify",
        account_id = ?payload.get("account_id"),
        pull_request_id = ?payload.get("pull_request_id"),
        "notify: toast clicked, emitting notification://open-pr",
    );
    // macOS brings the app to the front by itself, the others don't.
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    if let Err(err) = app.emit(NOTIFICATION_OPEN_PR_EVENT, payload) {
        tracing::warn!(event = NOTIFICATION_OPEN_PR_EVENT, %err, "notify: emit failed");
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// What the plugin reports for a toast that PRism showed.
    fn performed(action_id: &str, extra: Value) -> ActionPerformed {
        serde_json::from_value(json!({
            "actionId": action_id,
            "inputValue": null,
            "notification": { "id": 7, "title": "New reply", "extra": extra },
        }))
        .unwrap()
    }

    #[test]
    fn a_click_hands_back_the_payload_of_its_toast() {
        let payload = json!({ "account_id": 1, "pull_request_id": 100 });

        let click = performed("tap", json!({ "payload": payload }));

        assert_eq!(clicked_payload(&click), Some(&payload));
    }

    #[test]
    fn a_dismissal_opens_nothing() {
        let dismissal = performed("dismiss", json!({ "payload": { "account_id": 1 } }));

        assert_eq!(clicked_payload(&dismissal), None);
    }

    #[test]
    fn a_toast_without_a_payload_opens_nothing() {
        assert_eq!(clicked_payload(&performed("tap", json!({}))), None);
    }
}

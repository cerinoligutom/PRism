//! macOS notifications through `UNUserNotificationCenter`, with a link of
//! their own as on Windows, so a click also works in Notification Centre and
//! after PRism was quit.
//!
//! macOS asks PRism's delegate whether to show a notification that comes
//! while PRism is the app in front. After its window was closed or minimised
//! it still is, and without a yes there's no banner. The yes has to come
//! within about 10 ms, on the main thread. macOS 26 often asks at once, while
//! the main thread still renews the icon's menu for the same news, and shows
//! no banner either within about 30 ms of getting the delegate. So PRism sends
//! each notification a second later.
//!
//! The click that starts PRism only reaches a delegate that's there before
//! macOS has finished starting PRism. But as soon as there is one, macOS hides
//! the number in the Dock until notifications are allowed, and PRism asks for
//! that only with its first notification. So it remembers that it has sent
//! one, and from then on hands over its delegate at the start.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, DefinedClass, define_class, msg_send};
use objc2_foundation::{NSBundle, NSDictionary, NSError, NSString, NSUUID, NSUserDefaults};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotification, UNNotificationContent,
    UNNotificationPresentationOptions, UNNotificationRequest, UNNotificationResponse,
    UNUserNotificationCenter, UNUserNotificationCenterDelegate,
};
use prism_core::model::OpenPullRequest;
use prism_core::outlet::Notice;

use super::Notifier;
use crate::links::{self, Link};

/// Where a notification keeps the link it opens.
const LINK_KEY: &str = "link";

/// Where PRism keeps that it has sent a notification. It's a fact about this
/// Mac and not a choice, so it isn't in PRism's database.
const HAS_SENT_KEY: &str = "hasSentNotification";

/// How long a notification waits. Tried on GitHub's Macs: the first one had no
/// banner up to 30 ms after macOS got the delegate and always one after 100 ms.
const PAUSE: Duration = Duration::from_secs(1);

/// What the delegate asks and tells the rest of PRism.
struct Listener {
    on_click: Box<dyn Fn(Option<OpenPullRequest>) + Send + Sync>,
    has_focus: Box<dyn Fn() -> bool + Send + Sync>,
}

define_class!(
    // SAFETY:
    // - The superclass NSObject has no subclassing requirements.
    // - `Delegate` doesn't implement `Drop`.
    #[unsafe(super(NSObject))]
    #[ivars = Listener]
    struct Delegate;

    // SAFETY: NSObject implements NSObjectProtocol.
    unsafe impl NSObjectProtocol for Delegate {}

    // SAFETY: the methods match the optional methods that
    // `UNUserNotificationCenterDelegate` declares.
    unsafe impl UNUserNotificationCenterDelegate for Delegate {
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _center: &UNUserNotificationCenter,
            _notification: &UNNotification,
            completion_handler: &DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            let has_focus = (self.ivars().has_focus)();
            completion_handler.call((presentation(has_focus),));
        }

        #[unsafe(method(
            userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:
        ))]
        fn did_receive(
            &self,
            _center: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            completion_handler: &DynBlock<dyn Fn()>,
        ) {
            // A notification of PRism's has no other actions, so it's a click.
            let content = response.notification().request().content();
            (self.ivars().on_click)(opens(&content));
            completion_handler.call(());
        }
    }
);

impl Delegate {
    fn new(listener: Listener) -> Retained<Self> {
        let this = Self::alloc().set_ivars(listener);
        // SAFETY: the superclass is NSObject and the ivars are set.
        unsafe { msg_send![super(this), init] }
    }
}

#[derive(Default)]
pub struct Notifications {
    /// Waits here until macOS gets the delegate.
    listener: Mutex<Option<Listener>>,
}

impl Notifications {
    /// Reports every click on a notification through `on_click`, also the one
    /// that started PRism, when this runs before macOS has finished starting
    /// it. `None` means the notification didn't point at a pull request.
    pub fn listen(
        &self,
        on_click: impl Fn(Option<OpenPullRequest>) + Send + Sync + 'static,
        has_focus: impl Fn() -> bool + Send + Sync + 'static,
    ) {
        *self.lock_listener() = Some(Listener {
            on_click: Box::new(on_click),
            has_focus: Box::new(has_focus),
        });
        if is_an_app() && has_sent() {
            self.connect();
        }
    }

    /// Hands macOS the delegate. Only the first call does something.
    fn connect(&self) {
        let Some(listener) = self.lock_listener().take() else {
            return;
        };
        let delegate = Delegate::new(listener);
        UNUserNotificationCenter::currentNotificationCenter()
            .setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        // macOS doesn't keep it, and asks it until PRism ends.
        std::mem::forget(delegate);
    }

    fn lock_listener(&self) -> MutexGuard<'_, Option<Listener>> {
        self.listener.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Notifier for Notifications {
    fn show(&self, notice: &Notice) {
        if !is_an_app() {
            tracing::info!("macOS only takes notifications from an app, and this PRism isn't one");
            return;
        }
        self.connect();
        // Only now, so that a Mac where connecting fails can still start PRism.
        remember_sent();
        let notice = notice.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(PAUSE).await;
            send(notice);
        });
    }
}

/// No banner while the window has the focus. `Desktop::notify` sends nothing
/// then, but the window may have got the focus during the pause. macOS still
/// files the notification in Notification Centre.
fn presentation(has_focus: bool) -> UNNotificationPresentationOptions {
    if has_focus {
        return UNNotificationPresentationOptions::empty();
    }
    UNNotificationPresentationOptions::Banner | UNNotificationPresentationOptions::List
}

/// Without a bundle, as in `tauri dev`, macOS ends a program that asks for its
/// notification centre.
fn is_an_app() -> bool {
    NSBundle::mainBundle().bundleIdentifier().is_some()
}

fn has_sent() -> bool {
    NSUserDefaults::standardUserDefaults().boolForKey(&NSString::from_str(HAS_SENT_KEY))
}

fn remember_sent() {
    NSUserDefaults::standardUserDefaults().setBool_forKey(true, &NSString::from_str(HAS_SENT_KEY));
}

/// Asks macOS for permission first, which only shows a question when nobody has
/// answered it yet. The answer doesn't matter here: while the question is open,
/// macOS says no to every other notification, but keeps it for after a yes.
fn send(notice: Notice) {
    let completion = RcBlock::new(move |_allowed: Bool, _error: *mut NSError| add(&notice));
    UNUserNotificationCenter::currentNotificationCenter()
        .requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert | UNAuthorizationOptions::Badge,
            &completion,
        );
}

fn add(notice: &Notice) {
    let identifier = NSUUID::UUID().UUIDString();
    let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
        &identifier,
        &content(notice),
        None,
    );
    let completion = RcBlock::new(|error: *mut NSError| {
        // SAFETY: macOS passes either a null pointer or a valid NSError.
        if let Some(error) = unsafe { error.as_ref() } {
            tracing::warn!(%error, "couldn't show a notification");
        }
    });
    UNUserNotificationCenter::currentNotificationCenter()
        .addNotificationRequest_withCompletionHandler(&request, Some(&completion));
}

fn content(notice: &Notice) -> Retained<UNMutableNotificationContent> {
    let content = UNMutableNotificationContent::new();
    content.setTitle(&NSString::from_str(&notice.title));
    content.setBody(&NSString::from_str(&notice.body));
    let key = NSString::from_str(LINK_KEY);
    let link = NSString::from_str(&links::open_link(notice.opens.as_ref()));
    let user_info = NSDictionary::from_slices(&[&*key], &[&*link]);
    // SAFETY: it holds only strings, which `userInfo` can have, and nobody
    // changes it.
    unsafe { content.setUserInfo(user_info.cast_unchecked::<AnyObject, AnyObject>()) };
    content
}

/// `None` for a notification of an earlier version too, which has no link.
fn opens(content: &UNNotificationContent) -> Option<OpenPullRequest> {
    let link = content
        .userInfo()
        .objectForKey(&NSString::from_str(LINK_KEY))?;
    match links::parse(&link.downcast_ref::<NSString>()?.to_string()) {
        Link::Open(request) => Some(request),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use prism_core::model::PullRequestKey;

    use super::*;

    fn notice(opens: Option<OpenPullRequest>) -> Notice {
        Notice {
            title: r#"Fix <b> & "quotes""#.into(),
            body: "ada replied in auth.rs:42 & more".into(),
            opens,
        }
    }

    fn request(ask: Option<&str>) -> OpenPullRequest {
        OpenPullRequest {
            pull_request: PullRequestKey {
                account_id: 1,
                id: "PR_kwDOA".into(),
            },
            ask: ask.map(Into::into),
        }
    }

    #[test]
    fn a_click_reads_the_pull_request_that_its_notification_carries() {
        for carried in [
            Some(request(Some("stream:PRR_kwDOA="))),
            Some(request(None)),
            None,
        ] {
            assert_eq!(opens(&content(&notice(carried.clone()))), carried);
        }
    }

    #[test]
    fn a_notification_has_its_title_and_body() {
        let notice = notice(None);
        let content = content(&notice);

        assert_eq!(content.title().to_string(), notice.title);
        assert_eq!(content.body().to_string(), notice.body);
    }

    #[test]
    fn a_notification_without_a_link_of_prism_opens_nothing() {
        let content = UNMutableNotificationContent::new();
        assert_eq!(opens(&content), None);

        let key = NSString::from_str(LINK_KEY);
        let link = NSString::from_str("https://example.test/");
        let user_info = NSDictionary::from_slices(&[&*key], &[&*link]);
        // SAFETY: as in `content`.
        unsafe { content.setUserInfo(user_info.cast_unchecked::<AnyObject, AnyObject>()) };
        assert_eq!(opens(&content), None);
    }

    #[test]
    fn a_banner_shows_unless_the_window_has_the_focus() {
        assert!(presentation(true).is_empty());
        assert_eq!(
            presentation(false),
            UNNotificationPresentationOptions::Banner | UNNotificationPresentationOptions::List
        );
    }

    #[test]
    fn a_program_without_a_bundle_never_connects() {
        let notifications = Notifications::default();

        notifications.listen(|_| {}, || false);
        notifications.show(&notice(None));

        assert!(notifications.lock_listener().is_some());
    }
}

//! PRism holds a notification back only while its window has the focus. Once the
//! window is closed or minimised, PRism is still the app in front, and macOS
//! shows no banner for the app in front unless the delegate of
//! `NSUserNotificationCenter` says it should. That delegate is
//! `NotificationCenterDelegate` in `mac-notification-sys`, the library below
//! Tauri's notification plugin, so PRism adds the missing method to it.
//!
//! The delegate has to answer within about 10 ms, on the main thread, or macOS
//! leaves the banner out. macOS 26 often asks at once, while the main thread
//! still renews the icon's menu for the same news. And the library connects to
//! macOS only when it sends the first notification, which gets no banner on
//! macOS 26 when it follows within a few milliseconds. So PRism connects itself
//! and sends each notification a second later. It doesn't connect when it
//! starts, because from then on a click on a notification from before that start
//! brings PRism to the front without its window.

use std::ffi::{CStr, CString};
use std::mem;
use std::time::Duration;

use objc2::ffi::class_addMethod;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool, Imp, Sel};
use objc2::{Encode, msg_send, sel};
use objc2_foundation::NSBundle;

/// The class `mac-notification-sys` sets as the delegate of
/// `NSUserNotificationCenter`.
const DELEGATE_CLASS: &CStr = c"NotificationCenterDelegate";

/// How long a notification waits. Tried on GitHub's Macs: the first one had no
/// banner up to 30 ms after connecting and always one after 100 ms.
const PAUSE: Duration = Duration::from_secs(1);

/// Shows a banner while PRism is the app in front. It has to run before the
/// first notification, because the library sets its delegate then.
pub fn show_while_in_front() {
    let Some(class) = AnyClass::get(DELEGATE_CLASS) else {
        tracing::warn!(
            "couldn't find the delegate for notifications, so none shows a banner while PRism is in front"
        );
        return;
    };
    let selector = sel!(userNotificationCenter:shouldPresentNotification:);
    // SAFETY: it's only called through the runtime, with the arguments that
    // `NSUserNotificationCenterDelegate` declares for this method.
    let imp: Imp = unsafe {
        mem::transmute::<
            extern "C-unwind" fn(&AnyObject, Sel, *const AnyObject, *const AnyObject) -> Bool,
            Imp,
        >(should_present)
    };
    let types =
        CString::new(format!("{}@:@@", Bool::ENCODING)).expect("a type encoding has no NUL byte");
    // SAFETY: the class belongs to the runtime for the whole process, the
    // selector is valid, the implementation takes its arguments, and the type
    // string describes it and lives through the call.
    let _ = unsafe {
        class_addMethod(
            std::ptr::from_ref(class).cast_mut(),
            selector,
            imp,
            types.as_ptr(),
        )
    };
    if class.instance_method(selector).is_none() {
        tracing::warn!(
            "couldn't add to the delegate for notifications, so none shows a banner while PRism is in front"
        );
    }
}

/// Sends a notification when macOS knows PRism and the main thread is likely to
/// be free.
pub fn send_after_pause(send: impl FnOnce() + Send + 'static) {
    connect();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(PAUSE).await;
        send();
    });
}

/// Has the library set its delegate, which connects PRism to macOS. Only the
/// first call does something.
fn connect() {
    // Without a bundle, as in `tauri dev`, macOS has no notifications for PRism,
    // and the library pretends to be another app before it sets its delegate.
    if NSBundle::mainBundle().bundleIdentifier().is_none() {
        return;
    }
    let method = sel!(sharedDelegate);
    let Some(class) =
        AnyClass::get(DELEGATE_CLASS).filter(|class| class.class_method(method).is_some())
    else {
        tracing::warn!("couldn't connect before the first notification, so it may show no banner");
        return;
    };
    // SAFETY: the class has the method, which takes no arguments and returns the
    // library's only delegate.
    let _: Option<Retained<AnyObject>> = unsafe { msg_send![class, sharedDelegate] };
}

extern "C-unwind" fn should_present(
    _self: &AnyObject,
    _cmd: Sel,
    _centre: *const AnyObject,
    _notification: *const AnyObject,
) -> Bool {
    Bool::YES
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    fn delegate_class() -> &'static AnyClass {
        AnyClass::get(DELEGATE_CLASS)
            .expect("mac-notification-sys renamed its delegate class in an update")
    }

    #[test]
    fn the_delegate_presents_while_prism_is_in_front() {
        show_while_in_front();
        show_while_in_front();
        let class = delegate_class();
        assert!(class.responds_to(sel!(userNotificationCenter:shouldPresentNotification:)));
        // SAFETY: `new` returns a retained instance of the class.
        let delegate: Retained<AnyObject> = unsafe { msg_send![class, new] };
        // SAFETY: the class has the method by now, and our implementation never
        // reads the two null pointers.
        let answer: Bool = unsafe {
            msg_send![
                &*delegate,
                userNotificationCenter: std::ptr::null::<AnyObject>(),
                shouldPresentNotification: std::ptr::null::<AnyObject>()
            ]
        };
        assert!(answer.is_true());
    }

    #[test]
    fn the_library_still_sets_its_delegate_when_asked() {
        assert!(
            delegate_class()
                .class_method(sel!(sharedDelegate))
                .is_some()
        );
    }

    #[test]
    fn a_notification_goes_out_without_a_bundle_too() {
        let (sent, received) = mpsc::channel();

        send_after_pause(move || sent.send(()).unwrap());

        assert!(received.recv_timeout(Duration::from_secs(10)).is_ok());
    }
}

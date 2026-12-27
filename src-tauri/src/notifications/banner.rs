//! PRism holds a notification back only while its window has the focus. Once the
//! window is closed or minimised, PRism is still the app in front, and macOS
//! shows no banner for the app in front unless the delegate of
//! `NSUserNotificationCenter` says it should. That delegate is
//! `NotificationCenterDelegate` in `mac-notification-sys`, the library below
//! Tauri's notification plugin, so PRism adds the missing method to it.

use std::ffi::{CStr, CString};
use std::mem;

use objc2::ffi::class_addMethod;
use objc2::runtime::{AnyClass, AnyObject, Bool, Imp, Sel};
use objc2::{Encode, sel};

/// The class `mac-notification-sys` sets as the delegate of
/// `NSUserNotificationCenter`.
const DELEGATE_CLASS: &CStr = c"NotificationCenterDelegate";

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
    use objc2::msg_send;
    use objc2::rc::Retained;

    use super::*;

    #[test]
    fn the_delegate_presents_while_prism_is_in_front() {
        show_while_in_front();
        show_while_in_front();
        let class = AnyClass::get(DELEGATE_CLASS)
            .expect("mac-notification-sys renamed its delegate class in an update");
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
}

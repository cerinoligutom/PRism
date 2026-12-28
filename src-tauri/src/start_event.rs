//! The event macOS starts PRism with. It says what PRism was started for.
//!
//! It nearly always comes before Tauri's setup. While no other app is in front,
//! as it can be right after a login, AppKit puts it aside until PRism has
//! finished starting. Tauri's setup is a part of that.

use std::ffi::{c_long, c_void};
use std::ptr::null_mut;
use std::time::Duration;

use objc2_core_services::{
    AEGetAttributePtr, AEGetParamPtr, AEInstallSpecialHandler, AEKeyword, AppleEvent, DescType,
    kAEOpenApplication, kAEYes, keyAELaunchedAsLogInItem, keyAEPropData, keyAERestoreAppState,
    keyEventIDAttr, keyPreDispatch, typeWildCard,
};
use tokio::sync::SetOnce;

/// What macOS started PRism for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    /// As a login item.
    LoginItem,
    /// Because it ran when the person logged out.
    OpenedAgain,
    /// Anything else, so nearly always for the person who opened it.
    Other,
}

type OSErr = i16;
type SRefCon = *mut c_void;
type ReadCode = unsafe extern "C-unwind" fn(
    *const AppleEvent,
    AEKeyword,
    DescType,
    *mut DescType,
    *mut c_void,
    c_long,
    *mut c_long,
) -> OSErr;

/// `errAEEventNotHandled`: AppKit handles the event as usual.
const NOT_HANDLED: OSErr = -1708;

/// The event has always come, but a start by hand without a window would look
/// as if PRism didn't start. So the window opens if it doesn't.
const LONGEST_WAIT: Duration = Duration::from_secs(10);

/// The first event is the one that counts.
static FIRST: SetOnce<Start> = SetOnce::const_new();

/// Listens for the event. Call this before the app runs, because the event can
/// be over by the time of Tauri's setup.
pub fn listen() {
    // SAFETY: `note` is what macOS expects there and never goes away. AppKit's
    // own handler is one of the system's, so this doesn't take its place.
    let err = unsafe { AEInstallSpecialHandler(keyPreDispatch, Some(note), false) };
    if err != 0 {
        tracing::warn!(%err, "couldn't wait for the event PRism is started with");
        let _ = FIRST.set(Start::Other);
    }
}

/// What PRism was started for, once macOS has said it.
pub async fn known() -> Start {
    tokio::time::timeout(LONGEST_WAIT, FIRST.wait())
        .await
        .copied()
        .unwrap_or(Start::Other)
}

/// macOS asks this before AppKit handles an event. It stays there while PRism
/// runs, but only the first event counts.
unsafe extern "C-unwind" fn note(
    event: *const AppleEvent,
    _reply: *mut AppleEvent,
    _context: SRefCon,
) -> OSErr {
    // SAFETY: macOS hands over an event that lives through the call.
    let _ = FIRST.set(unsafe { start_of(event) });
    NOT_HANDLED
}

/// # Safety
///
/// `event` has to live through the call.
unsafe fn start_of(event: *const AppleEvent) -> Start {
    // SAFETY: the caller sees to the event.
    let (id, reason, as_it_was) = unsafe {
        (
            code(event, keyEventIDAttr, AEGetAttributePtr),
            code(event, keyAEPropData, AEGetParamPtr),
            code(event, keyAERestoreAppState, AEGetParamPtr),
        )
    };
    if id != Some(kAEOpenApplication) {
        Start::Other
    } else if reason == Some(keyAELaunchedAsLogInItem) {
        Start::LoginItem
    } else if as_it_was == Some(kAEYes) {
        Start::OpenedAgain
    } else {
        Start::Other
    }
}

/// One of the four-character codes in an event, if it's there. There are several
/// types for these, and macOS doesn't turn one into the other, so any will do.
///
/// # Safety
///
/// `event` has to live through the call.
unsafe fn code(event: *const AppleEvent, keyword: AEKeyword, read: ReadCode) -> Option<u32> {
    let mut code = 0_u32;
    // SAFETY: the caller sees to the event. `code` has room for what's asked
    // for, and Apple's header allows the null pointers.
    let result = unsafe {
        read(
            event,
            keyword,
            typeWildCard,
            null_mut(),
            (&raw mut code).cast(),
            size_of_val(&code) as c_long,
            null_mut(),
        )
    };
    (result == 0).then_some(code)
}

#[cfg(test)]
mod tests {
    use objc2::rc::Retained;
    use objc2_core_services::{
        kAENo, kAEReopenApplication, kAnyTransactionID, kAutoGenerateReturnID, kCoreEventClass,
        keyAELaunchedAsServiceItem,
    };
    use objc2_foundation::NSAppleEventDescriptor;

    use super::*;

    fn event(
        id: u32,
        reason: Option<u32>,
        as_it_was: Option<u32>,
    ) -> Retained<NSAppleEventDescriptor> {
        let event = NSAppleEventDescriptor::appleEventWithEventClass_eventID_targetDescriptor_returnID_transactionID(
            kCoreEventClass,
            id,
            None,
            kAutoGenerateReturnID as _,
            kAnyTransactionID as _,
        );
        if let Some(reason) = reason {
            // A type and not an enumeration, as macOS sends it.
            let reason = NSAppleEventDescriptor::descriptorWithTypeCode(reason);
            event.setParamDescriptor_forKeyword(&reason, keyAEPropData);
        }
        if let Some(as_it_was) = as_it_was {
            let as_it_was = NSAppleEventDescriptor::descriptorWithEnumCode(as_it_was);
            event.setParamDescriptor_forKeyword(&as_it_was, keyAERestoreAppState);
        }
        event
    }

    #[test]
    fn the_event_says_what_prism_was_started_for() {
        let login = Some(keyAELaunchedAsLogInItem);
        for (name, id, reason, as_it_was, expected) in [
            ("by hand", kAEOpenApplication, None, None, Start::Other),
            (
                "at login",
                kAEOpenApplication,
                login,
                None,
                Start::LoginItem,
            ),
            (
                "as a service",
                kAEOpenApplication,
                Some(keyAELaunchedAsServiceItem),
                None,
                Start::Other,
            ),
            (
                "again after a login",
                kAEOpenApplication,
                None,
                Some(kAEYes),
                Start::OpenedAgain,
            ),
            (
                "by hand, and not as it was",
                kAEOpenApplication,
                None,
                Some(kAENo),
                Start::Other,
            ),
            (
                "another event",
                kAEReopenApplication,
                login,
                Some(kAEYes),
                Start::Other,
            ),
            (
                "a link",
                u32::from_be_bytes(*b"GURL"),
                None,
                None,
                Start::Other,
            ),
        ] {
            let event = event(id, reason, as_it_was);

            // SAFETY: the event lives through the call.
            assert_eq!(unsafe { start_of(event.aeDesc()) }, expected, "{name}");
        }
    }

    #[test]
    fn only_the_first_event_counts() {
        let results = [Some(keyAELaunchedAsLogInItem), None].map(|reason| {
            let event = event(kAEOpenApplication, reason, None);
            // SAFETY: the event lives through the call, and the rest isn't used.
            unsafe { note(event.aeDesc(), null_mut(), null_mut()) }
        });

        assert_eq!(results, [NOT_HANDLED; 2]);
        assert_eq!(tauri::async_runtime::block_on(known()), Start::LoginItem);
    }
}

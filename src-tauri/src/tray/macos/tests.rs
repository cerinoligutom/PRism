use objc2::MainThreadMarker;

/// AppKit makes menus, pictures and strings on any thread, and nothing in
/// these tests is ever shown.
pub(super) fn marker() -> MainThreadMarker {
    // SAFETY: nothing these tests build is ever put on the screen.
    unsafe { MainThreadMarker::new_unchecked() }
}

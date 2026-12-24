//! Says what's wrong when PRism can't start (issue #239): logs the error and
//! shows a dialog naming `prism.log`.
//!
//! The dialog comes from `rfd` and not from Tauri's dialog plugin, because the
//! plugin needs a running app, which is exactly what's missing here. On Linux
//! `rfd` uses GTK, since the desktop portal has no message dialogs.

use std::error::Error;
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};

use prism_core::store::StoreError;

const DIALOG_TITLE: &str = "PRism failed to start";
const LOG_DIR_NAME: &str = "PRism";
const LOG_FILE_NAME: &str = "prism.log";
const OLD_LOG_FILE_NAME: &str = "prism.old.log";
const MAX_LOG_BYTES: u64 = 1024 * 1024;

/// Walk an error and its `source()` chain into a plain-text body suitable for
/// both the native dialog and the on-disk log.
///
/// The format is:
///
/// ```text
/// <top-level message>
///
/// Caused by:
///   1. <first source>
///   2. <second source>
///   ...
/// ```
///
/// When there is no `source` chain the "Caused by" block is omitted.
pub fn format_error(err: &(dyn Error + 'static)) -> String {
    let mut out = err.to_string();
    let mut sources = Vec::new();
    let mut current = err.source();
    while let Some(src) = current {
        sources.push(src.to_string());
        current = src.source();
    }
    if !sources.is_empty() {
        out.push_str("\n\nCaused by:");
        for (idx, msg) in sources.iter().enumerate() {
            out.push_str(&format!("\n  {}. {msg}", idx + 1));
        }
    }
    out
}

/// Resolve the on-disk location for `prism.log` on the host platform.
///
/// * Linux: `$XDG_CACHE_HOME/PRism/prism.log` (falls back to `$HOME/.cache/PRism/prism.log`).
/// * macOS: `$HOME/Library/Logs/PRism/prism.log`.
/// * Windows: `%LOCALAPPDATA%\PRism\Logs\prism.log`.
///
/// Returns `None` when neither the platform-specific nor the `HOME` fallback
/// env var is set.
pub fn resolve_log_path() -> Option<PathBuf> {
    let dir = resolve_log_dir()?;
    Some(dir.join(LOG_FILE_NAME))
}

fn resolve_log_dir() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME")?;
        let mut path = PathBuf::from(home);
        path.push("Library");
        path.push("Logs");
        path.push(LOG_DIR_NAME);
        Some(path)
    }
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var_os("LOCALAPPDATA")?;
        let mut path = PathBuf::from(base);
        path.push(LOG_DIR_NAME);
        path.push("Logs");
        Some(path)
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME") {
            let mut path = PathBuf::from(xdg);
            path.push(LOG_DIR_NAME);
            return Some(path);
        }
        let home = std::env::var_os("HOME")?;
        let mut path = PathBuf::from(home);
        path.push(".cache");
        path.push(LOG_DIR_NAME);
        Some(path)
    }
}

/// Opens the log file for appending. A file larger than 1 MB at the start is
/// moved to `prism.old.log`, replacing the one before. Returns `None` when the
/// file can't be created or opened, in which case stdout is enough.
pub fn open_log_file(path: &Path) -> Option<File> {
    let parent = path.parent()?;
    fs::create_dir_all(parent).ok()?;
    if fs::metadata(path).is_ok_and(|metadata| metadata.len() > MAX_LOG_BYTES) {
        let old = path.with_file_name(OLD_LOG_FILE_NAME);
        let _ = fs::remove_file(&old);
        let _ = fs::rename(path, &old);
    }
    OpenOptions::new().create(true).append(true).open(path).ok()
}

/// Show a native error dialog. Returns once the user dismisses it.
fn show_failure_dialog(body: &str) {
    let _ = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(DIALOG_TITLE)
        .set_description(body)
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
}

/// Log the error and surface a native dialog that names the log file. The
/// dialog blocks the calling thread until dismissed.
///
/// Call from `lib.rs` on either a setup-hook error (re-raised through the
/// builder) or a `tauri::Builder::run` error. Either way, the caller exits
/// after this returns.
pub fn report_failure(err: &(dyn Error + 'static)) {
    let body = format_error(err);
    tracing::error!(%body, "PRism failed to start");
    let log_path = resolve_log_path();
    let dialog_body = dialog_message(err, log_path.as_deref());
    show_failure_dialog(&dialog_body);
}

/// The sentence the dialog starts with, followed by the technical details and
/// where the log is.
pub fn dialog_message(err: &(dyn Error + 'static), log_path: Option<&Path>) -> String {
    let sentence = if is_newer_version(err) {
        "A newer version of PRism has used this data. Install that version again, or a newer one."
    } else {
        "PRism couldn't start."
    };
    let details = format_error(err);
    match log_path {
        Some(path) => format!(
            "{sentence}\n\n{details}\n\nThe log is at:\n  {}",
            path.display()
        ),
        None => format!("{sentence}\n\n{details}"),
    }
}

fn is_newer_version(err: &(dyn Error + 'static)) -> bool {
    let mut current = Some(err);
    while let Some(error) = current {
        if let Some(store) = error.downcast_ref::<StoreError>() {
            return matches!(store, StoreError::NewerVersion { .. });
        }
        current = error.source();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt;

    #[derive(Debug)]
    struct StubError {
        message: String,
        source: Option<Box<StubError>>,
    }

    impl StubError {
        fn leaf(msg: &str) -> Self {
            Self {
                message: msg.to_string(),
                source: None,
            }
        }

        fn wrap(msg: &str, source: StubError) -> Self {
            Self {
                message: msg.to_string(),
                source: Some(Box::new(source)),
            }
        }
    }

    impl fmt::Display for StubError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(&self.message)
        }
    }

    impl Error for StubError {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            self.source.as_deref().map(|e| e as &(dyn Error + 'static))
        }
    }

    #[test]
    fn format_error_returns_message_when_no_source() {
        let err = StubError::leaf("db locked");
        assert_eq!(format_error(&err), "db locked");
    }

    #[test]
    fn format_error_appends_numbered_source_chain() {
        let inner = StubError::leaf("database is locked");
        let middle = StubError::wrap("open sqlite db", inner);
        let outer = StubError::wrap("init db", middle);

        let formatted = format_error(&outer);

        assert_eq!(
            formatted,
            "init db\n\nCaused by:\n  1. open sqlite db\n  2. database is locked"
        );
    }

    #[test]
    fn format_error_walks_single_source() {
        let inner = StubError::leaf("permission denied");
        let outer = StubError::wrap("create app data dir", inner);

        let formatted = format_error(&outer);

        assert_eq!(
            formatted,
            "create app data dir\n\nCaused by:\n  1. permission denied"
        );
    }

    #[test]
    fn a_newer_database_gets_the_reinstall_sentence() {
        let err = StoreError::NewerVersion { found: 2, known: 1 };
        let log = Path::new("/tmp/PRism/prism.log");

        let message = dialog_message(&err, Some(log));

        assert!(message.starts_with(
            "A newer version of PRism has used this data. Install that version again, or a newer one."
        ));
        assert!(message.contains("the database was created by a newer version of PRism"));
        assert!(message.contains("/tmp/PRism/prism.log"));
    }

    #[test]
    fn any_other_failure_gets_the_general_sentence() {
        let inner = StubError::leaf("database is locked");
        let outer = StubError::wrap("open the store", inner);

        let message = dialog_message(&outer, None);

        assert!(message.starts_with("PRism couldn't start."));
        assert!(message.contains("Caused by:\n  1. database is locked"));
        assert!(!message.contains("A newer version of PRism"));
    }

    #[test]
    fn a_wrapped_newer_version_error_is_still_recognised() {
        #[derive(Debug)]
        struct Wrapped(StoreError);
        impl fmt::Display for Wrapped {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("open the store")
            }
        }
        impl Error for Wrapped {
            fn source(&self) -> Option<&(dyn Error + 'static)> {
                Some(&self.0)
            }
        }

        let message = dialog_message(
            &Wrapped(StoreError::NewerVersion { found: 4, known: 2 }),
            None,
        );

        assert!(message.starts_with(
            "A newer version of PRism has used this data. Install that version again, or a newer one."
        ));
    }

    fn temp_dir(name: &str) -> PathBuf {
        use std::time::{SystemTime, UNIX_EPOCH};

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "prism-startup-{name}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_log_file_is_named_prism_log() {
        assert_eq!(LOG_FILE_NAME, "prism.log");
        if let Some(path) = resolve_log_path() {
            assert_eq!(
                path.file_name().and_then(|name| name.to_str()),
                Some("prism.log")
            );
        }
    }

    #[test]
    fn a_log_over_one_megabyte_is_rotated_and_the_old_one_replaced() {
        let dir = temp_dir("rotate");
        let path = dir.join("prism.log");
        let old = dir.join("prism.old.log");
        fs::write(&old, b"older").unwrap();
        let big = vec![b'x'; MAX_LOG_BYTES as usize + 1];
        fs::write(&path, &big).unwrap();

        let file = open_log_file(&path).unwrap();
        drop(file);

        assert_eq!(fs::read(&old).unwrap(), big);
        assert_eq!(fs::metadata(&path).unwrap().len(), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_log_at_one_megabyte_is_not_rotated() {
        let dir = temp_dir("keep");
        let path = dir.join("prism.log");
        let old = dir.join("prism.old.log");
        fs::write(&old, b"older").unwrap();
        fs::write(&path, vec![b'x'; MAX_LOG_BYTES as usize]).unwrap();

        let file = open_log_file(&path).unwrap();
        drop(file);

        assert_eq!(fs::read(&old).unwrap(), b"older");
        assert_eq!(fs::metadata(&path).unwrap().len(), MAX_LOG_BYTES);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_unopenable_log_file_returns_none() {
        let dir = temp_dir("unopenable");
        let parent = dir.join("not-a-folder");
        fs::write(&parent, b"file").unwrap();
        let path = parent.join("prism.log");

        assert!(open_log_file(&path).is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}

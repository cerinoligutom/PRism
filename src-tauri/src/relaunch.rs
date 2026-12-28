//! Restarts PRism on macOS after an update.
//!
//! Tauri's own restart starts the new version in the background, while the old
//! one is still ending. macOS then leaves the window behind the others and shows
//! PRism twice in the Dock.

use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Stdio};

use tauri::{AppHandle, Manager, Runtime};

/// Ends PRism as if someone quit it, and starts it again once it has ended.
pub fn restart<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    let program = tauri::process::current_binary(&app.env()).map_err(|err| err.to_string())?;
    let bundle = bundle_of(&program).ok_or("PRism doesn't run from an app")?;
    // `-n`, because macOS may still count the old version as running.
    let open = [
        OsStr::new("/usr/bin/open"),
        OsStr::new("-n"),
        bundle.as_ref(),
    ];
    once_ended(std::process::id(), &open)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err| err.to_string())?;
    app.exit(0);
    Ok(())
}

/// `PRism.app` for `PRism.app/Contents/MacOS/prism`.
fn bundle_of(program: &Path) -> Option<&Path> {
    program
        .ancestors()
        .nth(3)
        .filter(|path| path.extension() == Some(OsStr::new("app")))
}

/// Runs a command once a process has ended and the Dock has noticed it.
///
/// The Dock hears about the end a little later than this shell, at most 54 ms in
/// 352 tries. If the new version starts before that, it gets an icon of its own,
/// and the one of the old version stays beside it.
fn once_ended(process: u32, command: &[&OsStr]) -> Command {
    let mut shell = Command::new("/bin/sh");
    shell
        .arg("-c")
        .arg(r#"while kill -0 "$0" 2>/dev/null; do sleep 0.1; done; sleep 1; exec "$@""#)
        .arg(process.to_string())
        .args(command);
    shell
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn the_bundle_is_found_only_for_an_installed_app() {
        for (program, bundle) in [
            (
                "/Applications/PRism.app/Contents/MacOS/prism",
                Some("/Applications/PRism.app"),
            ),
            ("/code/PRism/src-tauri/target/debug/prism", None),
            ("/prism", None),
        ] {
            assert_eq!(
                bundle_of(Path::new(program)),
                bundle.map(Path::new),
                "{program}"
            );
        }
    }

    #[test]
    fn the_command_waits_for_the_end_of_the_process() {
        let started = std::env::temp_dir().join(format!("prism started {}", std::process::id()));
        let mut old = Command::new("/bin/sleep").arg("60").spawn().unwrap();

        let touch = [OsStr::new("/usr/bin/touch"), started.as_ref()];
        let mut waiting = once_ended(old.id(), &touch).spawn().unwrap();
        std::thread::sleep(Duration::from_millis(300));
        let started_early = started.exists();
        old.kill().unwrap();
        old.wait().unwrap();
        waiting.wait().unwrap();
        let started_afterwards = std::fs::remove_file(&started).is_ok();

        assert_eq!((started_early, started_afterwards), (false, true));
    }

    #[test]
    fn the_command_gives_the_dock_time_to_notice_the_end() {
        let mut old = Command::new("/bin/sleep").arg("60").spawn().unwrap();
        let mut waiting = once_ended(old.id(), &[OsStr::new("/usr/bin/true")])
            .spawn()
            .unwrap();
        let ended = Instant::now();
        old.kill().unwrap();
        old.wait().unwrap();
        waiting.wait().unwrap();

        assert!(ended.elapsed() >= Duration::from_secs(1));
    }
}

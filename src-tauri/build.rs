use std::process::Command;

use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

fn main() {
    tauri_build::build();
    describe_build();
}

/// Records the commit and the time for `app_info`. Both are "unknown" when they
/// can't be found out, such as when building from an archive without git.
fn describe_build() {
    let commit = git(&["rev-parse", "--short=6", "HEAD"]);
    let built_at = OffsetDateTime::now_utc().format(&Rfc3339).ok();
    let unknown = || "unknown".to_string();
    println!(
        "cargo:rustc-env=PRISM_GIT_SHA={}",
        commit.unwrap_or_else(unknown)
    );
    println!(
        "cargo:rustc-env=PRISM_BUILD_DATE={}",
        built_at.unwrap_or_else(unknown)
    );

    // Git is asked for the paths, because `.git` is a file in a worktree. A path
    // that doesn't exist would make Cargo build the app again every time.
    println!("cargo:rerun-if-changed=build.rs");
    for name in ["HEAD", "refs/heads"] {
        if let Some(path) = git(&["rev-parse", "--path-format=absolute", "--git-path", name])
            && std::path::Path::new(&path).exists()
        {
            println!("cargo:rerun-if-changed={path}");
        }
    }
}

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    let text = String::from_utf8(output.stdout).ok()?.trim().to_string();
    (output.status.success() && !text.is_empty()).then_some(text)
}

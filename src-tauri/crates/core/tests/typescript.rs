//! The window's types are generated from the ones in `prism_core::model`.
//!
//! Run `UPDATE_TYPES=1 cargo test -p prism-core --test typescript` after changing
//! them.

use std::path::Path;

use prism_core::model::*;
use ts_rs::{Config, TS};

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/api/types.ts");

const HEADER: &str = "\
// Generated from src-tauri/crates/core/src/model by the test `typescript`.
// Change the Rust types and run:
//   UPDATE_TYPES=1 cargo test --manifest-path src-tauri/Cargo.toml -p prism-core --test typescript
";

macro_rules! declare {
    ($config:expr, $($type:ty),+ $(,)?) => {
        [$(declaration::<$type>($config)),+].concat()
    };
}

fn declaration<T: TS>(config: &Config) -> String {
    let docs = T::docs().unwrap_or_default();
    format!("\n{docs}export {}\n", T::decl(config))
}

fn types() -> String {
    let config = Config::new().with_large_int("number");
    let declarations = declare!(
        &config,
        // What GitHub says.
        Person,
        Reviewer,
        ReviewerKind,
        Label,
        State,
        QueuePosition,
        StackPosition,
        CheckState,
        CheckRun,
        CheckOutcome,
        ReviewState,
        Event,
        EventKind,
        // What PRism makes of it.
        Inbox,
        PullRequestKey,
        Row,
        Section,
        Ask,
        AskKind,
        Waiting,
        WaitingKind,
        Status,
        Lists,
        ReviewerState,
        ReviewerProgress,
        ThreadCounts,
        CheckCounts,
        // The detail pane.
        PullRequestDetail,
        ThreadDetail,
        ThreadState,
        CommentDetail,
        StreamEntry,
        StreamKind,
        Stats,
        // Your own work over time.
        WorkSpan,
        WorkStats,
        WorkNumbers,
        WorkPart,
        WorkRepository,
        WorkPerson,
        WorkItem,
        HistoryStatus,
        // The rest.
        ActivityItem,
        ActivityState,
        Account,
        Repository,
        SignInTarget,
        SignInPrompt,
        AccountError,
        Settings,
        SectionSetting,
        Signals,
        TrayMenu,
        TrayLayout,
        TrayRowEnd,
        View,
        ListName,
        Group,
        Sort,
        SyncStatus,
        SyncPhase,
        SyncProblem,
        Progress,
        Budget,
        AppInfo,
        Update,
        AtLogin,
        OpenPullRequest,
        CommandError,
    );
    format!("{HEADER}{declarations}")
}

#[test]
fn the_window_uses_the_same_types() {
    let types = types();
    if std::env::var_os("UPDATE_TYPES").is_some() {
        std::fs::create_dir_all(Path::new(FILE).parent().unwrap()).unwrap();
        std::fs::write(FILE, &types).unwrap();
    }
    // Git may check the file out with Windows line endings.
    let current = std::fs::read_to_string(FILE)
        .unwrap_or_default()
        .replace("\r\n", "\n");

    assert!(
        current == types,
        "src/api/types.ts is out of date. Run this test with UPDATE_TYPES=1."
    );
}

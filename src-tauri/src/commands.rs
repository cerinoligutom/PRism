//! The window's commands. Each one calls [`Prism`] and does nothing else.

use std::sync::Arc;

use prism_core::model::{
    Account, AccountError, AccountId, ActivityItem, CommandError, HistoryStatus, Inbox,
    PullRequestDetail, PullRequestKey, Repository, Row, Settings, SignInPrompt, SignInTarget,
    SyncStatus, Timestamp, WorkSpan, WorkStats,
};
use prism_core::prism::Prism;
use tauri::State;
use tauri::ipc::Channel;

#[tauri::command]
pub async fn get_inbox(prism: State<'_, Arc<Prism>>) -> Result<Inbox, CommandError> {
    let prism = Arc::clone(prism.inner());
    Ok(prism.get_inbox().await)
}

#[tauri::command]
pub async fn get_pull_request(
    prism: State<'_, Arc<Prism>>,
    key: PullRequestKey,
) -> Result<PullRequestDetail, CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.get_pull_request(key).await
}

#[tauri::command]
pub async fn refresh_pull_request(
    prism: State<'_, Arc<Prism>>,
    key: PullRequestKey,
) -> Result<(), CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.refresh_pull_request(key).await
}

#[tauri::command]
pub async fn find_pull_request(
    prism: State<'_, Arc<Prism>>,
    owner: String,
    repo: String,
    number: i64,
) -> Result<Option<PullRequestKey>, CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.find_pull_request(owner, repo, number).await
}

#[tauri::command]
pub async fn mark_seen(
    prism: State<'_, Arc<Prism>>,
    key: PullRequestKey,
    asks: Vec<String>,
) -> Result<(), CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.mark_seen(key, asks).await
}

#[tauri::command]
pub async fn mark_all_seen(
    prism: State<'_, Arc<Prism>>,
    account_id: Option<AccountId>,
) -> Result<(), CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.mark_all_seen(account_id).await
}

#[tauri::command]
pub async fn mark_done(
    prism: State<'_, Arc<Prism>>,
    key: PullRequestKey,
    asks: Vec<String>,
) -> Result<(), CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.mark_done(key, asks).await
}

#[tauri::command]
pub async fn undo_done(
    prism: State<'_, Arc<Prism>>,
    key: PullRequestKey,
    asks: Vec<String>,
) -> Result<(), CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.undo_done(key, asks).await
}

#[tauri::command]
pub async fn archive(
    prism: State<'_, Arc<Prism>>,
    keys: Vec<PullRequestKey>,
) -> Result<(), CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.archive(keys).await
}

#[tauri::command]
pub async fn unarchive(
    prism: State<'_, Arc<Prism>>,
    keys: Vec<PullRequestKey>,
) -> Result<(), CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.unarchive(keys).await
}

#[tauri::command]
pub async fn get_archive(prism: State<'_, Arc<Prism>>) -> Result<Vec<Row>, CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.get_archive().await
}

#[tauri::command]
pub async fn get_activity(prism: State<'_, Arc<Prism>>) -> Result<Vec<ActivityItem>, CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.get_activity().await
}

#[tauri::command]
pub async fn get_settings(prism: State<'_, Arc<Prism>>) -> Result<Settings, CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.get_settings().await
}

#[tauri::command]
pub async fn save_settings(
    prism: State<'_, Arc<Prism>>,
    settings: Settings,
) -> Result<Settings, CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.save_settings(settings).await
}

#[tauri::command]
pub async fn list_accounts(prism: State<'_, Arc<Prism>>) -> Result<Vec<Account>, AccountError> {
    let prism = Arc::clone(prism.inner());
    prism.list_accounts().await
}

#[tauri::command]
pub async fn sign_in(
    prism: State<'_, Arc<Prism>>,
    target: SignInTarget,
    on_prompt: Channel<SignInPrompt>,
) -> Result<Account, AccountError> {
    let prism = Arc::clone(prism.inner());
    prism
        .sign_in(target, move |prompt| {
            let _ = on_prompt.send(prompt);
        })
        .await
}

#[tauri::command]
pub async fn cancel_sign_in(prism: State<'_, Arc<Prism>>) -> Result<(), CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.cancel_sign_in().await;
    Ok(())
}

#[tauri::command]
pub async fn rename_account(
    prism: State<'_, Arc<Prism>>,
    account_id: AccountId,
    label: String,
) -> Result<Account, AccountError> {
    let prism = Arc::clone(prism.inner());
    prism.rename_account(account_id, label).await
}

#[tauri::command]
pub async fn remove_account(
    prism: State<'_, Arc<Prism>>,
    account_id: AccountId,
) -> Result<(), AccountError> {
    let prism = Arc::clone(prism.inner());
    prism.remove_account(account_id).await
}

#[tauri::command]
pub async fn github_access_url(prism: State<'_, Arc<Prism>>) -> Result<String, CommandError> {
    let prism = Arc::clone(prism.inner());
    Ok(prism.github_access_url().await)
}

#[tauri::command]
pub async fn list_repositories(
    prism: State<'_, Arc<Prism>>,
    account_id: AccountId,
) -> Result<Vec<Repository>, CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.list_repositories(account_id).await
}

#[tauri::command]
pub async fn refresh_repositories(
    prism: State<'_, Arc<Prism>>,
    account_id: AccountId,
) -> Result<Vec<Repository>, CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.refresh_repositories(account_id).await
}

#[tauri::command]
pub async fn track_repository(
    prism: State<'_, Arc<Prism>>,
    account_id: AccountId,
    owner: String,
    name: String,
    tracked: bool,
) -> Result<(), CommandError> {
    let prism = Arc::clone(prism.inner());
    prism
        .track_repository(account_id, owner, name, tracked)
        .await
}

#[tauri::command]
pub async fn get_sync_status(
    prism: State<'_, Arc<Prism>>,
) -> Result<Vec<SyncStatus>, CommandError> {
    let prism = Arc::clone(prism.inner());
    Ok(prism.get_sync_status().await)
}

#[tauri::command]
pub async fn sync_now(prism: State<'_, Arc<Prism>>) -> Result<(), CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.sync_now().await;
    Ok(())
}

#[tauri::command]
pub async fn get_work_stats(
    prism: State<'_, Arc<Prism>>,
    account_id: Option<AccountId>,
    span: WorkSpan,
) -> Result<WorkStats, CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.get_work_stats(account_id, span).await
}

#[tauri::command]
pub async fn load_history(
    prism: State<'_, Arc<Prism>>,
    since: Timestamp,
) -> Result<(), CommandError> {
    let prism = Arc::clone(prism.inner());
    prism.load_history(since).await;
    Ok(())
}

#[tauri::command]
pub async fn get_history_status(
    prism: State<'_, Arc<Prism>>,
) -> Result<Vec<HistoryStatus>, CommandError> {
    let prism = Arc::clone(prism.inner());
    Ok(prism.get_history_status().await)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::{SystemTime, UNIX_EPOCH};

    use prism_core::auth::keychain::MockKeychain;
    use prism_core::auth::oauth::OAuthClient;
    use prism_core::clock::system_clock;
    use prism_core::model::AtLogin;
    use prism_core::outlet::{Notice, Outlet, Shortlist};
    use prism_core::prism::{GitHubAddresses, Parts, Prism};
    use serde_json::{Map, Value, json};
    use tauri::Url;
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::test::{
        INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
    };
    use tauri::webview::InvokeRequest;
    use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

    use super::*;
    use crate::at_login::LoginItem;
    use crate::desktop::Desktop;
    use crate::notifications::Notifier;
    use crate::tray::NoTray;
    use crate::updates::{CheckFuture, InstallFuture, UpdateService, Updates};
    use crate::window::InitialShow;

    struct QuietOutlet;

    impl Outlet for QuietOutlet {
        fn inbox_changed(&self, _revision: i64, _new_count: i64, _shortlist: Option<&Shortlist>) {}
        fn sync_changed(&self, _statuses: &[SyncStatus]) {}
        fn history_changed(&self, _statuses: &[HistoryStatus]) {}
        fn notify(&self, _notices: &[Notice]) {}
    }

    struct QuietNotifier;

    impl Notifier for QuietNotifier {
        fn show(&self, _notice: &Notice) {}
    }

    struct QuietLoginItem;

    impl LoginItem for QuietLoginItem {
        fn state(&self) -> Result<AtLogin, CommandError> {
            Ok(AtLogin::Off)
        }

        fn set(&self, _on: bool) -> Result<AtLogin, CommandError> {
            Ok(AtLogin::Off)
        }

        fn open_settings(&self) -> Result<(), CommandError> {
            Ok(())
        }
    }

    struct QuietUpdates;

    impl UpdateService for QuietUpdates {
        fn check(&self) -> CheckFuture<'_> {
            Box::pin(async { Ok(None) })
        }

        fn install(&self) -> InstallFuture<'_> {
            Box::pin(async { Ok(()) })
        }

        fn restart(&self) {}
    }

    fn temp_dir() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("prism-commands-{}-{nanos}", std::process::id()))
    }

    fn dead_address(path: &str) -> Url {
        Url::parse(&format!("http://127.0.0.1:1{path}")).unwrap()
    }

    fn invokes(source: &str) -> Vec<(String, Vec<String>)> {
        let mut found = Vec::new();
        for line in source.lines() {
            let Some(start) = line.find("invoke") else {
                continue;
            };
            let after = &line[start + "invoke".len()..];
            let after = if let Some(rest) = after.strip_prefix('<') {
                let Some(close) = rest.find('>') else {
                    continue;
                };
                &rest[close + 1..]
            } else {
                after
            };
            let Some(open) = after.find('(') else {
                continue;
            };
            let inside = &after[open + 1..];
            let Some(close) = inside.rfind(')') else {
                continue;
            };
            let inside = &inside[..close];
            let Some(first_quote) = inside.find('"') else {
                continue;
            };
            let name_rest = &inside[first_quote + 1..];
            let Some(second_quote) = name_rest.find('"') else {
                continue;
            };
            let name = name_rest[..second_quote].to_string();
            let mut args = Vec::new();
            if let (Some(brace), Some(end)) = (inside.find('{'), inside.rfind('}')) {
                for part in inside[brace + 1..end].split(',') {
                    let part = part.trim();
                    if part.is_empty() {
                        continue;
                    }
                    let key = part.split(':').next().unwrap_or(part).trim();
                    args.push(key.to_string());
                }
            }
            found.push((name, args));
        }
        found
    }

    fn value_for(arg: &str) -> Value {
        match arg {
            "key" => json!({"account_id": 1, "id": "PR_1"}),
            "asks" => json!(["ask-1"]),
            "keys" => json!([{"account_id": 1, "id": "PR_1"}]),
            "settings" => serde_json::to_value(Settings::default()).unwrap(),
            "target" => json!({"kind": "existing", "account_id": 999}),
            "onPrompt" => json!("__CHANNEL__:0"),
            "accountId" => json!(999),
            "owner" => json!("acme"),
            "repo" => json!("web"),
            "name" => json!("web"),
            "label" => json!("Work"),
            "number" => json!(1),
            "tracked" => json!(false),
            "url" => json!("file:///etc/hosts"),
            "theme" => json!("dark"),
            "span" => json!({"previous_from": 0, "edges": [86_400, 172_800]}),
            "since" => json!(0),
            "on" => json!(true),
            other => panic!("the test needs a value for the new argument {other}"),
        }
    }

    fn invoke(
        window: &tauri::WebviewWindow<MockRuntime>,
        command: &str,
        args: Value,
    ) -> Result<tauri::ipc::InvokeResponseBody, Value> {
        let url = if cfg!(any(windows, target_os = "android")) {
            "http://tauri.localhost"
        } else {
            "tauri://localhost"
        };
        get_ipc_response(
            window,
            InvokeRequest {
                cmd: command.to_string(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: url.parse().unwrap(),
                body: InvokeBody::Json(args),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.to_string(),
            },
        )
    }

    #[tokio::test]
    async fn every_invoke_is_a_command_that_knows_its_arguments() {
        let dir = temp_dir();
        let prism = Prism::open(Parts {
            directory: dir.clone(),
            keychain: Arc::new(MockKeychain::new()),
            oauth: OAuthClient::new("test-client", "http://127.0.0.1:1", "http://127.0.0.1:1")
                .unwrap(),
            outlet: Arc::new(QuietOutlet),
            clock: system_clock(),
            runtime: tokio::runtime::Handle::current(),
            github: GitHubAddresses::new(dead_address("/"), dead_address("/graphql")),
        })
        .unwrap();
        let app = mock_builder()
            .invoke_handler(all_commands!())
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = WebviewWindowBuilder::new(&app, "main", WebviewUrl::App("index.html".into()))
            .build()
            .unwrap();
        let desktop = Arc::new(Desktop::new(
            app.handle().clone(),
            Arc::new(QuietNotifier),
            Arc::new(NoTray),
            Arc::new(InitialShow::new()),
        ));
        let updates = Arc::new(Updates::with_service(
            app.handle().clone(),
            Arc::new(QuietUpdates),
        ));
        app.manage(Arc::clone(&prism));
        app.manage(desktop);
        app.manage(updates);
        app.manage(Arc::new(QuietLoginItem) as Arc<dyn LoginItem>);

        let source = include_str!("../../src/api/tauri.ts");
        let calls = invokes(source);
        assert_eq!(calls.len(), 37, "every invoke in tauri.ts is read");
        // Without an account they mean all of them.
        let for_every_account = ["mark_all_seen", "get_work_stats"];
        for (command, args) in &calls {
            let mut body = Map::new();
            for arg in args {
                body.insert(arg.clone(), value_for(arg));
            }
            if let Err(Value::String(message)) =
                invoke(&window, command, Value::Object(body.clone()))
            {
                panic!("{command} was refused before running: {message}");
            }
            if for_every_account.contains(&command.as_str()) {
                let mut unscoped = body.clone();
                unscoped.insert("accountId".into(), Value::Null);
                if let Err(Value::String(message)) =
                    invoke(&window, command, Value::Object(unscoped))
                {
                    panic!("{command} refused a null account: {message}");
                }
            }
            for omitted in args {
                let mut partial = body.clone();
                partial.remove(omitted);
                match invoke(&window, command, Value::Object(partial)) {
                    Err(Value::String(message)) if message.contains("invalid args") => {}
                    Ok(_)
                        if for_every_account.contains(&command.as_str())
                            && omitted == "accountId" => {}
                    other => panic!("{command} did not require the argument {omitted}: {other:?}"),
                }
            }
        }

        drop(window);
        drop(app);
        drop(prism);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

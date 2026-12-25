//! Checking for and installing app updates, and the background loop that
//! announces a new version once.

use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use prism_core::model::{CommandError, Update};
use tauri::{AppHandle, Emitter, Runtime, State};
use tauri_plugin_updater::UpdaterExt;
use tokio::sync::Mutex as AsyncMutex;
use tokio::time::{Instant, sleep};

use crate::window;

pub(crate) const UPDATE_AVAILABLE: &str = "update-available";

const WARMUP: Duration = Duration::from_secs(60);
const INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
const POLL: Duration = Duration::from_secs(60);

pub type CheckFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Option<Update>, String>> + Send + 'a>>;

pub type InstallFuture<'a> = Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;

/// The updater plugin behind a small seam, so the loop and install guard can
/// be tested without an update server.
pub trait UpdateService: Send + Sync {
    fn check(&self) -> CheckFuture<'_>;
    fn install(&self) -> InstallFuture<'_>;
    fn restart(&self);
}

struct PluginUpdates<R: Runtime> {
    app: AppHandle<R>,
}

impl<R: Runtime> UpdateService for PluginUpdates<R> {
    fn check(&self) -> CheckFuture<'_> {
        let app = self.app.clone();
        Box::pin(async move {
            let updater = app.updater().map_err(|err| err.to_string())?;
            let update = updater.check().await.map_err(|err| err.to_string())?;
            Ok(update.map(|update| Update {
                version: update.version,
                notes: update.body,
            }))
        })
    }

    fn install(&self) -> InstallFuture<'_> {
        let app = self.app.clone();
        Box::pin(async move {
            // This only runs on Windows, where the installer ends PRism.
            let closing = app.clone();
            let updater = app
                .updater_builder()
                .on_before_exit(move || {
                    window::save_state(&closing);
                    closing.cleanup_before_exit();
                })
                .build()
                .map_err(|err| err.to_string())?;
            let update = updater
                .check()
                .await
                .map_err(|err| err.to_string())?
                .ok_or_else(|| "no update is available".to_string())?;
            let package = update
                .download(|_, _| {}, || {})
                .await
                .map_err(|err| err.to_string())?;
            // On Linux this waits for a password.
            tauri::async_runtime::spawn_blocking(move || install_package(&update, &package))
                .await
                .map_err(|err| err.to_string())?
        })
    }

    fn restart(&self) {
        #[cfg(target_os = "macos")]
        restart_in_front(&self.app);
        self.app.restart();
    }
}

/// Starts the installed version and ends this one. Tauri's own restart does that
/// in the background, and macOS then leaves the window behind the others.
///
/// Returns only when it couldn't, so that Tauri's restart can take over.
#[cfg(target_os = "macos")]
fn restart_in_front<R: Runtime>(app: &AppHandle<R>) {
    use tauri::Manager;

    let Ok(program) = tauri::process::current_binary(&app.env()) else {
        return;
    };
    let Some(bundle) = bundle_of(&program) else {
        return;
    };
    window::save_state(app);
    let started = std::process::Command::new("/usr/bin/open")
        .arg("-n")
        .arg(bundle)
        .output();
    match started {
        Ok(output) if output.status.success() => {
            app.cleanup_before_exit();
            std::process::exit(0);
        }
        Ok(output) => {
            let reason = String::from_utf8_lossy(&output.stderr);
            tracing::warn!(reason = reason.trim(), "couldn't start the new version");
        }
        Err(err) => tracing::warn!(%err, "couldn't start the new version"),
    }
}

/// `PRism.app` for `PRism.app/Contents/MacOS/prism`.
#[cfg(target_os = "macos")]
fn bundle_of(program: &std::path::Path) -> Option<&std::path::Path> {
    program
        .ancestors()
        .nth(3)
        .filter(|path| path.extension().is_some_and(|extension| extension == "app"))
}

fn install_package(update: &tauri_plugin_updater::Update, package: &[u8]) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    if crate::rpm::is_how_prism_was_installed() {
        return crate::rpm::install(package);
    }
    update.install(package).map_err(|err| err.to_string())
}

pub struct Updates<R: Runtime> {
    app: AppHandle<R>,
    service: Arc<dyn UpdateService>,
    announced: Mutex<HashSet<String>>,
    install_lock: AsyncMutex<()>,
    installed: AtomicBool,
}

impl<R: Runtime> Updates<R> {
    pub fn new(app: AppHandle<R>) -> Self {
        let service = Arc::new(PluginUpdates { app: app.clone() });
        Self::with_service(app, service)
    }

    pub(crate) fn with_service(app: AppHandle<R>, service: Arc<dyn UpdateService>) -> Self {
        Self {
            app,
            service,
            announced: Mutex::new(HashSet::new()),
            install_lock: AsyncMutex::new(()),
            installed: AtomicBool::new(false),
        }
    }

    pub async fn check(&self) -> Result<Option<Update>, CommandError> {
        match self.service.check().await {
            Ok(Some(update)) => {
                self.announce(&update);
                Ok(Some(update))
            }
            Ok(None) => Ok(None),
            Err(err) => {
                tracing::warn!(%err, "couldn't check for an update");
                Err(CommandError::Internal)
            }
        }
    }

    fn announce(&self, update: &Update) {
        let first_time = self
            .announced
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .insert(update.version.clone());
        if !first_time {
            return;
        }
        if let Err(err) = self.app.emit(UPDATE_AVAILABLE, update.clone()) {
            tracing::warn!(%err, "couldn't tell the window about an update");
        }
    }

    pub async fn install(&self) -> Result<(), CommandError> {
        let _guard = self.install_lock.lock().await;
        if self.installed.load(Ordering::SeqCst) {
            return Ok(());
        }
        match self.service.install().await {
            Ok(()) => {
                self.installed.store(true, Ordering::SeqCst);
                self.service.restart();
                Ok(())
            }
            Err(err) => {
                tracing::warn!(%err, "couldn't install the update");
                Err(CommandError::Internal)
            }
        }
    }
}

/// Checks a minute after startup and then every six hours while the setting is
/// on. Polls the setting every minute so turning it on checks within a minute.
pub async fn run_loop<R, S, Fut>(updates: Arc<Updates<R>>, enabled: S)
where
    R: Runtime,
    S: Fn() -> Fut,
    Fut: Future<Output = bool>,
{
    sleep(WARMUP).await;
    let mut was_enabled = false;
    let mut next_check: Option<Instant> = None;
    loop {
        let on = enabled().await;
        let now = Instant::now();
        let due = on && (!was_enabled || next_check.is_none_or(|at| now >= at));
        if due {
            let _ = updates.check().await;
            next_check = Some(Instant::now() + INTERVAL);
        }
        was_enabled = on;
        let wait = match next_check {
            Some(at) if on => at.saturating_duration_since(Instant::now()).min(POLL),
            _ => POLL,
        };
        sleep(wait).await;
    }
}

#[tauri::command]
pub async fn check_for_update<R: Runtime>(
    _app: AppHandle<R>,
    updates: State<'_, Arc<Updates<R>>>,
) -> Result<Option<Update>, CommandError> {
    let updates = Arc::clone(updates.inner());
    updates.check().await
}

#[tauri::command]
pub async fn install_update<R: Runtime>(
    _app: AppHandle<R>,
    updates: State<'_, Arc<Updates<R>>>,
) -> Result<(), CommandError> {
    let updates = Arc::clone(updates.inner());
    updates.install().await
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::atomic::AtomicUsize;

    use tauri::Listener;
    use tauri::test::{MockRuntime, mock_app};
    use tokio::sync::Notify;

    use super::*;

    struct FakeService {
        checks: Mutex<VecDeque<Result<Option<Update>, String>>>,
        check_count: AtomicUsize,
        install_count: AtomicUsize,
        restarts: AtomicUsize,
        install_started: Notify,
        release_install: Notify,
        wait_for_release: bool,
    }

    impl FakeService {
        fn new(checks: Vec<Result<Option<Update>, String>>) -> Arc<Self> {
            Arc::new(Self {
                checks: Mutex::new(checks.into()),
                check_count: AtomicUsize::new(0),
                install_count: AtomicUsize::new(0),
                restarts: AtomicUsize::new(0),
                install_started: Notify::new(),
                release_install: Notify::new(),
                wait_for_release: false,
            })
        }

        fn blocking_install() -> Arc<Self> {
            Arc::new(Self {
                checks: Mutex::new(VecDeque::new()),
                check_count: AtomicUsize::new(0),
                install_count: AtomicUsize::new(0),
                restarts: AtomicUsize::new(0),
                install_started: Notify::new(),
                release_install: Notify::new(),
                wait_for_release: true,
            })
        }
    }

    impl UpdateService for FakeService {
        fn check(&self) -> CheckFuture<'_> {
            Box::pin(async move {
                self.check_count.fetch_add(1, Ordering::SeqCst);
                self.checks.lock().unwrap().pop_front().unwrap_or(Ok(None))
            })
        }

        fn install(&self) -> InstallFuture<'_> {
            Box::pin(async move {
                self.install_count.fetch_add(1, Ordering::SeqCst);
                self.install_started.notify_one();
                if self.wait_for_release {
                    self.release_install.notified().await;
                }
                Ok(())
            })
        }

        fn restart(&self) {
            self.restarts.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn update(version: &str) -> Update {
        Update {
            version: version.into(),
            notes: Some("Notes".into()),
        }
    }

    fn updates(
        app: &AppHandle<MockRuntime>,
        service: Arc<FakeService>,
    ) -> Arc<Updates<MockRuntime>> {
        Arc::new(Updates::with_service(app.clone(), service))
    }

    fn capture(app: &AppHandle<MockRuntime>) -> Arc<Mutex<Vec<serde_json::Value>>> {
        let payloads = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&payloads);
        app.listen(UPDATE_AVAILABLE, move |event| {
            sink.lock()
                .unwrap()
                .push(serde_json::from_str(event.payload()).unwrap());
        });
        payloads
    }

    fn enabled_flag(flag: Arc<AtomicBool>) -> impl Fn() -> std::future::Ready<bool> {
        move || std::future::ready(flag.load(Ordering::SeqCst))
    }

    async fn settle() {
        for _ in 0..20 {
            tokio::task::yield_now().await;
        }
    }

    async fn advance(duration: Duration) {
        tokio::time::advance(duration).await;
        settle().await;
    }

    #[tokio::test(start_paused = true)]
    async fn the_loop_checks_a_minute_after_start_and_then_every_six_hours() {
        let app = mock_app();
        let service = FakeService::new(vec![Ok(None), Ok(None), Ok(None)]);
        let updates = updates(app.handle(), Arc::clone(&service));
        let flag = Arc::new(AtomicBool::new(true));
        let task = tokio::spawn(run_loop(
            Arc::clone(&updates),
            enabled_flag(Arc::clone(&flag)),
        ));
        settle().await;

        advance(Duration::from_secs(59)).await;
        assert_eq!(service.check_count.load(Ordering::SeqCst), 0);
        advance(Duration::from_secs(1)).await;
        assert_eq!(service.check_count.load(Ordering::SeqCst), 1);
        advance(INTERVAL - Duration::from_secs(1)).await;
        assert_eq!(service.check_count.load(Ordering::SeqCst), 1);
        advance(Duration::from_secs(1)).await;
        assert_eq!(service.check_count.load(Ordering::SeqCst), 2);
        advance(INTERVAL).await;
        assert_eq!(service.check_count.load(Ordering::SeqCst), 3);

        task.abort();
    }

    #[tokio::test(start_paused = true)]
    async fn turning_the_setting_on_checks_within_a_minute() {
        let app = mock_app();
        let service = FakeService::new(vec![Ok(None)]);
        let updates = updates(app.handle(), Arc::clone(&service));
        let flag = Arc::new(AtomicBool::new(false));
        let task = tokio::spawn(run_loop(
            Arc::clone(&updates),
            enabled_flag(Arc::clone(&flag)),
        ));
        settle().await;

        advance(Duration::from_secs(2 * 60 * 60)).await;
        assert_eq!(service.check_count.load(Ordering::SeqCst), 0);

        flag.store(true, Ordering::SeqCst);
        advance(Duration::from_secs(59)).await;
        assert_eq!(service.check_count.load(Ordering::SeqCst), 0);
        advance(Duration::from_secs(1)).await;
        assert_eq!(service.check_count.load(Ordering::SeqCst), 1);

        flag.store(false, Ordering::SeqCst);
        advance(INTERVAL).await;
        assert_eq!(service.check_count.load(Ordering::SeqCst), 1);

        task.abort();
    }

    #[tokio::test(start_paused = true)]
    async fn a_new_version_is_announced_once() {
        let app = mock_app();
        let events = capture(app.handle());
        let service = FakeService::new(vec![
            Ok(Some(update("1.0.0"))),
            Ok(Some(update("1.0.0"))),
            Ok(Some(update("1.0.1"))),
        ]);
        let updates = updates(app.handle(), Arc::clone(&service));
        let flag = Arc::new(AtomicBool::new(true));
        let task = tokio::spawn(run_loop(
            Arc::clone(&updates),
            enabled_flag(Arc::clone(&flag)),
        ));
        settle().await;

        advance(Duration::from_secs(60)).await;
        advance(INTERVAL).await;
        advance(INTERVAL).await;

        let versions: Vec<String> = events
            .lock()
            .unwrap()
            .iter()
            .map(|payload| payload["version"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(versions, vec!["1.0.0", "1.0.1"]);
        assert_eq!(
            events.lock().unwrap()[0],
            serde_json::to_value(update("1.0.0")).unwrap()
        );
        task.abort();
    }

    #[tokio::test(start_paused = true)]
    async fn a_failed_check_stays_in_the_log_and_the_loop_carries_on() {
        let app = mock_app();
        let events = capture(app.handle());
        let service = FakeService::new(vec![Err("offline".into()), Ok(Some(update("1.0.0")))]);
        let updates = updates(app.handle(), Arc::clone(&service));
        let flag = Arc::new(AtomicBool::new(true));
        let task = tokio::spawn(run_loop(
            Arc::clone(&updates),
            enabled_flag(Arc::clone(&flag)),
        ));
        settle().await;

        advance(Duration::from_secs(60)).await;
        assert!(events.lock().unwrap().is_empty());
        advance(INTERVAL).await;

        assert_eq!(events.lock().unwrap().len(), 1);
        assert_eq!(service.check_count.load(Ordering::SeqCst), 2);
        task.abort();
    }

    #[tokio::test]
    async fn check_returns_the_update_and_announces_it_once() {
        let app = mock_app();
        let events = capture(app.handle());
        let service = FakeService::new(vec![
            Ok(Some(update("2.0.0"))),
            Ok(Some(update("2.0.0"))),
            Err("offline".into()),
        ]);
        let updates = updates(app.handle(), Arc::clone(&service));

        assert_eq!(updates.check().await.unwrap(), Some(update("2.0.0")));
        assert_eq!(updates.check().await.unwrap(), Some(update("2.0.0")));
        assert_eq!(updates.check().await.unwrap_err(), CommandError::Internal);
        assert_eq!(events.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn installing_twice_at_once_installs_once() {
        let app = mock_app();
        let service = FakeService::blocking_install();
        let updates = updates(app.handle(), Arc::clone(&service));

        let first = {
            let updates = Arc::clone(&updates);
            tokio::spawn(async move { updates.install().await })
        };
        service.install_started.notified().await;
        let second = {
            let updates = Arc::clone(&updates);
            tokio::spawn(async move { updates.install().await })
        };
        settle().await;
        assert!(!second.is_finished());

        service.release_install.notify_one();
        first.await.unwrap().unwrap();
        second.await.unwrap().unwrap();

        assert_eq!(service.install_count.load(Ordering::SeqCst), 1);
        assert_eq!(service.restarts.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn an_install_failure_is_reported() {
        struct Failing;
        impl UpdateService for Failing {
            fn check(&self) -> CheckFuture<'_> {
                Box::pin(async { Ok(None) })
            }
            fn install(&self) -> InstallFuture<'_> {
                Box::pin(async { Err("download failed".into()) })
            }
            fn restart(&self) {}
        }
        let app = mock_app();
        let updates = Arc::new(Updates::with_service(
            app.handle().clone(),
            Arc::new(Failing),
        ));

        assert_eq!(updates.install().await.unwrap_err(), CommandError::Internal);
    }

    #[cfg(target_os = "macos")]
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
                bundle_of(std::path::Path::new(program)),
                bundle.map(std::path::Path::new),
                "{program}"
            );
        }
    }
}

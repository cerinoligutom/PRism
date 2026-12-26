//! The task that runs rounds for one account.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::model::{AccountId, Budget, Progress, Settings, SyncPhase, SyncProblem, Timestamp};
use crate::outlet::Notice;
use crate::sync::error::Failure;
use crate::sync::pace::{self, Cause, Pacing};
use crate::sync::round::{self, RoundContext, RoundOutcome, RoundProblem};
use crate::sync::support::{on_store, without_panicking};
use crate::sync::{Command, Shared};

const MAX_WAIT_SLICE_SECONDS: u64 = 10;

pub(crate) async fn run(
    shared: Arc<Shared>,
    account_id: AccountId,
    commands: mpsc::UnboundedReceiver<Command>,
    cancel: CancellationToken,
) {
    let sync_seconds = load_sync_seconds(&shared, Settings::default().sync_seconds).await;
    let mut task = AccountTask {
        shared,
        account_id,
        commands,
        commands_open: true,
        cancel,
        checked_at: Arc::new(Mutex::new(HashMap::new())),
        sync_seconds,
        pause: Pacing::none(),
        last_cause: None,
        last_round_ended: None,
        last_budget: None,
        jitter: 0,
        round_index: 0,
        problem_streak: 0,
        signed_out_notified: false,
        current_problem: None,
        asked: false,
    };
    task.run().await;
}

struct AccountTask {
    shared: Arc<Shared>,
    account_id: AccountId,
    commands: mpsc::UnboundedReceiver<Command>,
    commands_open: bool,
    cancel: CancellationToken,
    checked_at: Arc<Mutex<HashMap<String, Timestamp>>>,
    sync_seconds: i64,
    pause: Pacing,
    last_cause: Option<Cause>,
    last_round_ended: Option<Timestamp>,
    last_budget: Option<Budget>,
    jitter: i64,
    round_index: u64,
    problem_streak: u32,
    signed_out_notified: bool,
    current_problem: Option<SyncProblem>,
    asked: bool,
}

enum Woke {
    Exit,
    Timer,
    Command(Command),
    Closed,
}

impl AccountTask {
    async fn run(&mut self) {
        let mut start_now = true;
        loop {
            if self.cancel.is_cancelled() {
                break;
            }
            if !start_now && !self.wait().await {
                break;
            }
            let Some((outcome, rerun)) = self.one_round().await else {
                break;
            };
            if self.cancel.is_cancelled() {
                break;
            }
            start_now = self.after_round(outcome, rerun).await;
        }
    }

    async fn one_round(&mut self) -> Option<(RoundOutcome, bool)> {
        self.shared.update_status(self.account_id, |status| {
            status.phase = SyncPhase::Syncing;
            status.next_sync_at = None;
            status.progress = None;
        });
        let store = Arc::clone(&self.shared.store);
        let account_id = self.account_id;
        let account = match on_store(move || store.account(account_id)).await {
            Ok(Some(account)) => account,
            Ok(None) => {
                self.shared.remove_status(account_id);
                return None;
            }
            Err(_) => {
                return Some((failed_before_round(Failure::unexpected(), None), false));
            }
        };
        let github = match (self.shared.connect)(&account) {
            Ok(github) => github,
            Err(error) => {
                return Some((failed_before_round(Failure::github(&error), None), false));
            }
        };
        let progress_shared = Arc::clone(&self.shared);
        let progress = Box::new(move |progress: Progress| {
            progress_shared.update_status(account_id, |status| {
                status.progress = Some(progress);
            });
        });
        let context = RoundContext {
            store: Arc::clone(&self.shared.store),
            board: Arc::clone(&self.shared.board),
            clock: Arc::clone(&self.shared.clock),
            account_id,
            github: Arc::clone(&github),
            cancel: self.cancel.clone(),
            progress,
            checked_at: Arc::clone(&self.checked_at),
        };
        let round = without_panicking(account_id, round::run(context));
        tokio::pin!(round);
        let mut rerun = false;
        let outcome = loop {
            let cancel = self.cancel.clone();
            tokio::select! {
                biased;
                _ = cancel.cancelled() => {
                    let _ = (&mut round).await;
                    return None;
                }
                command = self.commands.recv(), if self.commands_open => {
                    match command {
                        Some(Command::SyncNow) => self.asked = true,
                        Some(Command::SyncAccount) => {
                            self.asked = true;
                            rerun = true;
                        }
                        Some(_) => {}
                        None => self.commands_open = false,
                    }
                }
                result = &mut round => break result,
            }
        };
        let outcome = match outcome {
            Some(outcome) => outcome,
            None => failed_before_round(Failure::unexpected(), None),
        };
        Some((outcome, rerun))
    }

    async fn wait(&mut self) -> bool {
        let cancel = self.cancel.clone();
        let clock = Arc::clone(&self.shared.clock);
        loop {
            if self.cancel.is_cancelled() {
                return false;
            }
            let deadline = self.pause.next_sync_at;
            let clock = Arc::clone(&clock);
            let timer = async move {
                match deadline {
                    Some(at) => {
                        let remaining = at.saturating_sub(clock()).max(0) as u64;
                        tokio::time::sleep(Duration::from_secs(
                            remaining.min(MAX_WAIT_SLICE_SECONDS),
                        ))
                        .await;
                    }
                    None => std::future::pending::<()>().await,
                }
            };
            let woke = tokio::select! {
                biased;
                _ = cancel.cancelled() => Woke::Exit,
                command = self.commands.recv(), if self.commands_open => {
                    match command {
                        Some(command) => Woke::Command(command),
                        None => Woke::Closed,
                    }
                }
                _ = timer => Woke::Timer,
            };
            match woke {
                Woke::Exit => return false,
                Woke::Timer => {
                    if self.pause_has_ended() {
                        return true;
                    }
                }
                Woke::Closed => self.commands_open = false,
                Woke::Command(command) => {
                    if self.handle_command(command).await {
                        return true;
                    }
                }
            }
        }
    }

    fn pause_has_ended(&self) -> bool {
        let Some(deadline) = self.pause.next_sync_at else {
            return false;
        };
        let now = self.now();
        if now >= deadline {
            return true;
        }
        let Some(anchor) = self.last_round_ended else {
            return false;
        };
        deadline.saturating_sub(now) > deadline.saturating_sub(anchor)
    }

    async fn handle_command(&mut self, command: Command) -> bool {
        match command {
            Command::SyncNow => {
                let starts = !self.pause.github_asked_active(self.now());
                self.asked = starts;
                starts
            }
            Command::SyncAccount => {
                self.asked = true;
                true
            }
            Command::Focused => self.focus_starts_round(),
            Command::SettingsChanged => self.settings_changed().await,
        }
    }

    fn focus_starts_round(&self) -> bool {
        if self.sync_seconds == 0 {
            return false;
        }
        let now = self.now();
        if self.pause.github_asked_active(now) {
            return false;
        }
        self.last_round_ended
            .is_some_and(|ended| pace::focus_is_stale(ended, now))
    }

    async fn settings_changed(&mut self) -> bool {
        let fallback = self.sync_seconds;
        self.sync_seconds = load_sync_seconds(&self.shared, fallback).await;
        let Some(cause) = self.last_cause else {
            return false;
        };
        let Some(ended) = self.last_round_ended else {
            return false;
        };
        let pacing = pace::pace(
            cause,
            self.sync_seconds,
            ended,
            self.last_budget,
            self.jitter,
        );
        let now = self.now();
        if pacing.next_sync_at.is_some_and(|due| due <= now) {
            self.pause = pacing;
            return true;
        }
        self.pause = pacing;
        let next = pacing.next_sync_at;
        self.shared
            .update_status(self.account_id, |status| status.next_sync_at = next);
        false
    }

    async fn after_round(&mut self, outcome: RoundOutcome, rerun: bool) -> bool {
        let now = self.now();
        let new_problem = if outcome.complete {
            None
        } else {
            Some(
                outcome
                    .problem
                    .as_ref()
                    .map(|problem| problem.problem)
                    .unwrap_or(SyncProblem::Unexpected),
            )
        };
        self.log_problem(new_problem);
        self.notice_signed_out(outcome.complete, new_problem).await;
        let fallback = self.sync_seconds;
        self.sync_seconds = load_sync_seconds(&self.shared, fallback).await;
        if outcome.complete {
            self.problem_streak = 0;
        } else {
            self.problem_streak = self.problem_streak.saturating_add(1);
        }
        let problem = new_problem.filter(|problem| self.shows_problem(*problem));
        let cause = self.cause_for(&outcome);
        self.jitter = pace::jitter_percent(self.account_id, self.round_index);
        self.round_index = self.round_index.saturating_add(1);
        let anchor = outcome.synced_at.unwrap_or(now);
        let pacing = pace::pace(
            cause,
            self.sync_seconds,
            anchor,
            outcome.budget,
            self.jitter,
        );
        self.last_round_ended = Some(anchor);
        self.last_cause = Some(cause);
        self.last_budget = outcome.budget;
        self.pause = pacing;
        let next_sync_at = if rerun { None } else { pacing.next_sync_at };
        self.asked = rerun;
        let complete = outcome.complete;
        let unreadable = outcome.unreadable;
        let budget = outcome.budget;
        let synced_at = outcome.synced_at;
        self.shared.update_status(self.account_id, |status| {
            status.phase = SyncPhase::Waiting;
            status.next_sync_at = next_sync_at;
            status.progress = None;
            status.problem = problem;
            if complete {
                status.unreadable = unreadable;
                status.budget = budget;
            }
            if let Some(at) = synced_at {
                status.last_synced_at = Some(at);
            }
        });
        rerun
    }

    /// One failed request is over by the time anybody reads about it, so the
    /// first failure of a round that PRism started by itself isn't shown.
    fn shows_problem(&self, problem: SyncProblem) -> bool {
        let transient = matches!(
            problem,
            SyncProblem::Offline | SyncProblem::Outage | SyncProblem::Unexpected
        );
        !transient || self.asked || self.sync_seconds == 0 || self.problem_streak > 1
    }

    fn cause_for(&self, outcome: &RoundOutcome) -> Cause {
        match (outcome.complete, &outcome.problem) {
            (true, _) => Cause::Complete,
            (false, Some(problem)) if problem.problem == SyncProblem::RateLimited => {
                Cause::RateLimited {
                    retry_after: problem.retry_after,
                }
            }
            (false, Some(problem)) => Cause::Problem {
                problem: problem.problem,
                streak: self.problem_streak.max(1),
            },
            (false, None) => Cause::Problem {
                problem: SyncProblem::Unexpected,
                streak: self.problem_streak.max(1),
            },
        }
    }

    fn log_problem(&mut self, new_problem: Option<SyncProblem>) {
        match (self.current_problem, new_problem) {
            (None, Some(problem)) => {
                tracing::warn!(
                    account_id = self.account_id,
                    problem = ?problem,
                    "sync problem started"
                );
            }
            (Some(old), Some(problem)) if old != problem => {
                tracing::warn!(
                    account_id = self.account_id,
                    previous = ?old,
                    problem = ?problem,
                    "sync problem changed"
                );
            }
            (Some(problem), None) => {
                tracing::info!(
                    account_id = self.account_id,
                    problem = ?problem,
                    "sync problem over"
                );
            }
            _ => {}
        }
        self.current_problem = new_problem;
    }

    async fn notice_signed_out(&mut self, complete: bool, problem: Option<SyncProblem>) {
        if complete {
            self.signed_out_notified = false;
            return;
        }
        if problem != Some(SyncProblem::SignedOut) || self.signed_out_notified {
            return;
        }
        let store = Arc::clone(&self.shared.store);
        let account_id = self.account_id;
        let login = match on_store(move || {
            let settings = store.settings()?;
            if !settings.notifications {
                return Ok(None);
            }
            Ok(store.account(account_id)?.map(|account| account.login))
        })
        .await
        {
            Ok(Some(login)) => login,
            _ => return,
        };
        self.shared.outlet.notify(&[Notice {
            title: format!("{login} is signed out"),
            body: "PRism can't look for changes in this account until you sign in again.".into(),
            opens: None,
        }]);
        self.signed_out_notified = true;
    }

    fn now(&self) -> Timestamp {
        (self.shared.clock)()
    }
}

async fn load_sync_seconds(shared: &Arc<Shared>, fallback: i64) -> i64 {
    let store = Arc::clone(&shared.store);
    match on_store(move || store.settings()).await {
        Ok(settings) => settings.sync_seconds,
        Err(_) => fallback,
    }
}

fn failed_before_round(failure: Failure, budget: Option<Budget>) -> RoundOutcome {
    RoundOutcome {
        complete: false,
        problem: Some(RoundProblem {
            problem: failure.problem,
            retry_after: failure.retry_after,
        }),
        unreadable: Vec::new(),
        budget,
        synced_at: None,
    }
}

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::board::Board;
use crate::clock::Clock;
use crate::model::{
    Account, AccountId, Bodies, Fetched, Found, HistoryStatus, Person, PullRequest, PullRequestKey,
    Settings, SyncStatus, Timestamp,
};
use crate::outlet::{Notice, Outlet, Shortlist};
use crate::store::{NewAccount, Store};
use crate::sync::GitHub;

mod fake;
mod history;
mod pace;
mod plan;
mod problems;
mod round;
mod round_failures;
mod signed_out;
mod tasks;

pub(crate) use fake::{Call, Fake, Fault, Step};

pub(crate) type FakeMap = Arc<Mutex<HashMap<String, Result<Arc<Fake>, Fault>>>>;

pub(crate) const BASE: Timestamp = 1_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Event {
    InboxChanged { revision: i64, new_count: i64 },
    Notify(Vec<Notice>),
    SyncChanged(Vec<SyncStatus>),
    HistoryChanged(Vec<HistoryStatus>),
}

#[derive(Default)]
pub(crate) struct RecordingOutlet {
    pub(crate) events: Mutex<Vec<Event>>,
}

impl Outlet for RecordingOutlet {
    fn inbox_changed(&self, revision: i64, new_count: i64, _shortlist: Option<&Shortlist>) {
        self.events.lock().unwrap().push(Event::InboxChanged {
            revision,
            new_count,
        });
    }

    fn sync_changed(&self, statuses: &[SyncStatus]) {
        self.events
            .lock()
            .unwrap()
            .push(Event::SyncChanged(statuses.to_vec()));
    }

    fn history_changed(&self, statuses: &[HistoryStatus]) {
        self.events
            .lock()
            .unwrap()
            .push(Event::HistoryChanged(statuses.to_vec()));
    }

    fn notify(&self, notices: &[Notice]) {
        self.events
            .lock()
            .unwrap()
            .push(Event::Notify(notices.to_vec()));
    }
}

impl RecordingOutlet {
    pub(crate) fn events(&self) -> Vec<Event> {
        self.events.lock().unwrap().clone()
    }

    pub(crate) fn take(&self) -> Vec<Event> {
        std::mem::take(&mut *self.events.lock().unwrap())
    }

    pub(crate) fn inbox_changes(&self) -> usize {
        self.events
            .lock()
            .unwrap()
            .iter()
            .filter(|event| matches!(event, Event::InboxChanged { .. }))
            .count()
    }

    pub(crate) fn notices(&self) -> Vec<Notice> {
        self.events
            .lock()
            .unwrap()
            .iter()
            .filter_map(|event| match event {
                Event::Notify(notices) => Some(notices.clone()),
                _ => None,
            })
            .flatten()
            .collect()
    }
}

pub(crate) struct Harness {
    pub(crate) store: Arc<Store>,
    pub(crate) board: Arc<Board>,
    pub(crate) outlet: Arc<RecordingOutlet>,
    pub(crate) clock: Clock,
    pub(crate) base: Timestamp,
    offset: Arc<AtomicI64>,
}

impl Harness {
    pub(crate) fn new() -> Self {
        let store = Arc::new(Store::in_memory());
        let outlet = Arc::new(RecordingOutlet::default());
        let base = BASE;
        let start = tokio::time::Instant::now();
        let offset = Arc::new(AtomicI64::new(0));
        let offset_value = Arc::clone(&offset);
        let clock: Clock = Arc::new(move || {
            base.saturating_add(start.elapsed().as_secs() as i64)
                .saturating_add(offset_value.load(Ordering::SeqCst))
        });
        let board = Arc::new(Board::new(
            Arc::clone(&store),
            outlet.clone(),
            Arc::clone(&clock),
        ));
        Self {
            store,
            board,
            outlet,
            clock,
            base,
            offset,
        }
    }

    pub(crate) fn now(&self) -> Timestamp {
        (self.clock)()
    }

    pub(crate) async fn advance(&self, seconds: u64) {
        tokio::time::advance(Duration::from_secs(seconds)).await;
    }

    pub(crate) fn jump_clock(&self, seconds: i64) {
        self.offset.fetch_add(seconds, Ordering::SeqCst);
    }

    pub(crate) fn account(&self, login: &str) -> Account {
        self.store
            .add_account(
                &NewAccount {
                    login: login.into(),
                    label: login.into(),
                    avatar_url: None,
                    scopes: vec!["repo".into()],
                },
                BASE,
            )
            .unwrap()
    }

    pub(crate) fn synced_account(&self, login: &str) -> Account {
        let account = self.account(login);
        self.store.finish_sync(account.id, BASE).unwrap();
        account
    }

    pub(crate) fn save(&self, account_id: AccountId, pull_request: PullRequest) {
        self.save_at(account_id, pull_request, BASE);
    }

    pub(crate) fn save_at(&self, account_id: AccountId, pull_request: PullRequest, at: Timestamp) {
        let fetched = Fetched {
            bodies: bodies(),
            pull_request,
        };
        self.store.save_fetched(account_id, &[fetched], at).unwrap();
    }

    pub(crate) fn save_found(&self, account_id: AccountId, id: &str, found: Found) {
        self.store
            .save_found(account_id, &[(id.into(), found)])
            .unwrap();
    }

    pub(crate) fn settings(&self, settings: Settings) {
        self.store.save_settings(settings).unwrap();
    }

    pub(crate) fn key(&self, account_id: AccountId, id: &str) -> PullRequestKey {
        PullRequestKey {
            account_id,
            id: id.into(),
        }
    }

    pub(crate) fn connect(fakes: FakeMap) -> crate::sync::Connect {
        Arc::new(move |account: &Account| {
            let guard = fakes.lock().unwrap();
            match guard.get(&account.login) {
                Some(Ok(fake)) => Ok(Arc::clone(fake) as Arc<dyn GitHub>),
                Some(Err(fault)) => Err(fault.error_now()),
                None => Err(crate::github::GitHubError::Unauthorized),
            }
        })
    }
}

pub(crate) fn bodies() -> Bodies {
    Bodies {
        description: "<p>description</p>".into(),
        ..Bodies::default()
    }
}

pub(crate) fn viewer(login: &str) -> Person {
    Person {
        login: login.into(),
        avatar_url: None,
        is_bot: false,
    }
}

pub(crate) async fn wait_for(condition: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if condition() {
            return;
        }
        assert!(Instant::now() < deadline, "condition never became true");
        tokio::task::yield_now().await;
    }
}

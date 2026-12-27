use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

use crate::board::Board;
use crate::clock::Clock;
use crate::model::{
    Account, AccountId, Ask, AskKind, Bodies, CheckCounts, Comment, Fetched, HistoryStatus, Lists,
    Person, PullRequest, PullRequestKey, Row, Section, Settings, State, Status, SyncStatus,
    ThreadCounts, Timestamp,
};
use crate::outlet::{Notice, Outlet, Shortlist};
use crate::store::{NewAccount, Store};
use crate::testing::{YOU, comment, person, pull_request, thread};

mod notices;
mod sections;
mod settings;
mod shortlist;

const BASE: Timestamp = 1_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Event {
    InboxChanged { revision: i64, new_count: i64 },
    Notify(Vec<Notice>),
    SyncChanged(Vec<SyncStatus>),
    HistoryChanged(Vec<HistoryStatus>),
}

#[derive(Default)]
pub(super) struct RecordingOutlet {
    pub(super) events: Mutex<Vec<Event>>,
    shortlist: Mutex<Option<Option<Shortlist>>>,
}

impl Outlet for RecordingOutlet {
    fn inbox_changed(&self, revision: i64, new_count: i64, shortlist: Option<&Shortlist>) {
        *self.shortlist.lock().unwrap() = Some(shortlist.cloned());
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
    pub(super) fn take(&self) -> Vec<Event> {
        std::mem::take(&mut *self.events.lock().unwrap())
    }

    pub(super) fn events(&self) -> Vec<Event> {
        self.events.lock().unwrap().clone()
    }

    pub(super) fn last_shortlist(&self) -> Option<Shortlist> {
        self.shortlist.lock().unwrap().clone().flatten()
    }
}

pub(super) struct Harness {
    pub(super) store: Arc<Store>,
    pub(super) outlet: Arc<RecordingOutlet>,
    pub(super) board: Arc<Board>,
}

impl Harness {
    pub(super) fn new() -> Self {
        let store = Arc::new(Store::in_memory());
        let outlet = Arc::new(RecordingOutlet::default());
        let clock = Arc::new(AtomicI64::new(BASE));
        let clock_value = Arc::clone(&clock);
        let clock_closure: Clock = Arc::new(move || clock_value.load(Ordering::SeqCst));
        let board = Arc::new(Board::new(
            Arc::clone(&store),
            outlet.clone(),
            clock_closure,
        ));
        Self {
            store,
            outlet,
            board,
        }
    }

    pub(super) fn account(&self, login: &str) -> Account {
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

    pub(super) fn synced_account(&self, login: &str) -> Account {
        let account = self.account(login);
        self.store.finish_sync(account.id, BASE).unwrap();
        account
    }

    pub(super) fn save(&self, account_id: AccountId, pull_request: PullRequest) {
        let fetched = Fetched {
            bodies: Bodies {
                description: "<p>description</p>".into(),
                ..Bodies::default()
            },
            pull_request,
        };
        self.store
            .save_fetched(account_id, &[fetched], BASE)
            .unwrap();
    }
}

pub(super) fn key(account_id: AccountId, id: &str) -> PullRequestKey {
    PullRequestKey {
        account_id,
        id: id.into(),
    }
}

pub(super) fn mention_pr(id: &str, author: &str, at: Timestamp, text: &str) -> PullRequest {
    let mut pr = pull_request(id, author);
    pr.updated_at = at;
    let mut comment = Comment {
        excerpt: text.into(),
        ..comment("C_1", "ben", at)
    };
    comment.mentions_you = true;
    let mut review_thread = thread("T_1", vec![comment]);
    review_thread.path = "src/worker.rs".into();
    review_thread.line = Some(142);
    pr.threads = vec![review_thread];
    pr
}

pub(super) fn ask(key: &str, kind: AskKind) -> Ask {
    Ask {
        key: key.into(),
        kind,
        person: Some(person("ben")),
        at: BASE,
        is_new: true,
        thread: None,
        comment: None,
        path: None,
        line: None,
        excerpt: Some("An excerpt".into()),
        count: 1,
        names: Vec::new(),
        url: "https://github.com/acme/web/pull/1".into(),
    }
}

pub(super) fn row(id: &str, title: &str, asks: Vec<Ask>) -> Row {
    Row {
        key: key(1, id),
        owner: "acme".into(),
        repo: "web".into(),
        number: 482,
        url: "https://github.com/acme/web/pull/482".into(),
        title: title.into(),
        author: None,
        is_yours: false,
        section: Some(Section::NeedsReview),
        asks,
        is_new: true,
        waiting: Vec::new(),
        state: State::Open,
        status: Status::InReview,
        status_since: 0,
        lists: Lists::default(),
        reviewers: Vec::new(),
        threads: ThreadCounts::default(),
        checks: CheckCounts {
            state: crate::model::CheckState::None,
            total: 0,
            passed: 0,
            failed: 0,
            running: 0,
        },
        has_conflicts: false,
        auto_merge: false,
        queue: None,
        stack: None,
        labels: Vec::new(),
        assignees: Vec::new(),
        base_branch: "main".into(),
        head_branch: "branch".into(),
        additions: 0,
        deletions: 0,
        changed_files: 0,
        comments: 0,
        opened_at: 0,
        updated_at: 0,
        closed_at: None,
        archived_at: None,
        is_duplicate: false,
    }
}

#[test]
fn the_inbox_starts_empty_and_publishes_in_revision_order() {
    let harness = Harness::new();
    let ada = harness.synced_account("ada");
    assert_eq!(harness.board.inbox().revision, 0);
    assert!(harness.board.inbox().rows.is_empty());

    harness.save(ada.id, mention_pr("PR_1", YOU, BASE - 10, "hello"));
    harness.board.publish().unwrap();
    harness.board.publish().unwrap();

    let events = harness.outlet.take();
    let inbox_events: Vec<Event> = events
        .iter()
        .filter(|event| matches!(event, Event::InboxChanged { .. }))
        .cloned()
        .collect();
    assert_eq!(
        inbox_events,
        vec![
            Event::InboxChanged {
                revision: 1,
                new_count: 1
            },
            Event::InboxChanged {
                revision: 2,
                new_count: 1
            },
        ]
    );
    assert_eq!(events[0], inbox_events[0]);
    assert!(matches!(events[1], Event::Notify(_)));
    assert_eq!(events[2], inbox_events[1]);
    assert_eq!(harness.board.inbox().revision, 2);
}

#[test]
fn the_first_sync_fills_the_inbox_without_dots_or_notices() {
    let harness = Harness::new();
    let ada = harness.account("ada");
    harness.save(ada.id, mention_pr("PR_1", YOU, BASE - 10, "hello"));

    harness.board.publish().unwrap();

    let inbox = harness.board.inbox();
    assert_eq!(inbox.rows.len(), 1);
    assert!(!inbox.rows[0].is_new);
    assert_eq!(inbox.new_count, 0);
    assert!(inbox.rows[0].asks.iter().all(|ask| !ask.is_new));
    assert!(
        harness
            .outlet
            .take()
            .iter()
            .all(|event| !matches!(event, Event::Notify(_)))
    );
}

#[test]
fn a_new_ask_raises_one_notice_and_the_same_ask_again_none() {
    let harness = Harness::new();
    let ada = harness.synced_account("ada");
    harness.board.publish().unwrap();
    harness.outlet.take();
    harness.save(ada.id, mention_pr("PR_1", YOU, BASE - 5, "hello there"));
    harness.board.publish().unwrap();

    let events = harness.outlet.take();
    let notices: Vec<&Notice> = events
        .iter()
        .filter_map(|event| match event {
            Event::Notify(notices) => Some(notices),
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].title, "ben mentioned you in worker.rs:142");
    assert_eq!(notices[0].body, "Add a thing (acme/web #1)\nhello there");
    assert_eq!(
        notices[0].opens,
        Some(crate::model::OpenPullRequest {
            pull_request: key(ada.id, "PR_1"),
            ask: Some("thread:T_1:C_1".into()),
        })
    );

    harness.board.publish().unwrap();
    assert!(
        harness
            .outlet
            .take()
            .iter()
            .all(|event| !matches!(event, Event::Notify(_)))
    );
}

#[test]
fn an_ask_from_two_days_ago_has_a_dot_but_no_notice() {
    let harness = Harness::new();
    let ada = harness.synced_account("ada");
    harness.board.publish().unwrap();
    harness.save(
        ada.id,
        mention_pr("PR_1", YOU, BASE - 2 * 86_400, "old news"),
    );
    harness.board.publish().unwrap();

    let inbox = harness.board.inbox();
    assert_eq!(inbox.new_count, 1);
    assert!(inbox.rows[0].is_new);
    assert!(
        harness
            .outlet
            .take()
            .iter()
            .all(|event| !matches!(event, Event::Notify(_)))
    );
}

#[test]
fn marks_and_archive_apply_to_every_account_with_the_same_pull_request() {
    let harness = Harness::new();
    let first = harness.synced_account("ada");
    let second = harness.synced_account("grace");
    let pr = mention_pr("PR_1", YOU, BASE - 10, "hello");
    harness.save(first.id, pr.clone());
    harness.save(second.id, pr);
    harness.board.publish().unwrap();
    assert_eq!(harness.board.inbox().rows.len(), 2);
    let ask_key = harness.board.inbox().rows[0].asks[0].key.clone();

    harness
        .board
        .mark_seen(&key(first.id, "PR_1"), std::slice::from_ref(&ask_key))
        .unwrap();
    let inbox = harness.board.inbox();
    assert_eq!(inbox.new_count, 0);
    assert!(inbox.rows.iter().all(|row| !row.is_new));
    for account in [first.id, second.id] {
        assert!(harness.store.marks(account).unwrap()["PR_1"][&ask_key].seen);
    }

    harness
        .board
        .mark_done(&key(second.id, "PR_1"), std::slice::from_ref(&ask_key))
        .unwrap();
    for account in [first.id, second.id] {
        assert!(harness.store.marks(account).unwrap()["PR_1"][&ask_key].done);
    }
    harness
        .board
        .undo_done(&key(first.id, "PR_1"), std::slice::from_ref(&ask_key))
        .unwrap();
    for account in [first.id, second.id] {
        let mark = harness.store.marks(account).unwrap()["PR_1"][&ask_key];
        assert!(!mark.done);
        assert!(mark.seen);
    }

    harness
        .board
        .set_archived(&[key(first.id, "PR_1")], true)
        .unwrap();
    assert!(harness.board.inbox().rows.is_empty());
    for account in [first.id, second.id] {
        assert!(harness.store.known(account).unwrap()[0].is_archived);
    }
    let archive = harness.board.archive().unwrap();
    assert_eq!(archive.len(), 2);
    assert_eq!(archive.iter().filter(|row| !row.is_duplicate).count(), 1);

    harness
        .board
        .set_archived(&[key(second.id, "PR_1")], false)
        .unwrap();
    assert_eq!(harness.board.inbox().rows.len(), 2);
    for account in [first.id, second.id] {
        assert!(!harness.store.known(account).unwrap()[0].is_archived);
    }
}

#[test]
fn mark_all_seen_clears_every_dot() {
    let harness = Harness::new();
    let ada = harness.synced_account("ada");
    harness.board.publish().unwrap();
    harness.save(ada.id, mention_pr("PR_1", YOU, BASE - 10, "hello"));
    harness.board.publish().unwrap();
    assert_eq!(harness.board.inbox().new_count, 1);

    harness.board.mark_all_seen(None).unwrap();
    assert_eq!(harness.board.inbox().new_count, 0);
}

#[test]
fn mark_all_seen_for_one_account_clears_shared_pull_requests_only() {
    let harness = Harness::new();
    let ada = harness.synced_account("ada");
    let grace = harness.synced_account("grace");
    harness.board.publish().unwrap();
    let shared = mention_pr("PR_1", YOU, BASE - 10, "hello");
    harness.save(ada.id, shared.clone());
    harness.save(grace.id, shared);
    harness.save(grace.id, mention_pr("PR_2", YOU, BASE - 10, "other"));
    harness.board.publish().unwrap();
    let inbox = harness.board.inbox();
    let shared_ask = inbox
        .rows
        .iter()
        .find(|row| row.key.id == "PR_1")
        .unwrap()
        .asks[0]
        .key
        .clone();
    let other_ask = inbox
        .rows
        .iter()
        .find(|row| row.key.id == "PR_2")
        .unwrap()
        .asks[0]
        .key
        .clone();

    harness.board.mark_all_seen(Some(ada.id)).unwrap();

    for account in [ada.id, grace.id] {
        assert!(harness.store.marks(account).unwrap()["PR_1"][&shared_ask].seen);
    }
    assert!(!harness.store.marks(grace.id).unwrap()["PR_2"][&other_ask].seen);
    assert_eq!(harness.board.inbox().new_count, 1);

    harness.board.mark_all_seen(Some(grace.id)).unwrap();
    assert_eq!(harness.board.inbox().new_count, 0);
}

#[test]
fn settings_turn_a_signal_off_and_on() {
    let harness = Harness::new();
    let ada = harness.synced_account("ada");
    harness.save(ada.id, mention_pr("PR_1", YOU, BASE - 10, "hello"));
    let mut settings = Settings {
        signals: crate::model::Signals {
            conversations: false,
            ..Settings::default().signals
        },
        notifications: false,
        ..Settings::default()
    };
    harness.board.save_settings(settings.clone()).unwrap();
    assert_eq!(harness.board.inbox().new_count, 0);
    assert!(
        harness
            .outlet
            .take()
            .iter()
            .all(|event| !matches!(event, Event::Notify(_)))
    );

    settings.signals.conversations = true;
    settings.notifications = true;
    let saved = harness.board.save_settings(settings).unwrap();
    assert!(saved.signals.conversations);
    assert_eq!(harness.board.inbox().new_count, 1);
}

#[test]
fn two_threads_publishing_at_once_stay_in_order() {
    let harness = Harness::new();
    let ada = harness.synced_account("ada");
    harness.save(ada.id, mention_pr("PR_1", YOU, BASE - 10, "hello"));
    let barrier = Arc::new(std::sync::Barrier::new(3));
    let mut workers = Vec::new();
    for _ in 0..2 {
        let board = Arc::clone(&harness.board);
        let barrier = Arc::clone(&barrier);
        workers.push(std::thread::spawn(move || {
            barrier.wait();
            board.publish().unwrap();
        }));
    }
    barrier.wait();
    for worker in workers {
        worker.join().unwrap();
    }
    let revisions: Vec<i64> = harness
        .outlet
        .events()
        .into_iter()
        .filter_map(|event| match event {
            Event::InboxChanged { revision, .. } => Some(revision),
            _ => None,
        })
        .collect();
    assert_eq!(revisions, vec![1, 2]);
    assert_eq!(harness.board.inbox().revision, 2);
}

#[test]
fn detail_uses_the_stored_bodies_and_marks() {
    let harness = Harness::new();
    let ada = harness.synced_account("ada");
    harness.save(ada.id, mention_pr("PR_1", YOU, BASE - 10, "hello"));
    harness.board.publish().unwrap();
    let detail = harness.board.detail(&key(ada.id, "PR_1")).unwrap().unwrap();
    assert_eq!(detail.description, "<p>description</p>");
    assert_eq!(detail.row.key, key(ada.id, "PR_1"));
    assert_eq!(detail.row.title, "Add a thing");
    assert_eq!(harness.board.detail(&key(ada.id, "missing")).unwrap(), None);
}

#[test]
fn activity_is_capped_at_500() {
    let harness = Harness::new();
    let ada = harness.account("ada");
    let mut rows = Vec::new();
    for index in 0..501 {
        let id = format!("PR_{index}");
        let mut pr = pull_request(&id, YOU);
        pr.number = index + 1;
        harness.save(ada.id, pr);
        rows.push(crate::model::Row {
            key: key(ada.id, &id),
            asks: vec![ask(&format!("a{index}"), AskKind::Mention)],
            ..crate::model::Row {
                key: key(ada.id, &id),
                owner: "acme".into(),
                repo: "web".into(),
                number: index + 1,
                url: format!("https://github.com/acme/web/pull/{}", index + 1),
                title: "Add a thing".into(),
                author: None,
                is_yours: false,
                section: Some(crate::model::Section::NeedsReview),
                asks: Vec::new(),
                is_new: false,
                waiting: Vec::new(),
                state: State::Open,
                status: crate::model::Status::InReview,
                status_since: 0,
                lists: crate::model::Lists::default(),
                reviewers: Vec::new(),
                threads: crate::model::ThreadCounts::default(),
                checks: crate::model::CheckCounts {
                    state: crate::model::CheckState::None,
                    total: 0,
                    passed: 0,
                    failed: 0,
                    running: 0,
                },
                has_conflicts: false,
                auto_merge: false,
                queue: None,
                stack: None,
                labels: Vec::new(),
                assignees: Vec::new(),
                base_branch: "main".into(),
                head_branch: "add-a-thing".into(),
                additions: 0,
                deletions: 0,
                changed_files: 0,
                comments: 0,
                opened_at: 0,
                updated_at: 0,
                closed_at: None,
                archived_at: None,
                is_duplicate: false,
            }
        });
    }
    harness
        .store
        .record_asks(&rows, &Default::default(), BASE)
        .unwrap();
    assert_eq!(harness.board.activity().unwrap().len(), 500);
}

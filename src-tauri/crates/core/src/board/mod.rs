//! Publishes the result of `derive` after every change.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::clock::Clock;
use crate::derive::{self, Circumstances, Context};
use crate::model::{
    AccountId, ActivityItem, Inbox, Marks, PullRequestDetail, PullRequestKey, Row, Settings, Viewer,
};
use crate::outlet::Outlet;
use crate::store::{Store, StoreError};

mod notices;

#[cfg(test)]
mod tests;

/// Puts the inbox together after every change, and tells the outlet.
pub struct Board {
    store: Arc<Store>,
    outlet: Arc<dyn Outlet>,
    clock: Clock,
    gate: Mutex<()>,
    published: Mutex<Published>,
}

struct Published {
    revision: i64,
    inbox: Arc<Inbox>,
}

impl Board {
    pub fn new(store: Arc<Store>, outlet: Arc<dyn Outlet>, clock: Clock) -> Board {
        Board {
            store,
            outlet,
            clock,
            gate: Mutex::new(()),
            published: Mutex::new(Published {
                revision: 0,
                inbox: Arc::new(Inbox::default()),
            }),
        }
    }

    pub fn publish(&self) -> Result<(), StoreError> {
        let _guard = lock(&self.gate);
        let revision = lock(&self.published).revision + 1;
        let now = (self.clock)();
        let settings = self.store.settings()?;
        let as_seen = self.accounts_without_a_completed_sync()?;
        let mut inbox = derive_inbox(&self.store, &settings, revision)?;
        let raised = self.store.record_asks(&inbox.rows, &as_seen, now)?;
        if raised
            .iter()
            .any(|raised| as_seen.contains(&raised.pull_request.account_id))
        {
            inbox = derive_inbox(&self.store, &settings, revision)?;
        }
        let notices = notices::build(&inbox, &raised, &settings, &as_seen, now);
        let new_count = inbox.new_count;
        let inbox = Arc::new(inbox);
        {
            let mut published = lock(&self.published);
            published.revision = revision;
            published.inbox = Arc::clone(&inbox);
        }
        self.outlet.inbox_changed(revision, new_count);
        if !notices.is_empty() {
            self.outlet.notify(&notices);
        }
        Ok(())
    }

    /// The last one that was published. Empty before the first.
    pub fn inbox(&self) -> Arc<Inbox> {
        Arc::clone(&lock(&self.published).inbox)
    }

    pub fn detail(&self, key: &PullRequestKey) -> Result<Option<PullRequestDetail>, StoreError> {
        let Some((stored, bodies)) = self.store.pull_request(key)? else {
            return Ok(None);
        };
        let Some(viewer) = self.store.viewer(key.account_id)? else {
            return Ok(None);
        };
        let settings = self.store.settings()?;
        let mut marks = self.store.marks(key.account_id)?;
        let marks = marks.remove(&key.id).unwrap_or_default();
        let context = Context {
            account_id: key.account_id,
            viewer: &viewer,
            signals: &settings.signals,
        };
        let circumstances = Circumstances {
            found: stored.found,
            archived_at: stored.archived_at,
            marks: &marks,
        };
        Ok(Some(derive::detail(
            &context,
            &stored.pull_request,
            &bodies,
            &circumstances,
            stored.fetched_at,
        )))
    }

    pub fn archive(&self) -> Result<Vec<Row>, StoreError> {
        let settings = self.store.settings()?;
        let accounts = self.store.accounts()?;
        let mut viewers: HashMap<AccountId, Viewer> = HashMap::new();
        let mut marks: HashMap<AccountId, HashMap<String, Marks>> = HashMap::new();
        for account in &accounts {
            if let Some(viewer) = self.store.viewer(account.id)? {
                viewers.insert(account.id, viewer);
            }
            marks.insert(account.id, self.store.marks(account.id)?);
        }
        let mut rows = Vec::new();
        for stored in self.store.archived_pull_requests()? {
            let Some(viewer) = viewers.get(&stored.account_id) else {
                continue;
            };
            let empty = Marks::new();
            let account_marks = marks
                .get(&stored.account_id)
                .and_then(|by_id| by_id.get(&stored.pull_request.id))
                .unwrap_or(&empty);
            let context = Context {
                account_id: stored.account_id,
                viewer,
                signals: &settings.signals,
            };
            let circumstances = Circumstances {
                found: stored.found,
                archived_at: stored.archived_at,
                marks: account_marks,
            };
            rows.push(derive::row(&context, &stored.pull_request, &circumstances));
        }
        mark_duplicates(&mut rows);
        Ok(rows)
    }

    /// At most 500.
    pub fn activity(&self) -> Result<Vec<ActivityItem>, StoreError> {
        let settings = self.store.settings()?;
        self.store.activity(&settings.signals, 500)
    }

    // What the person does. Each of these publishes.
    pub fn mark_seen(&self, key: &PullRequestKey, asks: &[String]) -> Result<(), StoreError> {
        let now = (self.clock)();
        for copy in self.copies(key)? {
            self.store.mark_seen(&copy, asks, now)?;
        }
        self.publish()
    }

    pub fn mark_all_seen(&self) -> Result<(), StoreError> {
        let now = (self.clock)();
        self.store.mark_all_seen(now)?;
        self.publish()
    }

    pub fn mark_done(&self, key: &PullRequestKey, asks: &[String]) -> Result<(), StoreError> {
        let now = (self.clock)();
        for copy in self.copies(key)? {
            self.store.mark_done(&copy, asks, now)?;
        }
        self.publish()
    }

    pub fn undo_done(&self, key: &PullRequestKey, asks: &[String]) -> Result<(), StoreError> {
        for copy in self.copies(key)? {
            self.store.undo_done(&copy, asks)?;
        }
        self.publish()
    }

    pub fn set_archived(&self, keys: &[PullRequestKey], archived: bool) -> Result<(), StoreError> {
        let mut expanded: Vec<PullRequestKey> = Vec::new();
        for key in keys {
            for copy in self.copies(key)? {
                if !expanded.contains(&copy) {
                    expanded.push(copy);
                }
            }
        }
        if archived {
            let now = (self.clock)();
            self.store.archive(&expanded, now)?;
        } else {
            self.store.unarchive(&expanded)?;
        }
        self.publish()
    }

    pub fn save_settings(&self, settings: Settings) -> Result<Settings, StoreError> {
        let saved = self.store.save_settings(settings)?;
        self.publish()?;
        Ok(saved)
    }

    fn accounts_without_a_completed_sync(&self) -> Result<HashSet<AccountId>, StoreError> {
        let mut as_seen = HashSet::new();
        for account in self.store.accounts()? {
            if self.store.sync_times(account.id)?.last_synced_at.is_none() {
                as_seen.insert(account.id);
            }
        }
        Ok(as_seen)
    }

    fn copies(&self, key: &PullRequestKey) -> Result<Vec<PullRequestKey>, StoreError> {
        let mut copies = Vec::new();
        for account in self.store.accounts()? {
            if self
                .store
                .known(account.id)?
                .iter()
                .any(|known| known.id == key.id)
            {
                copies.push(PullRequestKey {
                    account_id: account.id,
                    id: key.id.clone(),
                });
            }
        }
        Ok(copies)
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn derive_inbox(store: &Store, settings: &Settings, revision: i64) -> Result<Inbox, StoreError> {
    let accounts = store.accounts()?;
    let mut viewers: HashMap<AccountId, Viewer> = HashMap::new();
    let mut marks: HashMap<AccountId, HashMap<String, Marks>> = HashMap::new();
    for account in &accounts {
        if let Some(viewer) = store.viewer(account.id)? {
            viewers.insert(account.id, viewer);
        }
        marks.insert(account.id, store.marks(account.id)?);
    }
    let empty = Marks::new();
    let mut rows = Vec::new();
    for stored in store.open_pull_requests()? {
        let Some(viewer) = viewers.get(&stored.account_id) else {
            continue;
        };
        let account_marks = marks
            .get(&stored.account_id)
            .and_then(|by_id| by_id.get(&stored.pull_request.id))
            .unwrap_or(&empty);
        let context = Context {
            account_id: stored.account_id,
            viewer,
            signals: &settings.signals,
        };
        let circumstances = Circumstances {
            found: stored.found,
            archived_at: stored.archived_at,
            marks: account_marks,
        };
        rows.push(derive::row(&context, &stored.pull_request, &circumstances));
    }
    Ok(derive::roll_up(rows, revision))
}

fn mark_duplicates(rows: &mut [Row]) {
    let rolled = derive::roll_up(rows.to_vec(), 0);
    let mut keepers: HashMap<String, AccountId> = HashMap::new();
    for row in &rolled.rows {
        if !row.is_duplicate {
            keepers.insert(row.key.id.clone(), row.key.account_id);
        }
    }
    for row in rows {
        row.is_duplicate = keepers
            .get(&row.key.id)
            .is_some_and(|account| *account != row.key.account_id);
    }
}

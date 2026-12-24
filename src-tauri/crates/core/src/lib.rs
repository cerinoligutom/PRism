//! What PRism knows and decides, without a window.
//!
//! Data flows one way: [`github`] fetches facts, `store` keeps them, `derive`
//! works out what they mean, and the window shows the result. Nothing after
//! `derive` decides anything again.

use std::sync::{Mutex, MutexGuard};

pub mod auth;
pub mod board;
pub mod clock;
pub mod derive;
pub mod github;
pub mod model;
pub mod names;
pub mod outlet;
pub mod prism;
pub mod store;
pub mod sync;

#[cfg(any(test, feature = "testing"))]
pub mod testing;

/// Locks a mutex, taking the value even if a previous holder panicked.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

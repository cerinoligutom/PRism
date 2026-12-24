//! What PRism knows and decides, without a window.
//!
//! Data flows one way: [`github`] fetches facts, `store` keeps them, `derive`
//! works out what they mean, and the window shows the result. Nothing after
//! `derive` decides anything again.

pub mod auth;
pub mod board;
pub mod clock;
pub mod derive;
pub mod github;
pub mod model;
pub mod outlet;
pub mod store;
pub mod sync;

#[cfg(any(test, feature = "testing"))]
pub mod testing;

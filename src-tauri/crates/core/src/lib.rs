//! What PRism knows and decides, without a window.
//!
//! Data flows one way: [`github`] fetches facts, `store` keeps them, `derive`
//! works out what they mean, and the window shows the result. Nothing after
//! `derive` decides anything again.

pub mod auth;
pub mod github;
pub mod model;

#[cfg(any(test, feature = "testing"))]
pub mod testing;

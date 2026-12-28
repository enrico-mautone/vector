//! Vector is a Rust reconstruction of the Vector focus and habit command center.
//!
//! The crate keeps the original module boundaries: HTTP API, PostgreSQL
//! storage, JWT and bcrypt authentication, domain rules, the quote client, and
//! the embedded frontend distribution.

pub mod auth;
pub mod db;
pub mod domain;
pub mod frontend;
pub mod quote;
pub mod server;

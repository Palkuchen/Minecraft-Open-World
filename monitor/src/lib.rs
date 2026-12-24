//! Watches the proxy, the levels and the keeper from outside. It only reads and never steers.

pub mod config;
pub mod deaths;
pub mod error;
pub mod health;
pub mod history;
pub mod level_report;
pub mod machine;
pub mod ping;
pub mod process;
pub mod sampler;
pub mod snapshot;
pub mod web;

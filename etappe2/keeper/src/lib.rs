//! Keeps all figures in one database and connects the levels: custody, deaths, chat and groups.

mod checkpoints;
pub mod database;
mod deaths;
pub mod error;
mod feed;
mod figures_table;
mod groups;
pub mod keeper;
mod levels;
pub mod server;

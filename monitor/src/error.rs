use std::{io, net::SocketAddr};

use thiserror::Error;

pub type Result<T> = std::result::Result<T, MonitorError>;

#[derive(Debug, Error)]
pub enum MonitorError {
    #[error("{0} is not a loopback address, and the page has no login")]
    PublicAddress(SocketAddr),
    #[error("sample_seconds must be at least 1")]
    NoInterval,
    #[error("the web server could not start: {0}")]
    Web(String),
    #[error("unreadable {0}")]
    Unreadable(&'static str),
    #[error(transparent)]
    Config(#[from] toml::de::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Database(#[from] rusqlite::Error),
}
